# Mutation testing record

Tool: cargo-mutants 27.1.0. One section per run. Each run uses `--jobs 1`, its own
`CARGO_TARGET_DIR`, and the build-slot queue:

```
CARGO_TARGET_DIR=target-mut python C:/Projects/tools/build-slot.py -- cargo mutants -f <file> --jobs 1 --no-shuffle
```

## Run 1: `src/security/mod.rs`, base c57b1cb (before the capability tests)

11 mutants: 6 caught, 3 missed, 2 unviable.

Caught:
- `PortRange::contains` -> `true`, -> `false`, `&&` -> `||`, `>=` -> `<`, `<=` -> `>` (line 54)
- `Capabilities::minimal` -> `Default::default()` (line 241)

Missed:
- `Capabilities::development` -> `Default::default()` (line 254)
- `Capabilities::add_custom` -> `()` (line 279)
- `Capabilities::get_custom` -> `None` (line 284)

Unviable (does not compile):
- `PortRange::single` -> `Default::default()` (line 46)
- `Capabilities::get_custom` -> `Some(Box::leak(Box::new(Default::default())))` (line 284)

## Run 2: `src/security/mod.rs`, with `tests/capabilities_presets_test.rs`

Baseline 326 s build + 57 s test. 11 mutants in 17 min: 9 caught, 0 missed, 2 unviable.
The three run 1 misses are now caught. The unviable two are the same as run 1.

The new tests: `development_is_looser_than_minimal_in_the_documented_ways`,
`default_capabilities_are_the_minimal_set`, `custom_capabilities_round_trip`.

## Run 3: `src/monitoring.rs`, base ecf4fe4 (no test touched `ResourceMonitor`)

78 mutants in 2 h: 0 caught, 76 missed, 2 unviable. Every mutant of `ResourceMonitor` survived, because
no test in the crate called it. Unviable (does not compile): `get_detailed_usage` and `get_current_usage` -> `Default::default()` (`DetailedResourceUsage` has no `Default`).

## Run 4: `src/monitoring.rs`, with `tests/monitoring_test.rs` (10 tests)

78 mutants in 2 h: 70 caught, 5 missed, 3 unviable.

Missed:
- `src/monitoring.rs:98:26` `>` -> `>=` in `update_memory`: equivalent. It only differs when `current_bytes == peak_bytes`, and then the assignment writes the same value back.
- `src/monitoring.rs:152:9` `take_snapshot_if_needed` -> `()`
- `src/monitoring.rs:153:51` `>=` -> `<` in `take_snapshot_if_needed`
- `src/monitoring.rs:228:25` `>` -> `>=` in `check_resource_limit` (the `ExecutionTime` arm: the mutant differs from the original only when the elapsed milliseconds equal the limit exactly. The clock keeps advancing between the call that sets the limit and the call that reads it, so any test written to hit that millisecond passes or fails by timing. Left uncaught on purpose rather than add a flaky test)
- `src/monitoring.rs:272:13` delete the `ExecutionTime` arm in `get_utilization`

Unviable: `update_memory` `>` -> `==`; `get_detailed_usage` and `get_current_usage` -> `Default::default()`.

Two more tests were added for the 152, 153 and 272 misses
(`snapshots_are_taken_at_most_once_a_second`, `execution_time_utilization_grows_with_the_wall_clock`); run 5 shows them caught.

## Run 5: `src/monitoring.rs`, with `tests/monitoring_test.rs` (12 tests)

78 mutants in 2 h: 74 caught, 2 missed, 2 unviable.

Missed (both explained under run 4, and kept on purpose):
- `src/monitoring.rs:98:26` `>` -> `>=` in `update_memory` (argued equivalent, not proven: `Default::default()` calls `new()`)
- `src/monitoring.rs:228:25` `>` -> `>=` in `check_resource_limit`, `ExecutionTime` arm (wall clock)

Unviable: `get_detailed_usage` and `get_current_usage` -> `Default::default()`.

