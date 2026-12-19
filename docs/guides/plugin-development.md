# Plugin Development

📖 **[← Back to Documentation](../README.md)** | 🏠 **[← Main README](../../README.md)** | 🚀 **[API Reference](https://docs.rs/wasm-sandbox)**

How to build a plugin system on wasm-sandbox: what the crate provides and what your application writes.

## What the crate provides

The `wasm_sandbox::plugins` module (also re-exported at the crate root) defines **data types and traits**.
It ships **no implementation** of `WasmPlugin`, `PluginRegistry` or `PluginValidator`, no plugin loader and no
`PluginManager`: you implement the traits, or skip them and manage plugins yourself with the sandbox API.

| Item | Kind | Purpose |
|---|---|---|
| `PluginManifest` | struct (serde) | `id`, `name`, `version`, `description`, `permissions` (`AdvancedCapabilities`), `entry_points`, `dependencies`, `metadata`, `min_sandbox_version`, `author`, `license`, `repository` |
| `EntryPoint`, `Dependency` | structs | An exported function and its signature; a dependency on another plugin or component |
| `ExecutionContext` | struct | Instance id, manifest, environment, temp directory and limits for one run |
| `WasmPlugin` | async trait | `manifest`, `initialize`, `validate_parameters`, `execute`, `execute_streaming`, `cleanup`, `health_check` |
| `PluginRegistry` | trait | `register_plugin`, `unregister_plugin`, `get_manifest`, `list_plugins`, `search_plugins` (with `PluginQuery`), `get_dependencies` |
| `PluginValidator` | trait | `validate_manifest`, `validate_wasm`, `security_audit`, `benchmark` |
| `HotReload` | async trait | `check_compatibility`, `hot_reload`, `rollback` (see [Hot Reload](hot-reload.md)) |
| `PluginHealth`, `HealthStatus`, `CompatibilityReport`, `SecurityAuditReport`, `BenchmarkReport` | structs/enums | Results returned by the traits above |

Names used by older versions of this guide that **do not exist**: `PluginManager`, `PluginMetadata`
(it is `PluginManifest`), `PluginInterface` (it is `WasmPlugin`), `SecurityPolicy` (it is `Capabilities`) and
the `.security_policy(..)`, `.hot_reload_enabled(..)` and `auto_scaler(..)` builder methods.

## Minimal plugin host

The smallest working host needs no plugin traits at all: one `WasmSandbox`, one module and one instance per
plugin, with the capabilities each plugin is allowed.

```rust
use wasm_sandbox::security::Capabilities;
use wasm_sandbox::{InstanceConfig, Result, WasmSandbox};

#[tokio::main]
async fn main() -> Result<()> {
    let bytes = std::fs::read("plugin.wasm")?;
    let mut sandbox = WasmSandbox::new()?;
    let module_id = sandbox.load_module(&bytes)?;

    // Least privilege: no network, no filesystem, no environment.
    let config = InstanceConfig {
        capabilities: Capabilities::minimal(),
        ..InstanceConfig::default()
    };
    let instance_id = sandbox.create_instance(module_id, Some(config))?;

    let sum: i32 = sandbox.call_function(instance_id, "add", (20, 22)).await?;
    println!("add = {sum}");
    Ok(())
}
```

The complete, CI-run version is [`examples/plugin_host.rs`](../../examples/plugin_host.rs) (same code, reading `fixtures/test_module.wasm`); see also [`examples/sync_plugin_call.rs`](../../examples/sync_plugin_call.rs), and a small
plugin registry built by the application (its own `PluginManager` struct, not part of the crate) is
[`examples/plugin_ecosystem.rs`](../../examples/plugin_ecosystem.rs).

## Writing the plugin side

A plugin is an ordinary WebAssembly module. Exported functions are **synchronous** (a guest cannot export an
`async fn`); the host awaits the call:

```rust
#[unsafe(no_mangle)]
pub extern "C" fn add(a: i32, b: i32) -> i32 { a + b }
```

Build it for a WebAssembly target (for example `cargo build --target wasm32-wasip1 --release`).

## Permissions per plugin

Grant each plugin only what its manifest asks for, through `Capabilities` and `ResourceLimits` on its
instance configuration. See [Security Configuration](security-config.md) for the capability types and
[Resource Management](resource-management.md) for limits. Network access is a capability grant
(`NetworkCapability`), not a resource limit.

## Reloading a plugin

See [Hot Reload](hot-reload.md): load the new bytes, create an instance, then retire the old one.

## Implementing the traits

If you want the shared vocabulary (manifests, health, validation reports), implement `WasmPlugin` for a
type that owns a `WasmSandbox` and an `InstanceId`, and `PluginRegistry` for the type that stores your
manifests. The trait signatures are in [`src/plugins.rs`](../../src/plugins.rs) and on
[docs.rs](https://docs.rs/wasm-sandbox/latest/wasm_sandbox/plugins/index.html).
