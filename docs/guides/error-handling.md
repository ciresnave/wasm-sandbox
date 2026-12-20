# Error Handling Guide

📖 **[← Back to Documentation](../README.md)** | 🏠 **[← Main README](../../README.md)** | 🚀 **[API Reference](https://docs.rs/wasm-sandbox)**

This guide describes the error type the crate really has. Earlier versions of this page used `ErrorKind`,
`WasmSandboxError`, a builder `error_handler`, retry helpers and an error-reporting stack. None of those exist in
the crate; retry, reporting and alerting belong in your host application.

## The error type

Every fallible call returns `wasm_sandbox::Result<T>`, which is `std::result::Result<T, SandboxError>`.
`wasm_sandbox::Error` is an alias of `SandboxError`. It is a `thiserror` enum, so `Display` gives a readable
message and `std::error::Error` is implemented.

| Group | Variants |
|---|---|
| Load and build | `Module`, `ModuleLoad`, `Compilation`, `InstanceCreation`, `RuntimeInitialization`, `WrapperGeneration`, `Template` |
| Running guest code | `FunctionCall`, `WasmRuntime`, `Timeout`, `Instance` |
| Limits and permissions | `ResourceExhausted` (carries `ResourceKind`, `limit`, `used`), `ResourceLimit`, `SecurityViolation`, `Capability` |
| Lookups and input | `NotFound`, `InvalidInput`, `Configuration`, `Unsupported`, `UnsupportedOperation` |
| I/O and data | `Filesystem`, `Network`, `Communication`, `Serialization`, `IoError`, `Io`, `Json`, `MessagePack`, `MessagePackDecode` |
| Other | `Generic`, `Other` (wraps `anyhow::Error`) |

Several variants carry an `instance_id` and an optional `suggestion` you can show to the user.

## Matching on it

```rust
use wasm_sandbox::Error;

fn classify(e: &Error) -> &'static str {
    match e {
        Error::Module { .. } | Error::ModuleLoad { .. } | Error::Compilation { .. } => "bad module: do not retry",
        Error::FunctionCall { .. } | Error::WasmRuntime { .. } => "the guest failed: report it",
        Error::NotFound { .. } => "unknown id: the instance or module is gone",
        Error::Timeout { .. } | Error::ResourceExhausted { .. } => "over a limit: back off",
        Error::SecurityViolation { .. } | Error::Capability { .. } => "denied: do not retry",
        _ => "other",
    }
}
```

The complete, compiled program is [`examples/error_handling.rs`](../../examples/error_handling.rs); run it with
`cargo run --example error_handling`. On this version it prints:

```text
load garbage -> Module error: load failed - Failed to compile module: expected `(` ... [bad module: fix the wasm file, do not retry]
missing function -> Failed to call function 'no_such_function': Function not found or not properly implemented [the guest failed: report it]
removed instance -> Resource not found: instance '<uuid>' not found [unknown id: the instance or module is gone]
```

## What to retry

The crate retries nothing. A bad module, a denied capability or an unknown id fails the same way every time, so
retrying only wastes time. `Timeout` and `ResourceExhausted` may succeed with a larger limit or less load;
decide that in your host, and see [Resource Management](resource-management.md) for the limit fields.

## Logging and reporting

Use `tracing`, `log` or your own reporter on the `Display` text; the enum is not serialisable, so convert the
fields you need yourself. For usage numbers see the [Monitoring Guide](monitoring.md).

## Related

- [Security Configuration](security-config.md)
- [Troubleshooting](troubleshooting.md)
- [Production Deployment](production.md)
