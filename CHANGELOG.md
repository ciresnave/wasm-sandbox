# Changelog

## [0.9.4] - 2026-12-29 (allocated by pm-assist; dependencies, tests and docs, not breaking)

- In 0.9.3, further guide and design-document examples imported names the crate does not have and were unlabeled or only partly labeled; each now carries a note naming them.
- Dependencies: tokio 1.55.0, thiserror 2.0.24, uuid 1.30.0, wasmtime and wasmtime-wasi 52.0.1.
- Removed `src/communication/memory_fixed.rs`, which was never compiled.
- Tests for the Wasmtime backend and mutation-testing records; no library behaviour change.
- In 0.9.1, the examples in the basic-usage guide that use `SecurityPolicy` did not compile: the type does not exist (`Capabilities` is the real one); this version labels each such example.
- In 0.9.1, the examples in the cli-tools guide that use `SecurityPolicy` did not compile: the type does not exist (`Capabilities` is the real one); this version labels each such example.
- In 0.9.1, the examples in the development-setup guide that use `SecurityPolicy` did not compile: the type does not exist (`Capabilities` is the real one); this version labels each such example.
- In 0.9.1, the examples in the extending guide that use `SecurityPolicy` did not compile: the type does not exist (`Capabilities` is the real one); this version labels each such example.
- In 0.9.1, the examples in the http-servers guide that use `SecurityPolicy` did not compile: the type does not exist (`Capabilities` is the real one); this version labels each such example.
- In 0.9.1, the examples in the mcp-servers guide that use `SecurityPolicy` did not compile: the type does not exist (`Capabilities` is the real one); this version labels each such example.

## [0.9.3] - 2026-12-28 (allocated by pm-assist; tests and docs only)

- In 0.9.1 the Python bindings page described classes and methods the crate does not have (`SandboxPool`, `call_with_timeout`, `call_batch`, `call_with_audit`, `get_resource_stats`, `allow_network_access`, `from_file`, `from_bytes` and `security_policy`); that was incorrect; the page now marks itself a design sketch.

## [0.9.2] - 2026-12-27 (allocated by pm-assist; docs only)

- The install instructions in the README and the guides name the current version (`0.9`).
- The earlier wording (the README timeout example on "processor.py") was incorrect; it now uses a Rust source.
- The earlier wording (the README dependency line "0.8") was incorrect; it now says "0.9".
- In 0.9.1 the feature guide described the `component-model` and `streaming-apis` flags as capabilities; they enable nothing yet.
- In 0.9.1 the docs said a PyPI package existed and described a complete Python API with asyncio; neither is the case.
- In 0.9.1 the docs listed zero-copy, pipeline and component composition and a full Python API that the code does not provide as described.

## [0.9.1] - 2026-12-26 (allocated by pm-assist; docs only)

- Error-handling guide rewritten against the real errors; one example string changed.

## [0.9.0] - 2026-12-25 (allocated by pm-assist; BREAKING: pre-1.0 minor bump)

- **Breaking:** `call_function`, `call` and `run` run the named export with typed arguments (`i32`, `i64`, `f32`, `f64`, passed as a tuple) and return its result; the result values and the error types returned change. On the Wasmtime backend, a name the module does not export returns `Error::NotFound`; a wrong argument count or type returns `Error::InvalidInput`; a trap returns `Error::WasmRuntime`. The Wasmer backend's JSON caller returns `Error::UnsupportedOperation`.
- README examples are compiled as doctests (`ReadmeDoctests`) and use the real API. Registered host functions are documented as stored, not dispatched.

## [0.8.15] - 2026-12-24 (allocated by pm-assist; docs only)

- Benchmarks guide rewritten against the real benches.

## [0.8.14] - 2026-12-23 (allocated by pm-assist; behaviour change, no public API item changed)

- `.rs` sources now build as written: no injected `add`, no wasm-bindgen or web-sys, and an own temporary target directory. Tests, `docs/MUTATION.md` and a monitoring guide.

