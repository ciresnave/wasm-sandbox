# Benchmarks

📖 **[← Back to Documentation](../README.md)** | 🏠 **[← Main README](../../README.md)** | 🚀 **[API Reference](https://docs.rs/wasm-sandbox)**

This guide covers the benchmarks the repository really has: two [Criterion](https://crates.io/crates/criterion)
programs in `benches/`. Earlier versions of this page described a larger suite (a `BenchmarkConfig`, batch,
memory and security-level benchmarks, CI regression gates). Those do not exist.

Run them with `cargo bench --bench startup` and `cargo bench --bench communication`. Add `-- --quick` for a short
run. The numbers below are from one `--quick` run on a Windows 11 workstation with the default (Wasmtime)
runtime at ecf4fe4 (0.8.12); they show the order of magnitude, not a promise. Rerun on your hardware.
Criterion prints `[low estimate high]`; the middle value is its best estimate.

## `startup`

Source: `benches/startup.rs`. It loads `fixtures/test_module.wasm` (one exported function, `add`).

| Benchmark | What each iteration does | Best estimate |
|---|---|---|
| `module_loading/load_module` | `WasmSandbox::new()` and `load_module` | 1.45 ms |
| `instance_creation/create_instance` | new sandbox, load, `create_instance`, `remove_instance` | 1.51 ms |
| `function_calls/add/{2,10,100,1000}` | new runtime and sandbox, load, create, one `add(5, 7)` call | 6.19 to 6.64 ms |
| `startup_time/full_startup` | new sandbox, load, create, one `add` call | 2.64 ms |

Two things to know before reading these. Every iteration builds a new sandbox, so these measure setup cost, not
the cost of a call on a warm instance. And the `add/N` parameter is not used by the benchmark body (it is named
`_size`), so the four `add` rows measure the same work; the spread between them is noise plus the cost of
creating a Tokio runtime each time.

