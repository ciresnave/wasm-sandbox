# Monitoring Guide

📖 **[← Back to Documentation](../README.md)** | 🏠 **[← Main README](../../README.md)** | 🚀 **[API Reference](https://docs.rs/wasm-sandbox)**

This guide describes the monitoring the crate really ships. Earlier versions of this page described a
`MonitoringConfig`/`MetricsCollector` stack with tracing, health checks, alerting and Grafana dashboards. None of
that exists in the crate; if you need it, build it in your host application on top of the types below.

## What the crate provides

The `monitoring` module (re-exported at the crate root) has one tracker and four plain data types:

| Item | What it is |
|---|---|
| `ResourceMonitor` | Counters you feed and read back: `update_memory`, `update_cpu_time`, `record_function_call`, `record_instructions`, `record_file_open/read/write`, `record_network_request`, `take_snapshot`, `reset` |
| `DetailedResourceUsage` | What a read returns: `memory`, `cpu`, `io`, and a `timeline` of snapshots (last 100) |
| `MemoryUsage` | `current_bytes`, `peak_bytes`, `allocations`, `deallocations` |
| `CpuUsage` | `time_spent`, `instructions_executed`, `function_calls` |
| `IoUsage` | `files_opened`, `bytes_read`, `bytes_written`, `network_requests` |
| `ResourceSnapshot` | `timestamp` (ms since epoch), `memory_bytes`, `cpu_time_ms`, `active_handles` |

`ResourceMonitor::check_resource_limit` and `get_utilization` compare the counters against a limit you pass in.
All types are `serde`-serialisable, so you can export them as JSON.

## Reading an instance's usage

> **Does not compile as written:** this example imports names that do not exist in the crate: `MetricsCollector` -> `ResourceMonitor`; `MonitoringConfig` (no equivalent; planned or illustrative). Treat it as a sketch; see [Security Configuration](security-config.md) and the [API reference](https://docs.rs/wasm-sandbox) for the real API.

```rust
let usage = sandbox.get_instance_resource_usage(instance_id)?;
println!("calls = {}, bytes = {}", usage.cpu.function_calls, usage.memory.current_bytes);
```

> **Known limitation:** in this version the sandbox creates a `ResourceMonitor` for every instance but does not
> yet update it when you call a function, so `get_instance_resource_usage` reports the monitor's initial values.
> Limits in `ResourceLimits` are enforced by the runtime regardless. Until the sandbox feeds the monitor, record
> what your host observes in a `ResourceMonitor` of your own, as below.

## A monitor you feed yourself

```rust
let mut monitor = ResourceMonitor::new(None);
monitor.record_function_call();
monitor.update_memory(64 * 1024);
monitor.update_cpu_time(Duration::from_millis(5));
let usage = monitor.get_current_usage();
```

The complete, compiled program is [`examples/monitoring.rs`](../../examples/monitoring.rs); run it with
`cargo run --example monitoring`.

## Logs, metrics and alerts

The crate does not export to Prometheus, OpenTelemetry or any alerting system. Convert `DetailedResourceUsage` to
whatever your host uses. Failures are reported as `wasm_sandbox::Error` values, which you can count and log
yourself; see the [Error Handling Guide](error-handling.md).

## Related

- [Resource Management](resource-management.md): the `ResourceLimits` fields
- [Production Deployment](production.md)
- [Troubleshooting](troubleshooting.md)
