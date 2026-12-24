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

## `communication`

Source: `benches/communication.rs`. The first two groups benchmark the channel code alone, with no guest on the
other end; the source comments say so. They show the cost of preparing and sending a message, not a round trip.

| Benchmark | What each iteration does | Best estimate |
|---|---|---|
| `memory_channel_throughput/send_receive/{10,100,1000,10000}` | `MemoryChannel::send_to_guest` with a zero-filled message of that many bytes | 231 ns, 262 ns, 271 ns, 250 ns |
| `rpc_channel_calls/json_call/{10,100,1000}` | `call_guest_function_json("test_echo", ...)`; the call is expected to fail because no guest answers, and the result is discarded | 408 ns, 383 ns, 380 ns |
| `sandbox_communication/sandbox_setup_with_module` | new sandbox, load the test module, create an instance | 2.29 ms |

The memory channel numbers do not rise steadily with message size (10000 bytes came out faster than 1000), which
is what noise at this scale looks like. Do not read a throughput figure out of them.

## What is not measured

There is no benchmark of warm-instance calls, of guest memory use, of security levels, or of the Wasmer
backend. `benches/startup_fixed.rs` has no `[[bench]]` entry in `Cargo.toml`; Cargo still discovers it as a third bench target (`cargo metadata` lists `communication`, `startup` and `startup_fixed`), with the default test harness, and it was not run for this guide. If you
need those numbers, add a Criterion benchmark of your own that creates the instance once, outside `b.iter`.
