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
- `src/monitoring.rs:98:26` `>` -> `>=` in `update_memory` (equivalent)
- `src/monitoring.rs:228:25` `>` -> `>=` in `check_resource_limit`, `ExecutionTime` arm (wall clock)

Unviable: `get_detailed_usage` and `get_current_usage` -> `Default::default()`.

Caught since run 4: `take_snapshot_if_needed` -> `()` (:152), `>=` -> `<` (:153) and the deleted `ExecutionTime` arm in `get_utilization` (:272), by the two new tests `snapshots_are_taken_at_most_once_a_second` and `execution_time_utilization_grows_with_the_wall_clock`. Also `update_memory` `>` -> `==` (:98): run 4 listed it unviable and run 5 lists it caught; I did not find out why the classification changed.

## Not yet run

Every other file under `src/`.
