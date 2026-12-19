//! The smallest plugin host: one module, one least-privilege instance, one awaited call.
//!
//! Run with: `cargo run --example plugin_host`

use wasm_sandbox::security::Capabilities;
use wasm_sandbox::{InstanceConfig, Result, WasmSandbox};

#[tokio::main]
async fn main() -> Result<()> {
    let bytes = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/fixtures/test_module.wasm"
    ))?;
    let mut sandbox = WasmSandbox::new()?;
    let module_id = sandbox.load_module(&bytes)?;

    // Least privilege: no network, no filesystem, no environment.
    let config = InstanceConfig {
        capabilities: Capabilities::minimal(),
        ..InstanceConfig::default()
    };
    let instance_id = sandbox.create_instance(module_id, Some(config))?;

    let sum: i32 = sandbox
        .call_function(instance_id, "add", (20, 22))
        .await?;
    println!("add = {sum}");
    assert_eq!(sum, 42);
    Ok(())
}