Caught since run 4: `take_snapshot_if_needed` -> `()` (:152), `>=` -> `<` (:153) and the deleted `ExecutionTime` arm in `get_utilization` (:272), by the two new tests `snapshots_are_taken_at_most_once_a_second` and `execution_time_utilization_grows_with_the_wall_clock`. Also `update_memory` `>` -> `==` (:98): run 4 listed it unviable and run 5 lists it caught; I did not find out why the classification changed.

## Run 6: `src/lib.rs`, base ecf4fe4 (no new tests)

63 mutants in 58 min: 16 caught, 34 missed, 13 unviable. Lines are `src/lib.rs:line:col: mutation`.
No tests were added for these yet; this run is the baseline.

Missed:
- `227:5: replace execute -> Result<String> with Ok(String::new())`
- `227:5: replace execute -> Result<String> with Ok("xyzzy".into())`
- `248:9: replace <impl std::fmt::Display for InstanceId>::fmt -> std::fmt::Result with Ok(Default::default())`
- `288:9: replace InstanceConfig::builder -> InstanceConfigBuilder with Default::default()`
- `434:50: replace || with && in WasmSandbox::call_function`
- `505:9: replace WasmSandbox::builder -> WasmSandboxBuilder with Default::default()`
- `538:9: replace WasmSandbox::execute_main -> Result<String> with Ok(String::new())`
- `538:9: replace WasmSandbox::execute_main -> Result<String> with Ok("xyzzy".into())`
- `558:9: replace WasmSandbox::get_instance_mut -> Option<&mut SandboxInstance> with None`
- `590:9: replace WasmSandbox::reset_instance -> Result<()> with Ok(())`
- `705:51: replace / with % in WasmSandboxBuilder::build`
- `705:51: replace / with * in WasmSandboxBuilder::build`
- `785:9: delete match arm "rs" in compile_source_to_wasm`
- `786:9: delete match arm "py" in compile_source_to_wasm`
- `787:9: delete match arm "c" | "cpp" | "cc" in compile_source_to_wasm`
- `788:9: delete match arm "js" | "ts" in compile_source_to_wasm`
- `789:9: delete match arm "go" in compile_source_to_wasm`
- `808:5: replace compile_rust_to_wasm -> Result<Vec<u8>> with Ok(vec![])`
- `808:5: replace compile_rust_to_wasm -> Result<Vec<u8>> with Ok(vec![0])`
- `808:5: replace compile_rust_to_wasm -> Result<Vec<u8>> with Ok(vec![1])`
- `812:8: delete ! in compile_rust_to_wasm`
- `923:8: delete ! in compile_rust_to_wasm`
- `949:5: replace compile_python_to_wasm -> Result<Vec<u8>> with Ok(vec![])`
- `949:5: replace compile_python_to_wasm -> Result<Vec<u8>> with Ok(vec![0])`
- `949:5: replace compile_python_to_wasm -> Result<Vec<u8>> with Ok(vec![1])`
- `959:5: replace compile_c_to_wasm -> Result<Vec<u8>> with Ok(vec![])`
- `959:5: replace compile_c_to_wasm -> Result<Vec<u8>> with Ok(vec![0])`
- `959:5: replace compile_c_to_wasm -> Result<Vec<u8>> with Ok(vec![1])`
- `969:5: replace compile_javascript_to_wasm -> Result<Vec<u8>> with Ok(vec![])`
- `969:5: replace compile_javascript_to_wasm -> Result<Vec<u8>> with Ok(vec![0])`
- `969:5: replace compile_javascript_to_wasm -> Result<Vec<u8>> with Ok(vec![1])`
- `979:5: replace compile_go_to_wasm -> Result<Vec<u8>> with Ok(vec![])`
- `979:5: replace compile_go_to_wasm -> Result<Vec<u8>> with Ok(vec![0])`
- `979:5: replace compile_go_to_wasm -> Result<Vec<u8>> with Ok(vec![1])`

