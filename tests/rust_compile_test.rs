//! `from_source("x.rs")` compiles the file with `cargo build --target wasm32-unknown-unknown`, then loads it.
//!
//! These tests need `cargo` and the `wasm32-unknown-unknown` target, and the first build downloads
//! `wasm-bindgen` and friends from crates.io. When the target is absent they skip with a reason on stderr
//! (they are not `#[ignore]`d, so a machine that has the target always runs them).

use std::process::Command;
use wasm_sandbox::{Error, WasmSandbox};

fn skip_reason() -> Option<String> {
    if std::env::var_os("WASM_SANDBOX_SKIP_RUST_COMPILE").is_some() {
        return Some("WASM_SANDBOX_SKIP_RUST_COMPILE is set (used for mutation runs: each mutant would rebuild wasm-bindgen)".into());
    }
    let out = match Command::new("rustup")
        .args(["target", "list", "--installed"])
        .output()
    {
        Ok(o) if o.status.success() => o,
        Ok(_) | Err(_) => return Some("rustup is not available to list installed targets".into()),
    };
    let list = String::from_utf8_lossy(&out.stdout);
    if list.lines().any(|l| l.trim() == "wasm32-unknown-unknown") {
        None
    } else {
        Some("target wasm32-unknown-unknown is not installed".into())
    }
}

fn write_source(name: &str, body: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "wasm-sandbox-rust-compile-{}",
        uuid::Uuid::new_v4()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(name);
    std::fs::write(&path, body).unwrap();
    path
}

#[tokio::test]
async fn a_rust_file_with_a_syntax_error_reports_the_cargo_failure() {
    if let Some(why) = skip_reason() {
        eprintln!("SKIPPED a_rust_file_with_a_syntax_error_reports_the_cargo_failure: {why}");
        return;
    }
    let path = write_source("bad.rs", "pub fn broken( { \n");
    match WasmSandbox::from_source(path.to_str().unwrap()).await {
        Ok(_) => panic!("a file with a syntax error built"),
        Err(Error::Module {
            operation, reason, ..
        }) => {
            assert_eq!(operation, "compile");
            assert!(reason.starts_with("Cargo build failed"), "{reason}");
        }
        Err(other) => panic!("expected Error::Module, got {other:?}"),
    }
}

#[tokio::test]
async fn a_rust_file_compiles_loads_and_runs_its_export() {
    if let Some(why) = skip_reason() {
        eprintln!("SKIPPED a_rust_file_compiles_loads_and_runs_its_export: {why}");
        return;
    }
    // The compiler wraps every file and exports `add(i32, i32) -> i32` itself.
    let path = write_source("good.rs", "pub fn unused_helper() -> i32 { 1 }\n");
    let sandbox = match WasmSandbox::from_source(path.to_str().unwrap()).await {
        Ok(s) => s,
        // Windows with a rustc wrapper (sccache): the temp crate path is too long for the command line.
        Err(Error::Module { reason, .. }) if reason.contains("os error 206") => {
            eprintln!(
                "SKIPPED a_rust_file_compiles_loads_and_runs_its_export: nested cargo build hit os error 206 (path too long under a rustc wrapper)"
            );
            return;
        }
        Err(e) => panic!("a valid Rust file should compile and load: {e:?}"),
    };
    let sum: i32 = sandbox.call("add", &(40, 2)).await.unwrap();
    assert_eq!(sum, 42);
}
