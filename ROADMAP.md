# Roadmap

| Item | Why | Status |
|---|---|---|
| Drop the `chrono` ignore (RUSTSEC-2026-0543); renewed once to 2027-01-16, never again | No wasm-sandbox source or manifest uses `chrono`; it comes from `wasmer-wasix` > `wasmer-config` > `saffron` 0.1.0, so there is nothing to migrate here | Blocked upstream (still present with wasmer-wasix 0.706.0, 2026-12-04); re-check 2026-12-11 |
| Drop the other `deny.toml` ignores (bincode RUSTSEC-2025-0141, paste RUSTSEC-2024-0436, proc-macro-error2 RUSTSEC-2026-0173) | Unmaintained crates, transitive through wasmer/wasmtime | Waiting on upstream; expire 2026-12-17. pin-utils and unsafe-libyaml dropped 2026-12-04 (gone with wasmer-wasix 0.706.0) |
| ~~Fix `docs/guides/security-config.md` to the real capability API ([#8](https://github.com/ciresnave/wasm-sandbox/issues/8))~~ | Guide documented an API that never existed | Done in this PR (guide rewritten, `examples/security_config.rs`) |
| ~~Tested sync-plugin + host `.await` example ([#7](https://github.com/ciresnave/wasm-sandbox/issues/7))~~ | Guest-side async is unsupported; working pattern was undocumented | Done in this PR (`examples/sync_plugin_call.rs`) |
| ~~Network capability enforcement + Wasmer loud-reject ([#11](https://github.com/ciresnave/wasm-sandbox/issues/11))~~ | Network is enforced for components; core modules and Wasmer reject unenforceable grants | Done in 0.7.0 (this PR); patent re-sweep for the allowlist design before publish |
| ~~WASI for the Wasmer backend (apply env/filesystem grants)~~ | Wasmer wired up no WASI and rejected every grant | Env, filesystem and network done (network in 0.7.6: `runtime::wasmer_net`, plan in `docs/design/wasmer-network.md`, patent addendum 3). Process on Wasmer: not scheduled |
| Wasmer on Windows | wasmer 7 has no native compiler backend there (Cranelift/Singlepass refuse to build); `wasmer-runtime` is non-Windows only | Revisit when upstream adds one; next dated check 2026-12-17 (with the `deny.toml` row) |
| Find the cause of one `allowed_hosts_network_checks_the_address` failure | Seen once in 1000 runs of `tests/wasmer_wasi_test.rs` on 2026-12-04 (WSL Ubuntu 24.04, 4 cores, with the write fix); the assertion was not captured. 0 failures in a further 3000 runs each with and without the fix | Cause unknown; investigate by 2026-12-18 |