Caught:
- `351:9: replace WasmSandbox::load_module -> Result<ModuleId> with Ok(Default::default())`
- `362:9: replace WasmSandbox::create_instance -> Result<InstanceId> with Ok(Default::default())`
- `412:26: replace == with != in WasmSandbox::call_function`
- `553:9: replace WasmSandbox::get_instance -> Option<&SandboxInstance> with None`
- `563:9: replace WasmSandbox::remove_instance -> Option<SandboxInstance> with None`
- `568:9: replace WasmSandbox::instance_ids -> Vec<InstanceId> with vec![]`
- `568:9: replace WasmSandbox::instance_ids -> Vec<InstanceId> with vec![Default::default()]`
- `651:9: replace WasmSandboxBuilder::source -> Self with Default::default()`
- `657:9: replace WasmSandboxBuilder::timeout_duration -> Self with Default::default()`
- `663:9: replace WasmSandboxBuilder::memory_limit -> Self with Default::default()`
- `672:9: replace WasmSandboxBuilder::enable_file_access -> Self with Default::default()`
- `678:9: replace WasmSandboxBuilder::enable_network -> Self with Default::default()`
- `776:5: replace compile_source_to_wasm -> Result<Vec<u8>> with Ok(vec![])`
- `776:5: replace compile_source_to_wasm -> Result<Vec<u8>> with Ok(vec![0])`
- `776:5: replace compile_source_to_wasm -> Result<Vec<u8>> with Ok(vec![1])`
- `790:9: delete match arm "wasm" in compile_source_to_wasm`

Unviable (do not compile):
- `173:5: replace run -> Result<R> with Ok(Default::default())`
- `205:5: replace run_with_timeout -> Result<R> with Ok(Default::default())`
- `342:9: replace WasmSandbox::with_config -> Result<Self> with Ok(Default::default())`
- `403:9: replace WasmSandbox::call_function -> Result<R> with Ok(Default::default())`
- `481:9: replace WasmSandbox::from_source -> Result<Self> with Ok(Default::default())`
- `518:9: replace WasmSandbox::call -> Result<R> with Ok(Default::default())`
- `543:9: replace WasmSandbox::runtime -> &dyn WasmRuntime with Box::leak(Box::new(Default::default()))`
- `548:9: replace WasmSandbox::runtime_mut -> &mut dyn WasmRuntime with Box::leak(Box::new(Default::default()))`
- `553:9: replace WasmSandbox::get_instance -> Option<&SandboxInstance> with Some(Box::leak(Box::new(Default::default())))`
- `558:9: replace WasmSandbox::get_instance_mut -> Option<&mut SandboxInstance> with Some(Box::leak(Box::new(Default::default())))`
- `563:9: replace WasmSandbox::remove_instance -> Option<SandboxInstance> with Some(Default::default())`
- `576:9: replace WasmSandbox::get_instance_resource_usage -> Result<crate::monitoring::DetailedResourceUsage> with Ok(Default::default())`
- `685:9: replace WasmSandboxBuilder::build -> Result<WasmSandbox> with Ok(Default::default())`

## Run 7: `src/lib.rs`, with `tests/sandbox_api_test.rs` (4 tests)

63 mutants in 72 min: 21 caught, 29 missed, 13 unviable (run 6: 16 / 34 / 13).

Newly caught:
- `248:9: replace <impl std::fmt::Display for InstanceId>::fmt -> std::fmt::Result with Ok(Default::default())`
- `538:9: replace WasmSandbox::execute_main -> Result<String> with Ok(String::new())`
- `538:9: replace WasmSandbox::execute_main -> Result<String> with Ok("xyzzy".into())`
- `558:9: replace WasmSandbox::get_instance_mut -> Option<&mut SandboxInstance> with None`
- `590:9: replace WasmSandbox::reset_instance -> Result<()> with Ok(())`