## [0.8.12] - 2026-12-20 (allocated by pm-assist; docs only, not breaking)

- Documentation: the streaming execution guide rewritten to the real API. No library change.

## [0.8.11] - 2026-12-19 (allocated by pm-assist; docs only, not breaking)

- Documentation: the plugin guide rewritten to the plugins API, with a new example. No library change.

## [0.8.10] - 2026-12-19 (allocated by pm-assist; docs only, not breaking)

- Documentation: README fresh-eyes trial fixes and the resource-management guide. No library change.

## [0.8.9] - 2026-12-19 (allocated by pm-assist; CI only, not breaking)

- CI only: an MSRV check job and an examples smoke-run job. No library change.

## [0.8.8] - 2026-12-19 (allocated by pm-assist; docs and example only; not breaking)

- Documentation: the hot-reload guide rewritten to the real API with a compiled example; exit rows updated. No library change.

## [0.8.7] - 2026-12-19 (allocated by pm-assist; dependency advisories; not breaking)

### Security

- wasmtime 51.0.2 (RUSTSEC-2026-0691, 0692 and others); dependencies at their latest versions; four unused dev-dependencies dropped.

## [0.8.5] - 2026-12-14 (allocated by pm-assist; dependency advisories; not breaking)

### Security

- `serde_json` minimum -> 1.0.157 (RUSTSEC-2026-0649, 0650, 0659).
- Lock file: `serde` 1.0.230 (1.0.229 was yanked).

### Changed

- Documentation tidy-up. No code change.

## [0.8.4] - 2026-12-06 (allocated by pm-assist; docs only)

- Advisory exits: the ROADMAP gives dated upstream asks and one fallback (drop the Wasmer backend), and the `cargo deny` ignore reasons say the same. No code change.

## [0.8.3] - 2026-12-05 (allocated by pm-assist; test only)

- Test only: `allowed_hosts_network_checks_the_address` reports the port and connection addresses when it fails. The cause of its one failure is still unknown. No code change.

## [0.8.2] - 2026-12-05 (allocated by pm-assist; advisory exits; not breaking)

- `cargo deny` ignores for bincode, paste and proc-macro-error2 renewed to 2027-01-16; the ROADMAP names the exit plan for each. No code change.

## [0.8.1] - 2026-12-05 - Security: wasmtime 51.0.1 (allocated by pm-assist; not breaking)

### Security

- Requires wasmtime and wasmtime-wasi 51.0.1 or newer: it fixes RUSTSEC-2026-0633 to 0648 (memory corruption, host crashes); a lock file at 51.0.0 should update.

## [0.8.0] - 2026-12-04 - Dependency refresh (allocated by pm-assist; **Breaking**)

### Breaking

- Minimum Rust version raised from 1.97 to 1.99 (required by wasmer 7.6).

### Fixed

- Earlier versions could lose a write: on the Wasmer backend (0.7.4 and 0.7.7), a guest's write to a writable directory could report success before the data was in the host file. The write now completes only once the data is there.

### Changed

- wasmtime 50 -> 51, wasmer 7.5 -> 7.6, wasmer-wasix 0.705 -> 0.706; lockfile refreshed.
- `url` 2.5.9 in the lockfile (RUSTSEC-2026-0592, stack overflow).
- `cargo deny` ignores for `pin-utils` and `unsafe-libyaml` dropped (no longer in the tree).
- `chrono` ignore (RUSTSEC-2026-0543) renewed once, to 2027-01-16.
- Removed unused `wasmtime_{backup,new,fixed}.rs` and tracked `.bak` files.


## [0.7.7] - 2026-11-20 - Dependency refresh

### Changed

- wasmtime 50.0.0 -> 50.0.3 (clears 12 wasmtime advisories). `chrono` replaced by `time` (neither appears in the public API; not breaking). Six `cargo deny` ignores, each with its dependency path and expiry 2026-12-17 (chrono remains via wasmer-wasix > wasmer-journal/config > saffron). `cap-std` and the `homepage` field removed from `Cargo.toml`.

