The earlier count "28 zero-hit symbols (22 left)" was unverified and is replaced by the list below.

# Zero-hit symbols

A zero-hit symbol is an identifier in single backticks in a tracked Markdown file (CHANGELOG.md and this list excluded) that no tracked `.rs` or `.toml` file mentions and that is not a tracked file's name. Candidates are CamelCase names, snake_case names with an underscore, and names followed by `()`; for `a::b::C` the symbol is `C`.

Regenerate: `python tools/zero_hit_symbols.py` (reads files from `git ls-files`; it first checks that `WasmSandbox` is a hit and `ZzNoSuchSymbol` is not).

Measured at origin/main c2cbdeb plus the doc fixes on this branch: 62 docs scanned, 94 code files, 245 distinct candidates, **37 zero-hit** (the two added since the earlier count, `WasmSandboxError` and `error_handler`, are names the error-handling guide says do not exist). The list is a heuristic, not a verdict: some are deliberate mentions of an API that does not exist ("no `X`"), a sketch marked as not compiling, or another language's binding docs. Each is read before it is changed.

Triage so far (a rough script reading 25 lines of context above each mention, counted by symbol-file pair, so the groups overlap and do not sum to the list length): marked as a deliberate "does not exist" or "does not compile" note, unmarked, and partly marked. Fixed from the unmarked group: the resource-limits snippet in `examples/README.md` and the builder example in `docs/guides/MIGRATION.md`. Those snippets (the `examples/README.md` limits snippet and, in `MIGRATION.md`, the `InstanceConfig` example and the builder example) were compiled with `cargo check` as an example file at 628d991 (exit clean, no errors or warnings, `.build()` checked but never run); the scratch file was not committed. Partly-marked rows read by hand: `IsolationLevel` and `ProductionConfig` also appear where the guide itself defines them (`pub enum IsolationLevel` in `multi-tenant-isolation.md`, `pub struct ProductionConfig` in `production.md`), as the reader's own code, not as crate items; the snippets that import them from `wasm_sandbox` carry the does-not-compile label. `TestBuilder`, `ResourceQuota` and `TenantIsolation` appear only inside labelled snippets. No change needed for those five; the remaining partly-marked rows are not read yet.

| Symbol | Docs naming it |
|---|---|
| `AlertLevel` | docs/guides/resource-management.md |
| `BenchmarkConfig` | docs/guides/benchmarks.md |
| `DiagnosticTools` | docs/guides/troubleshooting.md |
| `ExecutionCache` | docs/guides/examples.md |
| `IsolationLevel` | docs/guides/multi-tenant-isolation.md |
| `MetricsCollector` | docs/guides/monitoring.md |
| `MonitoringConfig` | docs/guides/monitoring.md |
| `MultiTenantSandbox` | docs/guides/multi-tenant-isolation.md |
| `NetworkLimits` | docs/guides/resource-management.md |
| `NetworkStats` | docs/guides/resource-management.md |
| `PerformanceConfig` | docs/guides/performance.md |
| `PluginInterface` | docs/guides/plugin-development.md |
| `PluginMetadata` | docs/guides/examples.md, docs/guides/plugin-development.md |
| `ProductionConfig` | docs/guides/production.md |
| `ProfileConfig` | docs/guides/faq.md |
| `ResourceAllocator` | docs/guides/multi-tenant-isolation.md |
| `ResourceProfile` | docs/guides/resource-management.md |
| `ResourceQuota` | docs/guides/examples.md |
| `SandboxPool` | docs/guides/examples.md |
| `SecurityPolicy` | docs/guides/basic-usage.md, docs/guides/cli-tools.md, docs/guides/development-setup.md, docs/guides/examples.md, docs/guides/extending.md, docs/guides/http-servers.md, docs/guides/mcp-servers.md, docs/guides/plugin-development.md |
| `SecurityProfile` | docs/guides/security-config.md |
| `SerializationFormat` | docs/guides/basic-usage.md, docs/guides/examples.md |
| `StreamConfig` | docs/guides/examples.md, docs/guides/streaming-execution.md |
| `StreamProcessor` | docs/guides/examples.md, docs/guides/streaming-execution.md |
| `StreamingSandbox` | docs/guides/examples.md, docs/guides/streaming-execution.md |
| `TenantConfig` | docs/guides/multi-tenant-isolation.md, docs/guides/security-config.md |
| `TenantContext` | docs/guides/multi-tenant-isolation.md |
| `TenantIsolation` | docs/guides/examples.md |
| `TenantManager` | docs/guides/multi-tenant-isolation.md |
| `TestBuilder` | docs/guides/development-tools.md |
| `WasmError` | docs/guides/basic-usage.md, docs/guides/faq.md |
| `WasmSandboxError` | docs/guides/error-handling.md |
| `alert_callback` | docs/guides/resource-management.md |
| `error_handler` | docs/guides/error-handling.md |
| `hot_reload_enabled` | docs/guides/hot-reload.md |
| `network_callback` | docs/guides/resource-management.md |
| `with_memory_limit` | docs/guides/MIGRATION.md |
