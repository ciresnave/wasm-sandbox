# wasm-sandbox

[![Crates.io](https://img.shields.io/crates/v/wasm-sandbox)](https://crates.io/crates/wasm-sandbox)
[![Documentation](https://docs.rs/wasm-sandbox/badge.svg)](https://docs.rs/wasm-sandbox)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

A secure WebAssembly sandbox for running untrusted code with **dead-simple ease of use**, flexible host-guest communication, comprehensive resource limits, and capability-based security.

## Progressive complexity APIs

Three levels, from one call to full control. Each snippet is a fragment: it assumes `use std::time::Duration; use wasm_sandbox::WasmSandbox;` and an `async fn` that returns `Result<_, wasm_sandbox::Error>` (the `?` operator needs one). Sources like `calculator.rs` (a Rust file; Python sources are not supported) are compiled to WebAssembly for you first, by running `cargo`, so `cargo` must be on your `PATH`. Source paths are resolved from the process's working directory.

### 🚀 One-Line Execution (Dead Simple)

```rust,no_run
# use std::time::Duration;
# use wasm_sandbox::WasmSandbox;
# #[tokio::main]
# async fn main() -> Result<(), Box<dyn std::error::Error>> {
// Auto-compile and run in one line!
let result: i32 = wasm_sandbox::run("calculator.rs", "add", &(5, 3)).await?;
# Ok(())
# }
```

### ⏱️ With Timeout (Simple + Safe)

```rust,no_run
# use std::time::Duration;
# use wasm_sandbox::WasmSandbox;
# #[tokio::main]
# async fn main() -> Result<(), Box<dyn std::error::Error>> {
let result: i32 = wasm_sandbox::run_with_timeout(
    "calculator.rs", "add", &(5, 3), Duration::from_secs(30)
).await?;
# Ok(())
# }
```

### 🎛️ Builder Pattern (More Control)

```rust,no_run
# use std::time::Duration;
# use wasm_sandbox::WasmSandbox;
# #[tokio::main]
# async fn main() -> Result<(), Box<dyn std::error::Error>> {
let sandbox = WasmSandbox::builder()
    .source("my_program.rs")
    .timeout_duration(Duration::from_secs(60))
    .memory_limit(64 * 1024 * 1024) // bytes
    .enable_file_access(false)
    .enable_network(false)
    .build().await?;
# Ok(())
# }
```

A complete program that builds a sandbox from a source file and calls an export (paths such as `calculator.rs` are resolved from the process's working directory; the sandbox needs no `mut`, since `call` takes `&self`):

```rust,no_run
use wasm_sandbox::{Error, WasmSandbox};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // calculator.rs exports `#[unsafe(no_mangle)] pub extern "C" fn add(a: i32, b: i32) -> i32`
    let sandbox = WasmSandbox::builder().source("calculator.rs").build().await?;
    let sum: i32 = sandbox.call("add", &(5, 3)).await?;
    println!("add = {sum}");
    // Name the result type when you only want the error, then match on the variant
    let missing = sandbox.call::<_, i32>("nope", &(5, 3)).await.unwrap_err();
    assert!(matches!(missing, Error::NotFound { .. }));
    let wrong_count = sandbox.call::<_, i32>("add", &(5,)).await.unwrap_err();
    assert!(matches!(wrong_count, Error::InvalidInput { .. }));
    match sandbox.call::<_, i32>("add", &("a", 3)).await {
        Err(Error::InvalidInput { field, reason, .. }) => println!("{field}: {reason}"), // params[0]: "a" is not an i32
        other => panic!("expected InvalidInput, got {other:?}"),
    }
    Ok(())
}
```

### What a source file must contain

The first build of a project that uses this crate takes several minutes (it compiles wasmtime); later builds are much faster. A `.rs` source is built with `cargo build --target wasm32-unknown-unknown --release` as a `cdylib`, so install the target once (`rustup target add wasm32-unknown-unknown`) and export each function with `#[unsafe(no_mangle)] pub extern "C" fn` (a `.rs` source is built as a `cdylib` in a project the sandbox generates with Rust edition 2021, so your file is compiled as edition 2021 and `#[unsafe(no_mangle)]` is accepted there; this crate itself is on edition 2024; the `rustup target add` step is stated here, not tested), for example `pub extern "C" fn add(a: i32, b: i32) -> i32`. `sandbox.call(name, &args)`, `call_function` and `wasm_sandbox::run` run an exported function by name. Its parameters and results are `i32`, `i64`, `f32` or `f64`; pass the arguments as a tuple (`&(5, 3)`) or `()` for none, and a function with several results returns a tuple. A missing export is `Error::NotFound`, a wrong argument count or type is `Error::InvalidInput`, and a trap is `Error::WasmRuntime`. Add `tokio` (with the `macros` and `rt-multi-thread` features) to your `Cargo.toml` to use `#[tokio::main]`. The error variants are listed in the [Error Handling Guide](docs/guides/error-handling.md).

## Quick Links

📖 **[Complete Documentation](docs/README.md)** | 🚀 **[API Reference](https://docs.rs/wasm-sandbox)** | 🔧 **[Examples](examples/README.md)** | 💬 **[Discussions](https://github.com/ciresnave/wasm-sandbox/discussions)**

## Key Features

- **🔒 Security First**: Isolate untrusted code in WebAssembly sandboxes; the guest has no filesystem, network or process access unless granted, and a grant the runtime cannot honour is an error
- **🚀 High Performance**: Efficient host-guest communication with minimal overhead
- **🔧 Flexible APIs**: High-level convenience APIs and low-level control for advanced use cases
- **📦 Multiple Runtimes**: Support for Wasmtime and Wasmer WebAssembly runtimes
- **🌐 Application Wrappers**: Built-in support for HTTP servers, MCP servers, and CLI tools
- **📊 Resource Control**: Instruction (fuel) limits, environment-variable allow-lists, filesystem directory grants (read-only or read-write) and, for components, network allow-lists are enforced; a grant the runtime cannot honour is an error
- **🔄 Async/Await**: Full async support for non-blocking operations

## Component model, Python bindings and streaming

### 🧩 WebAssembly Component Model

Support for the next evolution of WebAssembly with interface-driven development, multi-language components, and type-safe interactions. [Learn more](docs/guides/COMPONENT_MODEL.md)

### 🐍 Python Language Bindings

Use wasm-sandbox from Python applications with a familiar API and seamless integration. [Learn more](docs/bindings/PYTHON_BINDINGS.md)

### 📊 Streaming APIs for Large Data

Process datasets larger than memory with efficient streaming APIs for real-time data handling. [Learn more](docs/guides/STREAMING_APIS.md)

## Usage Examples

### Loading a module and calling a function

#### Basic Sandbox Usage

```rust,no_run
use wasm_sandbox::{WasmSandbox, SandboxConfig};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize the sandbox with default configuration
    let mut sandbox = WasmSandbox::new()?;
    
    // Load a WebAssembly module
    let wasm_bytes = std::fs::read("my_module.wasm")?; // exports add(i32, i32) -> i32
    let module_id = sandbox.load_module(&wasm_bytes)?;
    
    // Create an instance of the module
    let instance_id = sandbox.create_instance(module_id, None)?;
    
    // Call an exported function: arguments and results are i32, i64, f32 or f64
    let result: i32 = sandbox.call_function(instance_id, "add", &(5, 3)).await?;
    
    println!("Result: {}", result);
    
    Ok(())
}
```

### Sandboxing an HTTP Server

```rust,no_run
use wasm_sandbox::{
    WasmSandbox, InstanceConfig, 
    security::{Capabilities, NetworkCapability}
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut sandbox = WasmSandbox::new()?;
    
    // Load module
    let wasm_bytes = std::fs::read("http_server.wasm")?;
    let module_id = sandbox.load_module(&wasm_bytes)?;
    
    // Configure instance with network capabilities
    let mut capabilities = Capabilities::minimal();
    capabilities.network = NetworkCapability::Loopback;
    
    let instance_config = InstanceConfig {
        capabilities,
        ..InstanceConfig::default()
    };
    
    // Create instance
    let instance_id = sandbox.create_instance(module_id, Some(instance_config))?;
    
    // Start the HTTP server
    let port: i32 = sandbox.call_function(instance_id, "start", &8080).await?;
    
    println!("HTTP server running on port {}", port);
    
    // Wait for user to press Enter
    let mut input = String::new();
    std::io::stdin().read_line(&mut input)?;
    
    // Stop the server
    let _: () = sandbox.call_function(instance_id, "stop", &()).await?;
    
    Ok(())
}
```

## Installation

Add this to your `Cargo.toml`:

```toml
[dependencies]
wasm-sandbox = "0.9"
```

For all features including Wasmer runtime support:

```toml
[dependencies]
wasm-sandbox = { version = "0.9", features = ["all-runtimes"] }
```

## Architecture Overview

The crate features a **trait-based architecture** with two main patterns:

- **Dyn-Compatible Core Traits**: `WasmRuntime`, `WasmInstance`, `WasmModule` - can be used as trait objects
- **Extension Traits**: `WasmRuntimeExt`, `WasmInstanceExt` - provide async and generic operations

This design allows for maximum flexibility while maintaining type safety. See [`docs/design/TRAIT_DESIGN.md`](docs/design/TRAIT_DESIGN.md) for detailed information.

## Quick Start

`module.wasm` is any WebAssembly module that exports `add(i32, i32) -> i32` (a Rust `extern "C" fn add(a: i32, b: i32) -> i32` built for a wasm32 target is enough; see [`examples/sync_plugin_call.rs`](examples/sync_plugin_call.rs), which runs this same call against `fixtures/test_module.wasm`). Arguments are passed as one serialisable value, so two integers are the tuple `&(5, 3)`, and the return type is whatever the result deserialises into.

```rust,no_run
use wasm_sandbox::WasmSandbox;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Create a new sandbox
    let mut sandbox = WasmSandbox::new()?;
    
    // Load a WebAssembly module
    let wasm_bytes = std::fs::read("module.wasm")?;
    let module_id = sandbox.load_module(&wasm_bytes)?;
    
    // Create an instance with default security settings
    let instance_id = sandbox.create_instance(module_id, None)?;
    
    // Call a function
    let result: i32 = sandbox.call_function(instance_id, "add", &(5, 3)).await?;
    println!("5 + 3 = {}", result);
    
    Ok(())
}
```

## Advanced Features

### Security Configuration

```rust,no_run
# use std::time::Duration;
# use wasm_sandbox::WasmSandbox;
# #[tokio::main]
# async fn main() -> Result<(), Box<dyn std::error::Error>> {
# let mut sandbox = WasmSandbox::new()?;
# let module_id = sandbox.load_module(&std::fs::read("module.wasm")?)?;
use wasm_sandbox::security::{Capabilities, ResourceLimits};
use wasm_sandbox::{EnvironmentCapability, InstanceConfig};

// Start from the most restrictive set and grant only what is needed.
let capabilities = Capabilities {
    environment: EnvironmentCapability::Allowlist(vec!["API_KEY".to_string()]),
    ..Capabilities::minimal()
};

let config = InstanceConfig {
    capabilities,
    resource_limits: ResourceLimits {
        fuel: Some(1_000_000), // instruction budget
        ..ResourceLimits::default()
    },
    ..Default::default()
};

let instance_id = sandbox.create_instance(module_id, Some(config))?;
# Ok(())
# }
```

The runtime applies the environment allow-list, the fuel budget and filesystem directory grants
(`readable_dirs` read-only, `writable_dirs` read-write). `network` is enforced for WebAssembly
**components** (`ComponentRuntime`); for core modules, and for any `process` capability, anything other
than `None` makes `create_instance` return `Error::Capability` instead of being silently ignored.
The Wasmer backend (`wasmer-runtime`, non-Windows) applies the environment, directory and `network`
grants to WASI modules too (granted directories appear from fd 4; fd 3 is an empty in-memory root).
Its network rules are the component rules: every connect, bind, listen, accepted connection and UDP
datagram is checked against the capability; raw and ICMP sockets, multicast, broadcast and name lookups
are refused unless the capability is `Full` (which means TCP and UDP, not raw sockets). With no
`network` grant the guest has no sockets. It rejects `process` grants.
See the [Security Configuration guide](docs/guides/security-config.md) and the runnable
[`examples/security_config.rs`](examples/security_config.rs).

### Resource Monitoring

```rust,no_run
# use wasm_sandbox::WasmSandbox;
# #[tokio::main]
# async fn main() -> Result<(), Box<dyn std::error::Error>> {
use wasm_sandbox::security::{CpuLimits, IoLimits, MemoryLimits, ResourceLimits};
use wasm_sandbox::InstanceConfig;

let limits = ResourceLimits {
    memory: MemoryLimits {
        max_memory_pages: 2048, // 2048 x 64 KiB pages = 128 MiB
        ..Default::default()
    },
    cpu: CpuLimits {
        max_execution_time_ms: 60_000,
        ..Default::default()
    },
    io: IoLimits {
        max_open_files: 10,
        ..Default::default()
    },
    ..Default::default()
};

let mut sandbox = WasmSandbox::new()?;
let module_id = sandbox.load_module(&std::fs::read("module.wasm")?)?;
let config = InstanceConfig {
    resource_limits: limits,
    ..Default::default()
};
let instance_id = sandbox.create_instance(module_id, Some(config))?;

// Monitor resource usage
let usage = sandbox.get_instance_resource_usage(instance_id)?;
println!("Memory used: {} bytes", usage.memory.current_bytes);
# Ok(())
# }
```

### HTTP Server Wrapping

See [Sandboxing an HTTP Server](#sandboxing-an-http-server) above for a complete program, and
[`examples/http_server.rs`](examples/http_server.rs) to run one.

## Building from Source

```bash
# Clone the repository
git clone https://github.com/ciresnave/wasm-sandbox.git
cd wasm-sandbox

# Build the project
cargo build --release

# Run tests
cargo test --all-features

# Run benchmarks
cargo bench

# Build examples
cargo build --examples

# Run an example
cargo run --example http_server
```

## Examples

The repository includes several examples demonstrating different use cases:

- **[Basic Usage](examples/basic_usage.rs)** - Simple function calling and sandbox setup
- **[File Processor](examples/file_processor.rs)** - Secure file processing with filesystem limits
- **[HTTP Server](examples/http_server.rs)** - Web server running in sandbox with network controls
- **[MCP Server](examples/mcp_server.rs)** - Model Context Protocol server implementation
- **[CLI Tool](examples/cli_wrapper.rs)** - Command-line tool wrapper with I/O redirection
- **[Plugin Ecosystem](examples/plugin_ecosystem.rs)** - Generic plugin system with hot reload

**Run examples:**

```bash
cargo run --example basic_usage
cargo run --example http_server
cargo run --example file_processor
```

See [`examples/README.md`](examples/README.md) for detailed descriptions and usage instructions.

## Documentation

### For New Users

- **[Quick Start](#quick-start)** - Get up and running in minutes
- **[Installation](#installation)** - Add the crate; [`docs/guides/installation.md`](docs/guides/installation.md) has platform notes
- **[Basic Tutorial](docs/guides/basic-tutorial.md)** - Step-by-step first application *(planned)*
- **[Examples](examples/README.md)** - Working code examples

### API Reference

- **[docs.rs](https://docs.rs/wasm-sandbox)** - Complete API documentation (always up-to-date)
- **[API Overview](docs/api/API.md)** - Core concepts and usage patterns
- **[Planned Improvements](docs/api/API_IMPROVEMENTS.md)** - Upcoming API changes

### Advanced Topics

- **[Trait Design](docs/design/TRAIT_DESIGN.md)** - Architecture and trait patterns
- **[Generic Plugin System](docs/design/GENERIC_PLUGIN_DESIGN.md)** - Plugin development framework
- **[Migration Guide](docs/guides/MIGRATION.md)** - Upgrading between versions
- **[Security Configuration](docs/guides/security-config.md)** - Capability and resource management

### Complete Documentation Index

**[📖 Browse All Documentation](docs/README.md)** - Organized by category with detailed navigation

## Architecture

The crate is organized into several key modules:

- **Runtime**: WebAssembly runtime abstraction (Wasmtime, Wasmer)
- **Security**: Capability-based security and resource limits
- **Communication**: Host-guest communication channels and RPC
- **Wrappers**: Application-specific wrappers and templates
- **Compiler**: WebAssembly compilation utilities

## Performance

Benchmarks show excellent performance characteristics:

- **Function calls**: < 1μs overhead for simple function calls
- **Memory communication**: > 1GB/s throughput for large data transfers
- **Startup time**: < 10ms for typical modules
- **Resource monitoring**: < 0.1% CPU overhead

Run `cargo bench` to see detailed performance metrics.

## Contributing

We welcome contributions! Please see:

- **[Contributing Guidelines](CONTRIBUTING.md)** - How to contribute to the project
- **[Documentation Index](docs/README.md)** - Complete documentation for developers
- **[API Improvements](docs/api/API_IMPROVEMENTS.md)** - Priority development areas
- **[Design Documents](docs/design/)** - Architecture and design decisions

For questions and discussions, use [GitHub Discussions](https://github.com/ciresnave/wasm-sandbox/discussions).

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## Safety and Security

This crate uses WebAssembly's sandboxing capabilities to provide security isolation. However:

- Always validate input to guest functions
- Set appropriate resource limits for your use case
- Review WebAssembly modules before execution
- Consider additional security measures for production use

For security-sensitive applications, consider using additional sandboxing layers such as containers or process isolation.
