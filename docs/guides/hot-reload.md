# Hot Reload

📖 **[← Back to Documentation](../README.md)** | 🏠 **[← Main README](../../README.md)** | 🚀 **[API Reference](https://docs.rs/wasm-sandbox)**

Replacing a loaded module while the host application keeps running.

## What the crate provides

wasm-sandbox has **no file watcher, no `hot_reload_enabled` builder option and no
automatic reload**. What it gives you are the pieces a reload is made of:

- `WasmSandbox::load_module(bytes)` compiles and registers a module and returns a `ModuleId`.
- `WasmSandbox::create_instance(module_id, config)` makes an instance from it.
- `WasmSandbox::remove_instance(instance_id)` retires an instance.
- `WasmSandbox::call_function(instance_id, name, &params)` calls an export on one instance.

The `HotReload` trait in `wasm_sandbox::plugins` (`check_compatibility`, `hot_reload`,
`rollback`) is a contract for plugin hosts to implement; the crate ships no implementation of it.

## A reload is load, create, then retire

Do it in this order so a bad module never takes down the one that is serving:

1. `load_module(new_bytes)`: a module that does not compile fails here and nothing changes.
2. `create_instance(new_module_id, None)`: a module that cannot be instantiated fails here.
3. Switch your own "current instance" to the new id, then `remove_instance(old_id)`.

Instance state (linear memory, globals) is **not** carried over: the new instance starts fresh.
If your plugin needs state to survive a reload, export functions that save and restore it and
call them yourself around the swap.

The complete, compiled version of this is [`examples/hot_reload.rs`](../../examples/hot_reload.rs):

```text
cargo run --example hot_reload
```

## Watching for changes

Detecting that a file changed is the host's job. The example polls the file's modification
time, which needs no dependency. To react to filesystem events instead, use a crate such as
`notify` and call your reload function from its callback; the reload itself is the same three
steps.

## Calls that overlap a reload

`call_function` runs against one `InstanceId`. A call already running on the old instance is not
interrupted by the swap, and a call that starts after you switched your current id goes to the
new instance. If you need calls to wait for a reload in progress, guard your current-instance
value with your own lock (for example `tokio::sync::RwLock`).
