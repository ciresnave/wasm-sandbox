//! Host directories as seen by a wasix guest.
//!
//! wasix resolves a preopen through its own virtual filesystem and has no read-only mount, and
//! its host filesystem follows symlinks out of the mounted directory. [`GrantFs`] closes both:
//! it serves one host directory, refuses every mutation when the grant is read-only, and refuses
//! any path whose real location is outside the directory.

use std::future::Future;
use std::path::{Component, Path, PathBuf};
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll, ready};

use tokio::io::{AsyncRead, AsyncSeek, AsyncWrite, ReadBuf};

use wasmer_wasix::virtual_fs::{
    FileOpener, FileSystem, FsError, Metadata, OpenOptions, OpenOptionsConfig, ReadDir, Result,
    VirtualFile, host_fs,
};

/// One granted host directory, mounted at the guest path the grant names.
#[derive(Debug)]
pub(crate) struct GrantFs {
    inner: host_fs::FileSystem,
    /// The directory's canonical host path; every resolved path must stay under it.
    root: PathBuf,
    read_only: bool,
}

impl GrantFs {
    pub(crate) fn new(
        handle: tokio::runtime::Handle,
        root: &Path,
        read_only: bool,
    ) -> Result<Arc<Self>> {
        let root = std::fs::canonicalize(root).map_err(|_| FsError::EntryNotFound)?;
        if !root.is_dir() {
            return Err(FsError::BaseNotDirectory);
        }
        let inner = host_fs::FileSystem::new(handle, &root)?;
        Ok(Arc::new(Self {
            inner,
            root,
            read_only,
        }))
    }

    /// Refuse `path` if following symlinks would leave the granted directory. The deepest
    /// existing ancestor is resolved, so a path that does not exist yet is judged by its parent.
    fn confine(&self, path: &Path) -> Result<()> {
        let mut host = self.root.clone();
        for component in path.components() {
            match component {
                Component::Normal(part) => host.push(part),
                Component::ParentDir => {
                    host.pop();
                    if !host.starts_with(&self.root) {
                        return Err(FsError::PermissionDenied);
                    }
                }
                _ => {}
            }
        }
        let mut existing = host.as_path();
        while !existing.exists() {
            match existing.parent() {
                Some(parent) => existing = parent,
                None => return Err(FsError::PermissionDenied),
            }
        }
        match std::fs::canonicalize(existing) {
            Ok(real) if real.starts_with(&self.root) => Ok(()),
            _ => Err(FsError::PermissionDenied),
        }
    }

    fn checked(&self, path: &Path) -> Result<()> {
        self.confine(path)
    }

    fn writable(&self, path: &Path) -> Result<()> {
        if self.read_only {
            return Err(FsError::PermissionDenied);
        }
        self.confine(path)
    }
}

impl FileOpener for GrantFs {
    fn open(
        &self,
        path: &Path,
        conf: &OpenOptionsConfig,
    ) -> Result<Box<dyn VirtualFile + Send + Sync + 'static>> {
        if conf.would_mutate() {
            self.writable(path)?;
        } else {
            self.checked(path)?;
        }
        let file = self
            .inner
            .new_open_options()
            .options(conf.clone())
            .open(path)?;
        Ok(Box::new(FlushedFile {
            inner: file,
            unflushed: None,
        }))
    }
}

/// A host file whose writes complete only once the data is in the file.
#[derive(Debug)]
struct FlushedFile {
    inner: Box<dyn VirtualFile + Send + Sync + 'static>,
    /// Bytes accepted by `inner` and not yet reported, because the flush is still pending. The
    /// next `poll_write` reports them without reading its buffer, so a pending write must be
    /// polled to completion, not dropped: wasix runs each `fd_write` under `block_on`.
    unflushed: Option<usize>,
}

impl AsyncWrite for FlushedFile {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<std::io::Result<usize>> {
        let written = match self.unflushed {
            Some(written) => written,
            None => {
                let written = ready!(Pin::new(&mut self.inner).poll_write(cx, buf))?;
                self.unflushed = Some(written);
                written
            }
        };
        let flushed = ready!(Pin::new(&mut self.inner).poll_flush(cx));
        self.unflushed = None;
        Poll::Ready(flushed.map(|()| written))
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        Pin::new(&mut self.inner).poll_flush(cx)
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        Pin::new(&mut self.inner).poll_shutdown(cx)
    }
}

impl AsyncRead for FlushedFile {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<std::io::Result<()>> {
        Pin::new(&mut self.inner).poll_read(cx, buf)
    }
}