## [0.7.6] - shipped in 0.7.7 (2026-11-20) - Network allowlist on the Wasmer backend

### Added

- `NetworkCapability` is now enforced on the Wasmer backend (`wasmer-runtime`, non-Windows), with the same five variants and meaning as for components. A new `PolicyNetworking` wraps wasix's `VirtualNetworking` and reuses `NetworkPolicy`: every `connect`, `bind`, `listen`, accepted connection (a disallowed peer is closed) and UDP datagram (a datagram from a disallowed source is dropped, a send to one is an error) is checked. Raw and ICMP sockets, interface/route/DHCP changes, multicast and broadcast, and name lookups are refused unless the capability is `Full`. A network grant on Wasmer used to return `Error::Capability`; it now works. `HostSpec.secure` is still rejected.
- Tests: `tests/wasmer_wasi_test.rs` drives real loopback sockets from a WAT guest for each variant, and unit tests in `runtime::wasmer_net` cover accept, UDP, and that every `VirtualNetworking` method is overridden.

### Changed

- `tests/wasmer_wasi_test.rs`: the old loopback `connect` helper wrote the socket address in the wrong layout (so its "connect refused" check was vacuous); the new helper uses the layout wasix reads, and the no-grant test now proves a correctly addressed connect is refused.
- Lockfile refreshed (transitive patch updates only).

## [0.7.5] - shipped in 0.7.7 (2026-11-20) - Plan for network on the Wasmer backend

### Added

- `docs/design/wasmer-network.md`: plan (no code) for enforcing `NetworkCapability` on the Wasmer backend by wrapping wasix's `VirtualNetworking` with the existing `NetworkPolicy`.

## [0.7.4] - 2026-10-26 - WASI for the Wasmer backend

### Added

- The Wasmer backend (`wasmer-runtime`, non-Windows) now instantiates modules that import WASI (`wasi_snapshot_preview1`, `wasix_32v1`) through wasix and applies the environment allow/deny-list and filesystem grants (`readable_dirs` read-only, `writable_dirs` read-write, same validation as Wasmtime). Before this a WASI module failed to instantiate on Wasmer, and every env/fs grant was rejected. Modules that import no WASI are instantiated as before.
- Granted directories are served through a confining filesystem (`GrantFs`): read-only grants refuse every mutation, and any path whose real location is outside the granted directory is refused, so a symlink cannot lead the guest out. wasix also refuses to follow symlinks inside a grant.
- `tests/wasmer_wasi_test.rs` observes what a guest can do (read, write, create, delete, `..` escape, symlink escape, environment, a real loopback `connect`).

### Changed

- Network and process grants are still rejected on Wasmer (`Error::Capability`), now with the reason "not supported yet". The guest gets no sockets: wasix's default runtime would hand it host networking, so the runtime is built with networking and the HTTP client removed. stdio is null, as on Wasmtime.
- Differences from Wasmtime: the first granted directory is fd 4, not fd 3 (fd 3 is an empty in-memory root the guest can use as scratch space; it never touches the host).

## [0.7.3] - 2026-10-26 - Fix memory-growth deadlock

### Fixed

- `MemoryResourceTracker::check_allocation` deadlocked whenever a growth-rate limit was set (the default `MemoryLimits` sets one): it locked the same std `Mutex` twice, so calling `check_allocation` with a growth rate set hangs the calling thread. It now takes the lock once. Affects all published versions 0.1.0 through 0.7.2 (measured from the crates.io tarballs). Not reachable from guest code: nothing in the runtime calls it, so only an embedder calling this public API directly was exposed. No advisory; no yank. Closes #19.

### Changed

