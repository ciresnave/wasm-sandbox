//! Replacing a loaded plugin while the host keeps running.
//!
//! The crate has no file watcher and no built-in hot-reload switch. A reload is three steps
//! on the host side: load the new bytes, create an instance from them, and only then retire
//! the old instance. If loading the new module fails, the old instance is still serving.
//!
//! Run with: `cargo run --example hot_reload`

use std::path::Path;
use std::time::SystemTime;

use wasm_sandbox::{InstanceId, Result, WasmSandbox};

/// A sandbox plus the instance that currently serves calls.
struct Reloadable {
    sandbox: WasmSandbox,
    current: InstanceId,
    loaded_mtime: Option<SystemTime>,
}

impl Reloadable {
    fn new(bytes: &[u8]) -> Result<Self> {
        let sandbox = WasmSandbox::new()?;
        let module_id = sandbox.load_module(bytes)?;
        let mut sandbox = sandbox;
        let current = sandbox.create_instance(module_id, None)?;
        Ok(Self {
            sandbox,
            current,
            loaded_mtime: None,
        })
    }

    /// Swap in new bytes. On error the previous instance stays current.
    fn reload(&mut self, bytes: &[u8]) -> Result<()> {
        let module_id = self.sandbox.load_module(bytes)?;
        let next = self.sandbox.create_instance(module_id, None)?;
        let old = std::mem::replace(&mut self.current, next);
        self.sandbox.remove_instance(old);
        Ok(())
    }

    /// Poll a file's modification time (what a watcher would do for you) and reload on change.
    fn reload_if_changed(&mut self, path: &Path) -> Result<bool> {
        let mtime = std::fs::metadata(path)?.modified()?;
        if self.loaded_mtime == Some(mtime) {
            return Ok(false);
        }
        let bytes = std::fs::read(path)?;
        self.reload(&bytes)?;
        self.loaded_mtime = Some(mtime);
        Ok(true)
    }

    async fn add(&self, a: i32, b: i32) -> Result<i32> {
        self.sandbox
            .call_function(self.current, "add", (a, b))
            .await
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    let bytes = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/fixtures/test_module.wasm"
    ))?;
    let mut plugin = Reloadable::new(&bytes)?;
    println!("before reload: add(20, 22) = {}", plugin.add(20, 22).await?);

    plugin.reload(&bytes)?;
    println!("after reload:  add(1, 2) = {}", plugin.add(1, 2).await?);

    // A bad module is rejected and the running instance is untouched.
    assert!(plugin.reload(b"not wasm").is_err());
    println!("after bad reload: add(3, 4) = {}", plugin.add(3, 4).await?);

    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/test_module.wasm");
    println!("first poll reloads: {}", plugin.reload_if_changed(&path)?);
    println!("second poll reloads: {}", plugin.reload_if_changed(&path)?);
    Ok(())
}