Still missed:
- `227:5: replace execute -> Result<String> with Ok(String::new())`
- `227:5: replace execute -> Result<String> with Ok("xyzzy".into())`
- `288:9: replace InstanceConfig::builder -> InstanceConfigBuilder with Default::default()`
- `434:50: replace || with && in WasmSandbox::call_function`
- `505:9: replace WasmSandbox::builder -> WasmSandboxBuilder with Default::default()`
- `705:51: replace / with % in WasmSandboxBuilder::build`
- `705:51: replace / with * in WasmSandboxBuilder::build`
- `785:9: delete match arm "rs" in compile_source_to_wasm`
- `786:9: delete match arm "py" in compile_source_to_wasm`
- `787:9: delete match arm "c" | "cpp" | "cc" in compile_source_to_wasm`
- `788:9: delete match arm "js" | "ts" in compile_source_to_wasm`
- `789:9: delete match arm "go" in compile_source_to_wasm`
- `808:5: replace compile_rust_to_wasm -> Result<Vec<u8>> with Ok(vec![])`
- `808:5: replace compile_rust_to_wasm -> Result<Vec<u8>> with Ok(vec![0])`
- `808:5: replace compile_rust_to_wasm -> Result<Vec<u8>> with Ok(vec![1])`
- `812:8: delete ! in compile_rust_to_wasm`
- `923:8: delete ! in compile_rust_to_wasm`
- `949:5: replace compile_python_to_wasm -> Result<Vec<u8>> with Ok(vec![])`
- `949:5: replace compile_python_to_wasm -> Result<Vec<u8>> with Ok(vec![0])`
- `949:5: replace compile_python_to_wasm -> Result<Vec<u8>> with Ok(vec![1])`
- `959:5: replace compile_c_to_wasm -> Result<Vec<u8>> with Ok(vec![])`
- `959:5: replace compile_c_to_wasm -> Result<Vec<u8>> with Ok(vec![0])`
- `959:5: replace compile_c_to_wasm -> Result<Vec<u8>> with Ok(vec![1])`
- `969:5: replace compile_javascript_to_wasm -> Result<Vec<u8>> with Ok(vec![])`
- `969:5: replace compile_javascript_to_wasm -> Result<Vec<u8>> with Ok(vec![0])`
- `969:5: replace compile_javascript_to_wasm -> Result<Vec<u8>> with Ok(vec![1])`
- `979:5: replace compile_go_to_wasm -> Result<Vec<u8>> with Ok(vec![])`
- `979:5: replace compile_go_to_wasm -> Result<Vec<u8>> with Ok(vec![0])`
- `979:5: replace compile_go_to_wasm -> Result<Vec<u8>> with Ok(vec![1])`

What the survivors need: a Rust, Python, C, JavaScript or Go compiler on the test machine (`compile_*_to_wasm` and the `compile_source_to_wasm` extension arms), a guest that returns error JSON (`call_function` `||`), and an observable sandbox config (`build()` `/`). `execute` and `from_source` go through the compilers too. No test for these has been written.

## Run 8: `src/lib.rs` (invalid)

The baseline `cargo test` failed in the unmutated tree (an untracked Rust-compile test was in the copied tree),
so no mutants were tested. Nothing is recorded from it.

## Run 9: `src/lib.rs`, with `WASM_SANDBOX_SKIP_RUST_COMPILE=1`

Run with the variable set because `tests/rust_compile_test.rs` runs a nested `cargo build` and each mutant would
rebuild its dependencies. The tree already had `web-sys` removed from the generated `Cargo.toml` template, so line
numbers after about 805 are 6 lower than in runs 6 and 7.

63 mutants in 69 min: 43 caught, 7 missed, 13 unviable.

Missed, with the reason or the test that now covers it:
- `:227:5` `execute` -> `Ok(String::new())` and -> `Ok("xyzzy".into())`: covered since by `execute_builds_from_the_source_and_runs_main_with_the_arguments` (run 10).
- `:288:9` `InstanceConfig::builder` -> `Default::default()`: equivalent; `InstanceConfigBuilder::default()` calls `new()`.
- `:505:9` `WasmSandbox::builder` -> `Default::default()`: equivalent; `WasmSandboxBuilder::default()` calls `new()`.
- `:705:51` `/` -> `%` and `/` -> `*` in `WasmSandboxBuilder::build`: covered since by `the_builder_memory_limit_becomes_64k_pages_on_the_instance` (run 10).
- `:917:8` delete `!` in `compile_rust_to_wasm` (the cargo exit-status check): unconfirmed. The test expected to kill it, `a_rust_file_with_a_syntax_error_reports_the_cargo_failure`, is skipped by the environment variable in this run; run 12 measures it.

