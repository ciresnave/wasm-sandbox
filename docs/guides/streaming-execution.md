# Streaming Execution

📖 **[← Back to Documentation](../README.md)** | 🏠 **[← Main README](../../README.md)** | 🚀 **[API Reference](https://docs.rs/wasm-sandbox)**

Running many calls, or calls over streams of values, against one instance.

## What the crate provides

The `streaming` module (re-exported at the crate root) has these items:

| Item | Purpose |
|---|---|
| `FunctionCall` | One call: `function_name`, `parameters: Vec<serde_json::Value>`, optional `timeout` |
| `FunctionResult` | The call, its `Result<Value>`, `execution_time` and optional resource usage |
| `StreamingConfig` | `max_concurrency` (10), `buffer_size` (1000), `operation_timeout` (30 s), `fail_fast` (false), `monitor_resources` (true); builder `StreamingConfigBuilder` |
| `StreamingExecution` | Async trait: `execute_stream`, `execute_batch`, `execute_with_streaming_input`, `execute_with_streaming_output` |
| `StreamingExecutor` | The implementation: `StreamingExecutor::new(instance_id, config)` or `with_defaults(instance_id)` |

There is **no** `StreamingSandbox`, `StreamConfig` or `StreamProcessor` type, and no `StreamingSandbox::builder()`.
Names from older versions of this guide map to `StreamingExecutor` and `StreamingConfig`.

> **Status:** several `StreamingExecutor` methods are marked in `src/streaming.rs` as a *simplified
> implementation* that does not yet call straight into the instance. Read the source and test the method you
> need before relying on it.

## Shape of the API

```rust
use wasm_sandbox::{StreamingConfig, StreamingExecution, StreamingExecutor};
use wasm_sandbox::FunctionCall;

// `instance_id` comes from WasmSandbox::create_instance.
let executor = StreamingExecutor::new(
    instance_id,
    StreamingConfig { max_concurrency: 4, ..StreamingConfig::default() },
);

let calls = (0..100).map(|n| FunctionCall {
    function_name: "add".into(),
    parameters: vec![n.into(), 1.into()],
    timeout: None,
});
let results = executor.execute_batch(calls).await;
```

This is a sketch of the call shapes, not a compiled example (it needs a sandbox and instance around it).

## Streaming channels

For continuous host-to-guest data flow (chunks, backpressure, file and memory channels), use the channel API
described in [Streaming APIs](STREAMING_APIS.md) (`communication::streaming`), and
[`examples/streaming_data.rs`](../../examples/streaming_data.rs).
