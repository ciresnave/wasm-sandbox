//! Reading resource usage for an instance, and using `ResourceMonitor` directly.
//!
//! Run with: `cargo run --example monitoring`

use std::time::Duration;
use wasm_sandbox::{ResourceMonitor, Result, WasmSandbox};

#[tokio::main]
async fn main() -> Result<()> {
    let bytes = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/fixtures/test_module.wasm"
    ))?;
    let mut sandbox = WasmSandbox::new()?;
    let module_id = sandbox.load_module(&bytes)?;
    let instance_id = sandbox.create_instance(module_id, None)?;
    let sum: i32 = sandbox.call_function(instance_id, "add", (20, 22)).await?;

    // What the sandbox reports for the instance after one call.
    let usage = sandbox.get_instance_resource_usage(instance_id)?;
    println!(
        "add = {sum}; function_calls = {}, current_bytes = {}",
        usage.cpu.function_calls, usage.memory.current_bytes
    );

    // A monitor you feed yourself: record what your host observes, then read it back.
    let mut monitor = ResourceMonitor::new(None);
    monitor.record_function_call();
    monitor.update_memory(64 * 1024);
    monitor.update_cpu_time(Duration::from_millis(5));
    let usage = monitor.get_current_usage();
    println!(
        "own monitor: calls = {}, bytes = {}, cpu = {:?}",
        usage.cpu.function_calls, usage.memory.current_bytes, usage.cpu.time_spent
    );
    assert_eq!(usage.cpu.function_calls, 1);
    assert_eq!(usage.memory.current_bytes, 64 * 1024);
    Ok(())
}