- Dropped wasmtime's `cache` feature (nothing here used the on-disk compilation cache). It was the only path to `zstd 0.13.3`/`zstd-safe 7.3.0`, which `cargo deny` now flags (RUSTSEC-2026-0391, RUSTSEC-2026-0398, RUSTSEC-2026-0403); wasmtime 50.0.0 pins zstd `^0.13`, below the fixed 0.14.3 / zstd-safe 8.2.0, so a lockfile update could not reach them. zstd is no longer in the dependency tree. **The wasmtime compilation cache (`cache` feature) is therefore no longer enabled**; wasm-sandbox never exposed or used it, but an embedder that relied on it through feature unification (their own `wasmtime` dependency) must enable `cache` themselves, accepting zstd 0.13 until wasmtime moves to a fixed zstd.

## [0.7.2] - 2026-10-25 - Documentation

- Documentation only. No code change.

## [0.7.1] - Unreleased - Documentation

- Documentation only. No code change.

## [0.7.0] - Unreleased - Network enforcement for components

Closes #11: network is enforced where WASI can enforce it (components); everywhere else an unenforceable
grant is an error (core modules since 0.6.0; the Wasmer backend, documented).

### Added

- **`ComponentRuntime::create_instance` works** (it was `UnsupportedOperation`). It builds a WASI preview-2
  context from the instance's capabilities: environment allow-list, filesystem preopens (same rules as
  core modules), and a **network policy**: default deny (no sockets, no name lookups) unless the
  capability grants it. `Loopback`, `AllowedPorts`, `AllowedHosts` (outbound only; names resolved once
  at creation, a changed DNS answer is denied, never allowed) and `Full` are enforced by a
  per-address check; addresses are compared after normalising IPv4-mapped IPv6 forms.
- `ComponentRuntime::create_command_instance` and `WasiComponentInstance::run_command`, which run a
  command component and return a `CommandOutput { exit_code, stdout, stderr }` (output capped at 64 KiB
  each). `call_simple_function("run", &[])` on the boxed instance returns the exit code.
- Tests: pure unit tests of the policy (`src/runtime/network_policy.rs`) and an integration test that
  drives a committed `wasm32-wasip2` guest (`fixtures/net_guest.wasm`; source, build steps and SHA-256
  in `fixtures/net-guest/`, digest asserted in the test).

### Breaking

- `HostSpec { secure: true }` and an unresolvable host name in `AllowedHosts` are `Error::Capability`
  for components (`secure` cannot be enforced at the socket level).
- `Capabilities::development()` no longer grants loopback network (core modules reject any network
  grant, so the preset could not create an instance).

### Fixed

- `ComponentRuntime::new` failed with the default limits (it passed the memory size to wasmtime's
  `max_wasm_stack`, which wasmtime 50 rejects); it no longer does.

## [0.6.1] - Unreleased - Documentation

- Documentation only. No code change.

## [0.6.0] - Unreleased - Enforced filesystem capabilities, loud unsupported grants

Part of #11 (not closed): filesystem is enforced on the Wasmtime backend and unsupported grants are errors there.

### Breaking

- **Grants the Wasmtime backend cannot honour are now `Error::Capability` at `create_instance`**, where
  they were silently ignored before: any `network` other than `NetworkCapability::None`; any `process`
  other than `ProcessCapability::None`; `writable_dirs` without `allow_create` **and** `allow_delete`
  (a writable preopen creates, deletes and modifies together; wasmtime 50 has only read-only and
  read-write preopens); `max_file_size` together with `writable_dirs` (WASI cannot cap file size); and a
  granted directory that does not exist.
- **The Wasmer backend (`wasmer-runtime`, non-Windows) rejects every network, process, environment and
  filesystem grant** with `Error::Capability`: it wires up no WASI yet, so none can be applied. Only
  `Capabilities::minimal()`-style configurations create instances there.
- `AdvancedCapabilities.filesystem.max_file_size` (`FilesystemPolicy`) is now `Option<usize>` and defaults
  to `None` (it defaulted to 10 MB, which would now always be an error). `Capabilities::development()` no
  longer sets `max_file_size` and sets `allow_delete`.
- `WasmSandbox::builder().enable_file_access(true)` now preopens the current directory **read-only** (it
  never grants write access); previously it recorded read/write grants that did nothing.

