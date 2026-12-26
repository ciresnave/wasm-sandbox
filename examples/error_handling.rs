//! Matching on `SandboxError`: bad module bytes, a missing function, and a missing instance.
//!
//! Run with: `cargo run --example error_handling`

use wasm_sandbox::{Error, WasmSandbox};

/// Decide what to do with a failure. `Error` is `SandboxError`.
fn classify(e: &Error) -> &'static str {
    match e {
        Error::Module { .. } | Error::ModuleLoad { .. } | Error::Compilation { .. } => {
            "bad module: fix the wasm file, do not retry"
        }
        Error::FunctionCall { .. } | Error::WasmRuntime { .. } => "the guest failed: report it",
        Error::NotFound { .. } => "unknown name: the instance, module or export is not there",
        Error::Timeout { .. } | Error::ResourceExhausted { .. } => "over a limit: back off",
        Error::SecurityViolation { .. } | Error::Capability { .. } => "denied: do not retry",
        _ => "other",
    }
}

#[tokio::main]
async fn main() -> wasm_sandbox::Result<()> {
    let mut sandbox = WasmSandbox::new()?;

    // 1. Bytes that are not WebAssembly.
    match sandbox.load_module(b"this is not wasm") {
        Ok(_) => println!("unexpected: garbage loaded"),
        Err(e) => println!("load garbage -> {} [{}]", e, classify(&e)),
    }

    // 2. A good module, a function it does not export.
    let bytes = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/fixtures/test_module.wasm"
    ))?;
    let module_id = sandbox.load_module(&bytes)?;
    let instance_id = sandbox.create_instance(module_id, None)?;
    let missing: wasm_sandbox::Result<i32> = sandbox
        .call_function(instance_id, "no_such_function", (1, 2))
        .await;
    match missing {
        Ok(_) => println!("unexpected: missing function returned"),
        Err(e) => println!("missing function -> {} [{}]", e, classify(&e)),
    }

    // 3. An instance that was removed.
    let _removed = sandbox.remove_instance(instance_id);
    match sandbox.get_instance_resource_usage(instance_id) {
        Ok(_) => println!("unexpected: removed instance still there"),
        Err(e) => {
            println!("removed instance -> {} [{}]", e, classify(&e));
            assert!(matches!(e, Error::NotFound { .. }));
        }
    }
    Ok(())
}
