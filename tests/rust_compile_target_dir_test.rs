//! `compile_rust_to_wasm` builds into its own temporary target directory, whatever `CARGO_TARGET_DIR` says.
//!
//! This file holds one test because it sets a process-wide environment variable. It skips with a reason on
//! stderr (it is not `#[ignore]`d) when the `wasm32-unknown-unknown` target is missing.

use std::process::Command;
use wasm_sandbox::WasmSandbox;

fn target_installed() -> bool {
    Command::new("rustup")
        .args(["target", "list", "--installed"])
        .output()
        .map(|o| {
            String::from_utf8_lossy(&o.stdout)
                .lines()
                .any(|l| l.trim() == "wasm32-unknown-unknown")
        })
        .unwrap_or(false)
}

#[tokio::test]
async fn a_set_cargo_target_dir_does_not_move_the_compiled_module() {
    if !target_installed() {
        eprintln!(
            "SKIPPED a_set_cargo_target_dir_does_not_move_the_compiled_module: target wasm32-unknown-unknown is not installed"
        );
        return;
    }
    let elsewhere =
        std::env::temp_dir().join(format!("wasm-sandbox-elsewhere-{}", std::process::id()));
    // SAFETY: this file has a single test, so no other thread reads the environment concurrently.
    unsafe { std::env::set_var("CARGO_TARGET_DIR", &elsewhere) };

    let dir = std::env::temp_dir().join(format!("wasm-sandbox-td-src-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let src = dir.join("good.rs");
    std::fs::write(
        &src,
        "#[unsafe(no_mangle)]\npub extern \"C\" fn add(a: i32, b: i32) -> i32 { a + b }\n",
    )
    .unwrap();

    let sandbox = WasmSandbox::from_source(src.to_str().unwrap())
        .await
        .expect("the module must be produced even though CARGO_TARGET_DIR points elsewhere");
    let sum: i32 = sandbox.call("add", &(40, 2)).await.unwrap();
    assert_eq!(sum, 42);
    let _ = std::fs::remove_dir_all(&elsewhere);
}