### Added

- **Filesystem capabilities are applied** (Wasmtime): each `readable_dirs` entry is preopened read-only,
  each `writable_dirs` entry read-write, at the path given (fds start at 3, readable first). The guest
  cannot leave a preopened directory. Tests drive a hand-written WASI guest (`tests/fs_capability_test.rs`).
- Instance creation and guest calls run on a short-lived thread when invoked from a Tokio runtime thread:
  `wasmtime-wasi`'s synchronous preview-1 adapter blocks on a runtime of its own and panicked there
  ("Cannot start a runtime from within a runtime") for any guest that used WASI.

### Not yet

- Network enforcement (needs the component-model path) and WASI for the Wasmer backend: tracked in #11.

## [0.5.3] - Unreleased - README accuracy

### Fixed

- README no longer claims "network and filesystem limits" or `Loopback // Only localhost`. What is enforced today: instruction (fuel) limits and environment-variable allow-lists. Filesystem and network capabilities are not yet applied: the guest gets neither whatever is granted (fails closed). Applies to every earlier release; see #11.
- README security example used APIs that do not exist (`FilesystemCapability::ReadOnly`, `InstanceConfig::max_memory`); replaced with a working one.

### Added

- `.github/CODEOWNERS` (`* @ciresnave`).

## [0.5.2] - Unreleased - Corrected security guide, examples

### Fixed