Newly caught compared with run 7: `call_function` `||` -> `&&`, the `rs`, `py`, `c`/`cpp`/`cc`, `js`/`ts` and `go`
arms of `compile_source_to_wasm`, and the stubs and Rust function `compile_*_to_wasm` returning `Ok(vec![..])`.

## Run 10: `src/lib.rs`, with `tests/sandbox_api_test.rs` (10 tests) and `WASM_SANDBOX_SKIP_RUST_COMPILE=1`

63 mutants in 58 min: 47 caught, 3 missed, 13 unviable (run 9: 43 / 7 / 13).

Missed, all explained under run 9:
- `src/lib.rs:288:9` `InstanceConfig::builder` -> `Default::default()` (argued equivalent, not proven: `Default::default()` calls `new()`)
- `src/lib.rs:505:9` `WasmSandbox::builder` -> `Default::default()` (argued equivalent, not proven: `Default::default()` calls `new()`)
- `src/lib.rs:901:8` delete `!` in `compile_rust_to_wasm` (unconfirmed: the syntax-error test that should kill it is skipped by the variable here; run 12 measures it)

Newly caught: `execute` -> `Ok(String::new())` and `Ok("xyzzy".into())`, and `build()` `/` -> `%` and `/` -> `*`.

## Run 11: `src/config.rs`, with `tests/config_builder_test.rs` (10 tests)

67 mutants in 2 h: 61 caught, 5 missed, 1 unviable.

Missed:
- `166:9: replace InstanceConfigBuilder::network_deny_all -> Self with Default::default()`
- `195:9: replace InstanceConfigBuilder::network_max_connections -> Self with Default::default()`
- `301:13: replace && with || in InstanceConfigBuilder::convert_capabilities`
- `379:9: replace <impl InstanceConfigExt for InstanceConfig>::builder -> InstanceConfigBuilder with Default::default()`
- `443:9: replace <impl SandboxConfigExt for SandboxConfig>::builder -> SandboxConfigBuilder with Default::default()`

The two `Default::default()` setters (`:166`, `:195`) were missed because no test chained a setter after another; run 13 shows them caught once a chain test exists. `:301` (`&&` -> `||` in `convert_capabilities`) and `:379`, `:443` (`builder()` -> `Default::default()`) are argued equivalent, **reasoned, not proven**: with empty paths `FilesystemCapability::default()` equals what `Capabilities::minimal()` already holds, and the `Default` impls call `new()`. `lifting_filesystem_deny_with_no_paths_grants_nothing` records the empty-paths outcome.

## Run 12: `compile_rust_to_wasm` only (`-f src/lib.rs -F compile_rust_to_wasm`), without `WASM_SANDBOX_SKIP_RUST_COMPILE`

5 mutants: 5 caught.
- `808:5: replace compile_rust_to_wasm -> Result<Vec<u8>> with Ok(vec![])`
- `808:5: replace compile_rust_to_wasm -> Result<Vec<u8>> with Ok(vec![0])`
- `808:5: replace compile_rust_to_wasm -> Result<Vec<u8>> with Ok(vec![1])`
- `812:8: delete ! in compile_rust_to_wasm`
- `903:8: delete ! in compile_rust_to_wasm`

This settles the `:901`/`:917` `delete !` mutants of runs 9 and 10 (the cargo exit-status check, here `:903`): caught. The unmutated baseline of an earlier attempt failed, which exposed that the nested `cargo build` inherited `CARGO_TARGET_DIR`; `tests/rust_compile_target_dir_test.rs` covers that.

## Run 13: `network_deny_all` and `network_max_connections` only (`-f src/config.rs`), with `chained_setters_keep_what_earlier_calls_set`

2 mutants: 2 caught.
- `166:9: replace InstanceConfigBuilder::network_deny_all -> Self with Default::default()`
- `195:9: replace InstanceConfigBuilder::network_max_connections -> Self with Default::default()`


## Driver run: every other source file, one file at a time (base fb64cbf, before the call-API change)