impl AsyncSeek for FlushedFile {
    fn start_seek(mut self: Pin<&mut Self>, position: std::io::SeekFrom) -> std::io::Result<()> {
        Pin::new(&mut self.inner).start_seek(position)
    }

    fn poll_complete(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<std::io::Result<u64>> {
        Pin::new(&mut self.inner).poll_complete(cx)
    }
}

impl VirtualFile for FlushedFile {
    fn last_accessed(&self) -> u64 {
        self.inner.last_accessed()
    }

    fn last_modified(&self) -> u64 {
        self.inner.last_modified()
    }

    fn created_time(&self) -> u64 {
        self.inner.created_time()
    }

    fn set_times(&mut self, atime: Option<u64>, mtime: Option<u64>) -> Result<()> {
        self.inner.set_times(atime, mtime)
    }

    fn size(&self) -> u64 {
        self.inner.size()
    }

    fn set_len(&mut self, new_size: u64) -> Result<()> {
        self.inner.set_len(new_size)
    }

    fn unlink(&mut self) -> Result<()> {
        self.inner.unlink()
    }

    fn is_open(&self) -> bool {
        self.inner.is_open()
    }

    fn get_special_fd(&self) -> Option<u32> {
        self.inner.get_special_fd()
    }

    fn poll_read_ready(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<std::io::Result<usize>> {
        Pin::new(&mut *self.inner).poll_read_ready(cx)
    }

    fn poll_write_ready(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<std::io::Result<usize>> {
        Pin::new(&mut *self.inner).poll_write_ready(cx)
    }
}

impl FileSystem for GrantFs {
    fn readlink(&self, path: &Path) -> Result<PathBuf> {
        self.checked(path)?;
        self.inner.readlink(path)
    }

    fn read_dir(&self, path: &Path) -> Result<ReadDir> {
        self.checked(path)?;
        self.inner.read_dir(path)
    }

    fn create_dir(&self, path: &Path) -> Result<()> {
        self.writable(path)?;
        self.inner.create_dir(path)
    }

    fn create_symlink(&self, _source: &Path, _target: &Path) -> Result<()> {
        Err(FsError::PermissionDenied)
    }

    fn hard_link(&self, _source: &Path, _target: &Path) -> Result<()> {
        Err(FsError::PermissionDenied)
    }

    fn remove_dir(&self, path: &Path) -> Result<()> {
        self.writable(path)?;
        self.inner.remove_dir(path)
    }

    fn rename<'a>(
        &'a self,
        from: &'a Path,
        to: &'a Path,
    ) -> Pin<Box<dyn Future<Output = Result<()>> + Send + 'a>> {
        Box::pin(async move {
            self.writable(from)?;
            self.writable(to)?;
            self.inner.rename(from, to).await
        })
    }

    fn metadata(&self, path: &Path) -> Result<Metadata> {
        self.checked(path)?;
        self.inner.metadata(path)
    }

    fn symlink_metadata(&self, path: &Path) -> Result<Metadata> {
        self.checked(path)?;
        self.inner.symlink_metadata(path)
    }

    fn remove_file(&self, path: &Path) -> Result<()> {
        self.writable(path)?;
        self.inner.remove_file(path)
    }

    fn new_open_options(&self) -> OpenOptions<'_> {
        OpenOptions::new(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::AsyncWriteExt;

    /// The only blocking thread is held until released, so a write cannot have reached the file
    /// on its first poll. No timing is involved.
    #[test]
    fn a_finished_write_is_already_in_the_host_file() {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .max_blocking_threads(1)
            .build()
            .unwrap();
        let dir = tempfile::tempdir().unwrap();
        let fs = GrantFs::new(runtime.handle().clone(), dir.path(), false).unwrap();
        runtime.block_on(async {
            let mut file = fs
                .new_open_options()
                .write(true)
                .create(true)
                .open("out.txt")
                .unwrap();
            let (release, held) = std::sync::mpsc::channel::<()>();
            let busy = tokio::task::spawn_blocking(move || held.recv());
            let mut write = std::pin::pin!(file.write_all(b"hello"));
            let first = std::future::poll_fn(|cx| Poll::Ready(write.as_mut().poll(cx))).await;
            assert!(first.is_pending(), "reported done before reaching the file");
            release.send(()).unwrap();
            write.await.unwrap();
            assert_eq!(std::fs::read(dir.path().join("out.txt")).unwrap(), b"hello");
            busy.await.unwrap().unwrap();
        });
    }
}