- `docs/guides/security-config.md` documented an API that never existed (`NetworkCapability::Connect`/`Listen`, list-valued `Capabilities` fields, `SecurityProfile`, `TenantConfig`, builder `.capabilities()`); rewritten against the real API, with a table of which settings the runtime actually applies (only `environment` and fuel today; see #11). Closes #8.

### Added

- `examples/security_config.rs` and `examples/sync_plugin_call.rs` (compiled by CI). The latter shows the supported pattern for #7: a synchronous plugin export called with an awaited host call.

## [0.5.1] - Unreleased - Documentation

- Documentation only. No code change.

## [0.5.0] - Unreleased - Dependency refresh

### Breaking

- **wasmtime / wasmtime-wasi 34 -> 50.** WASI preview1 now comes from `wasmtime_wasi::p1`; `WasmtimeStoreData::wasi` is a `WasiP1Ctx` (was `wasi_common::WasiCtx`).
- **wasmer 6 -> 7.5, wasmer-wasix 0.600 -> 0.705; `wasmer-runtime` is no longer available on Windows.** wasmer 7 has no native compiler backend on Windows (Cranelift and Singlepass both refuse to build); enabling the feature there is now a `compile_error!`. Linux and macOS are unaffected.
- Minimum supported Rust version is now 1.97 (wasmtime 50).
- Engine configuration: `max_wasm_stack` is now 1 MiB. The previous 4 GB value is rejected by wasmtime 50 (`max_wasm_stack` may not exceed `async_stack_size`) and `WasmSandbox::new()` failed with it.

### Changed

- Updated all dependencies to their latest versions (`rand` 0.10, `toml` 1.x, `cap-std` 4, `tokio`, `thiserror`, `uuid`, `chrono`, `rmp-serde`; dev: `criterion` 0.8, `rstest` 0.28, `mockall` 0.15). Supersedes dependabot #6.
- Removed unused dependencies: `wasi-common`, `wit-bindgen`, `wasmtime-component-macro`, `wasmtime-component-util`, `winapi`.
- Added hosted CI (fmt, clippy `-D warnings`, test `--locked`, doc, cargo-deny) and `deny.toml`; code formatted with `cargo fmt`.

## [0.4.1] - 2025-07-16 - Security & Quality Update

### 🔒 Security Fixes

- **Fixed Security Vulnerability**: Resolved RUSTSEC-2024-0438 (Wasmtime Windows device filename sandbox bypass)
- **Dependency Updates**: Updated wasmtime to 34.0.1 which includes security patches
- **Security Documentation**: Updated security advisory documentation

### 🧩 Wasmer Implementation

- **Full Wasmer Support**: Completed full implementation of Wasmer runtime backend
- **Feature Parity**: Wasmer now supports all features previously only available in Wasmtime
- **Runtime Selection**: Both Wasmtime and Wasmer runtimes are now fully functional
- **Performance**: Optimized Wasmer integration for better performance

### 📚 Documentation Updates

- **Updated Documentation**: Corrected all references to Wasmer being a "stub implementation"
- **API Documentation**: Updated runtime selection guide to reflect full Wasmer support
- **Examples**: Added examples demonstrating Wasmer runtime usage

### 🔧 Code Quality

- **Fixed Clippy Warnings**: Resolved unnecessary type cast in wasmer.rs
- **Test Updates**: Updated test comments to reflect full Wasmer implementation
- **Code Cleanup**: Improved code organization and removed outdated comments

### ⚠️ Known Issues

- **Transitive Dependencies**: Some unmaintained dependencies (paste, mach) are pulled in by upstream crates
- **IDNA Vulnerability**: RUSTSEC-2024-0421 in idna crate (transitive dependency from Wasmer ecosystem)
- **Impact**: These issues are low-risk as they are build-time dependencies

### 🎯 Recommendations

- **Runtime Choice**: Both Wasmtime and Wasmer are now production-ready options
- **Feature Flags**: Use `wasmer-runtime` feature for Wasmer support
- **Security**: Monitor upstream dependencies for security updates

## [0.4.0] - 2025-09-01 - Expansion Pack

### 🧩 WebAssembly Component Model

- **Full Component Model Support**: Integration with the next-gen WebAssembly specification
- **Interface Types**: Support for rich interface types with WIT format
- **Component Linking**: Ability to compose and link multiple components together
- **Language Interoperability**: Seamless interaction between components written in different languages

### 🐍 Python Language Bindings

- **Python API**: Complete Python bindings for using wasm-sandbox from Python applications
- **PyPI Package**: Available on PyPI as `wasm-sandbox-py` for easy installation
- **Native Integration**: Transparent marshalling of Python data types to Wasm functions
- **Async Support**: Fully supports Python asyncio for non-blocking operations

### 📊 Streaming APIs for Large Data

- **Memory-Efficient Processing**: Handle datasets larger than available memory
- **Streaming Channels**: Both memory and file-based streaming channels
- **Zero-copy Optimization**: Minimize overhead with efficient data passing
- **Transformation Pipeline**: Chain processing steps with minimal overhead
- **Backpressure Handling**: Built-in mechanisms to handle rate differences

## [0.3.0] - 2025-07-12 - Ease-of-Use Revolution

### 🚀 Major Features - Progressive Complexity API

- **One-Line Execution**: `wasm_sandbox::run()` for dead-simple usage
- **Timeout Support**: `wasm_sandbox::run_with_timeout()` for safety
- **Builder Pattern**: `WasmSandbox::builder()` for progressive complexity
- **Auto-Compilation**: `WasmSandbox::from_source()` with language detection
- **Simplified Methods**: `sandbox.call()` with automatic instance management

### ✨ New APIs

```rust
// Dead simple - one line execution
let result: i32 = wasm_sandbox::run("calculator.rs", "add", &(5, 3)).await?;

// With timeout for safety
let result: String = wasm_sandbox::run_with_timeout(
    "processor.py", "process", &"data", Duration::from_secs(30)
).await?;

// Builder pattern for control
let sandbox = WasmSandbox::builder()
    .source("my_program.rs")
    .timeout_duration(Duration::from_secs(60))
    .memory_limit(64 * 1024 * 1024)
    .enable_file_access(false)
    .build().await?;

// Convenient from_source
let sandbox = WasmSandbox::from_source("my_program.wasm").await?;
let result: i32 = sandbox.call("function_name", &params).await?;
```

### 🧪 Comprehensive Testing

- **14 new test scenarios** covering all API levels
- **Edge case testing** (negative numbers, large values, zero inputs)
- **Error handling validation** (invalid files, functions, timeouts)
- **Concurrent execution testing** (10 parallel sandboxes)
- **Security isolation verification** (multiple sandboxes)
- **Memory limit testing** with various configurations
- **Capability configuration testing** (file access, network)
- **Full workflow integration testing** (all API levels together)

### 📚 Documentation Revolution

- **Complete reorganization** moved from scattered root files to organized `docs/` structure
- **Enhanced README.md** with navigation and progressive complexity examples
- **Comprehensive docs.rs integration** with better module documentation
- **New examples/** including `ease_of_use_demo.rs` showcasing all API levels
- **Multi-language support design** (Rust implemented, Python/C/JS/Go planned)

### 🔧 Technical Improvements

- **Enhanced error handling** with proper error types (`Error::Compilation`, `Error::FileSystem`)
- **Better lifetime management** fixing async/await compatibility issues  
- **Robust auto-compilation system** with temporary directory management
- **Flexible parameter handling** supporting tuples, arrays, and custom types
- **Security-first defaults** with minimal capabilities and network/file access disabled

### 🏗️ Infrastructure

- **Auto-compilation framework** ready for multi-language support
- **Language detection** by file extension with extensible architecture
- **Temporary directory management** for safe compilation environments
- **Comprehensive example suite** demonstrating all features and edge cases

### 📦 PUP Integration Improvements

- **Generic plugin interface** (no longer PUP-specific)
- **Flexible capability configuration** for different security models
- **Builder pattern adoption** for easier configuration
- **Better error reporting** for integration debugging
- **Real-world usage patterns** validated and documented

### 🛠️ Developer Experience

- **Progressive complexity** - start simple, add features as needed
- **Pit of success** design - secure and correct by default
- **Comprehensive examples** covering common patterns
- **Excellent error messages** with actionable guidance
- **Full async/await support** with proper lifetime management

### 🔍 Testing Coverage

| Test Category | Coverage |
|---------------|----------|
| Basic Execution | ✅ 100% |
| Error Handling | ✅ 100% |
| Security Features | ✅ 100% |
| Concurrent Usage | ✅ 100% |
| Edge Cases | ✅ 100% |
| Integration | ✅ 100% |

### Breaking Changes

- Bumped version to 0.3.0 to reflect major API additions
- New APIs are **additive only** - all existing APIs remain unchanged
- Enhanced type safety may require `+ 'static` bounds in some generic contexts

### Migration from v0.2.0

**No breaking changes!** All existing code continues to work. New APIs are purely additive:

```rust
// v0.2.0 (still works)
let mut sandbox = WasmSandbox::new()?;
let module_id = sandbox.load_module(&wasm_bytes)?;
let instance_id = sandbox.create_instance(module_id, None)?;
let result: i32 = sandbox.call_function(instance_id, "add", (5, 3)).await?;

// v0.3.0 (new simplified option)
let result: i32 = wasm_sandbox::run("my_module.wasm", "add", &(5, 3)).await?;
```

## [0.8.6] - 2026-12-17 (allocated by pm-assist; CI only; not breaking)

### Added

- Comprehensive documentation improvements based on PUP integration feedback
- [`MIGRATION.md`](MIGRATION.md) - Complete v0.1.0 → v0.2.0 upgrade guide
- [`API_IMPROVEMENTS.md`](API_IMPROVEMENTS.md) - Detailed roadmap for v0.3.0 improvements
- [`PUP_FEEDBACK_RESPONSE.md`](PUP_FEEDBACK_RESPONSE.md) - Response to real-world integration feedback
- [`examples/README.md`](examples/README.md) - Comprehensive examples overview
- [`examples/file_processor.rs`](examples/file_processor.rs) - Real-world file processing example
- [`examples/plugin_ecosystem.rs`](examples/plugin_ecosystem.rs) - PUP-style plugin system example
- [`examples/basic_usage.rs`](examples/basic_usage.rs) - Simple API demonstration

### Improved

- Documentation coverage increased significantly
- Real-world usage examples for common scenarios
- Error handling patterns and best practices
- Security configuration examples

### Planned for v0.3.0

- Builder pattern for all configuration types
- Simplified function calling API without complex lifetimes
- Enhanced error types with specific categories (Security, Resource, Runtime, Configuration)
- Plugin ecosystem traits and helpers
- Hot reload capabilities
- Streaming execution support
- Advanced observability and metrics

## [0.2.0] - 2025-01-12log

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.2.0] - 2025-01-11

### Added

- **Comprehensive trait-based architecture** with dyn-compatible core traits and extension traits
- **Extension traits** for async and generic operations (`WasmInstanceExt`, `WasmRuntimeExt`, `RpcChannelExt`)
- **Downcasting support** via `as_any()` method on all trait objects
- **Enhanced test suite** with 15 tests covering integration and trait structure validation
- **Complete trait design documentation** (`TRAIT_DESIGN.md`)
- **Benchmark suite** for performance validation
- **Production-grade clippy compliance** with appropriate allow directives

### Improved

- **Code quality**: Eliminated all compiler warnings (20 → 0)
- **Architecture**: Refactored to support both concrete types and trait objects
- **Documentation**: Enhanced with comprehensive trait usage patterns
- **Testing**: Added trait structure tests ensuring dyn-compatibility
- **API design**: Better separation between core and advanced functionality

### Fixed

- **Async function warnings** in extension traits (intentionally allowed for internal APIs)
- **Unused variable warnings** throughout codebase
- **Dead code warnings** for API-design fields

### Changed

- **Breaking**: Core traits are now dyn-compatible (generic methods moved to extension traits)
- **API**: Advanced async/generic operations now require importing extension traits
- **Architecture**: Runtime abstraction now supports trait object usage patterns

### Technical Details

- **Trait Objects**: All core traits (`WasmRuntime`, `WasmInstance`, `WasmModule`) support `dyn` usage
- **Extension Pattern**: Advanced features available through `*Ext` traits
- **Migration Path**: Existing concrete type usage continues to work seamlessly
- **Performance**: Zero-cost abstractions maintained for direct usage

## [0.8.13] - 2026-12-21 (allocated by pm-assist; docs only, not breaking)

## [0.1.0] - 2024-01-XX

### Initial Release

- Initial release of `wasm-sandbox` crate
- Support for Wasmtime and Wasmer WebAssembly runtimes
- Dyn-compatible trait system for runtime abstraction
- Capability-based security model for fine-grained access control
- Resource limits and monitoring (memory, CPU, I/O)
- Flexible host-guest communication channels
- Support for JSON and MessagePack serialization
- Application wrappers for HTTP servers, MCP servers, and CLI tools
- Comprehensive examples and documentation
- Async/await support with tokio
- Benchmarks for performance testing
- Memory-based communication channels
- RPC abstraction layer
- Template system for code generation
- WASI support for filesystem and network operations
- Error handling and logging infrastructure

### Features

- **Security**: Sandbox isolation with configurable capabilities
- **Performance**: Efficient host-guest communication (>1GB/s throughput)
- **Flexibility**: Multiple runtime backends and extensible architecture
- **Ease of Use**: High-level APIs with sensible defaults
- **Monitoring**: Resource usage tracking and limits
- **Async Support**: Full async/await compatibility with tokio

### Dependencies

- `wasmtime` (13.0.0) - Primary WebAssembly runtime
- `wasmer` (3.1.1) - Optional secondary WebAssembly runtime
- `tokio` (1.32.0) - Async runtime
- `serde` (1.0.188) - Serialization framework
- `tracing` (0.1.37) - Logging and instrumentation
- `anyhow` (1.0.75) - Error handling
- `cap-std` (2.0.0) - Capability-based security

### Documentation

- Complete API documentation
- Usage examples for all major features
- Architecture overview
- Security guidelines
- Performance benchmarks
- Contributing guidelines