`cargo mutants --jobs 1 -f <file>` through the build slot, with `WASM_SANDBOX_SKIP_RUST_COMPILE=1`. Counts are as cargo-mutants printed them. The per-mutant lists are kept in the lane scratch output, not in this repo; a file with many "missed" has no test that exercises it, so read a count as "not covered", not as "bugs found". `src/runtime/wasmer*.rs` was not run: it needs the `wasmer-runtime` feature, which does not build on Windows.

| File | Mutants | Time | Result |
|---|---|---|---|
| `src/bindings/python.rs` | 17 | 14m | 17 missed |
| `src/communication/channels.rs` | 25 | 34m | 22 missed, 3 unviable |
| `src/communication/io.rs` | 14 | 18m | 10 missed, 4 unviable |
| `src/communication/memory_channel.rs` | 46 | 60m | 45 missed, 1 unviable |
| `src/communication/memory.rs` | 25 | 34m | 23 missed, 2 unviable |
| `src/communication/mod.rs` | 2 | 6m | 1 missed, 1 unviable |
| `src/communication/rpc.rs` | 15 | 21m | 13 missed, 2 unviable |
| `src/communication/streaming.rs` | 128 | 3h | 102 missed, 26 unviable |
| `src/compiler/cargo.rs` | 25 | 36m | 25 missed |
| `src/compiler/mod.rs` | 10 | 17m | 10 missed |
| `src/compiler/wasi.rs` | 26 | 32m | 21 missed, 5 unviable |
| `src/error.rs` | 6 | 5m | 6 unviable (no viable mutant: nothing was tested) |
| `src/runtime/component.rs` | 79 | 58m | 34 missed, 7 caught, 38 unviable |
| `src/runtime/mod.rs` | 4 | 7m | 1 missed, 1 caught, 2 unviable |
| `src/runtime/network_policy.rs` | 26 | 24m | 3 missed, 20 caught, 3 unviable |
| `src/runtime/wasm_common.rs` | 67 | 2h | 65 missed, 2 unviable |
| `src/runtime/wasmtime.rs` | 67 | 63m | 29 missed, 23 caught, 15 unviable |
| `src/security/audit.rs` | 43 | 42m | 29 missed, 14 unviable |
| `src/security/capabilities.rs` | 105 | 2h | 103 missed, 2 unviable |
| `src/security/resource_limits.rs` | 130 | 3h | 111 missed, 7 caught, 12 unviable |
| `src/simple.rs` | 17 | 15m | 7 missed, 10 unviable |
| `src/streaming.rs` | 23 | 18m | 9 missed, 14 unviable |
| `src/templates/cli.rs` | 2 | 7m | 2 missed |
| `src/templates/cli_tool.rs` | 2 | 7m | 2 missed |
| `src/templates/generic.rs` | 2 | 7m | 2 missed |
| `src/templates/http_server.rs` | 2 | 7m | 2 missed |
| `src/templates/mcp_server.rs` | 11 | 19m | 11 missed |
| `src/templates/mod.rs` | 11 | 18m | 10 missed, 1 unviable |
| `src/utils/logging.rs` | 8 | 15m | 8 missed |
| `src/utils/manifest.rs` | 40 | 53m | 38 missed, 2 unviable |
| `src/utils/mod.rs` | 11 | 18m | 10 missed, 1 unviable |
| `src/wrappers/cli_tool.rs` | 7 | 14m | 7 missed |
| `src/wrappers/generic.rs` | 6 | 12m | 6 missed |
| `src/wrappers/http_server_impl.rs` | 13 | 20m | 12 missed, 1 unviable |
| `src/wrappers/http_server.rs` | 13 | 13m | 6 missed, 7 unviable |
| `src/wrappers/mcp_server.rs` | 7 | 12m | 6 missed, 1 unviable |
| `src/wrappers/mod.rs` | 1 | 5m | 1 missed |

## Not yet run

`src/runtime/wasmer*.rs` (needs the `wasmer-runtime` feature; not built on Windows), and `src/runtime/wasmtime.rs` after the call-API change.
