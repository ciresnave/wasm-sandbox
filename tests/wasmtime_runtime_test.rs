//! Direct tests of `WasmtimeRuntime`, its module, instance and function caller.
//! Written to kill the 30 mutants of `src/runtime/wasmtime.rs` that survived the run
//! recorded in docs/MUTATION.md ("Run 19").

use wasm_sandbox::runtime::{
    RuntimeConfig, WasmFunctionCaller, WasmFunctionCallerAsync, WasmInstance, WasmModule,
    WasmRuntime, WasmtimeRuntime,
};
use wasm_sandbox::security::{Capabilities, EnvironmentCapability, ResourceLimits};

const WAT: &str = r#"
(module
  (import "wasi_snapshot_preview1" "environ_sizes_get" (func $esg (param i32 i32) (result i32)))
  (memory (export "memory") 2)
  (func (export "add") (param i32 i32) (result i32) local.get 0 local.get 1 i32.add)
  (func (export "envcount") (result i32)
    (drop (call $esg (i32.const 0) (i32.const 4)))
    (i32.load (i32.const 0)))
)"#;

const NO_MEMORY_WAT: &str = r#"(module (func (export "one") (result i32) i32.const 1))"#;

fn runtime() -> WasmtimeRuntime {
    WasmtimeRuntime::new(&RuntimeConfig::default()).unwrap()
}

fn instance_with(
    rt: &WasmtimeRuntime,
    wat: &str,
    caps: Capabilities,
) -> (Box<dyn WasmModule>, Box<dyn WasmInstance>) {
    let bytes = wat::parse_str(wat).unwrap();
    let module = rt.load_module(&bytes).unwrap();
    let instance = rt
        .create_instance(module.as_ref(), ResourceLimits::default(), caps)
        .unwrap();
    (module, instance)
}

#[test]
fn a_loaded_module_reports_its_size_exports_and_no_name() {
    let rt = runtime();
    let bytes = wat::parse_str(WAT).unwrap();
    let module = rt.load_module(&bytes).unwrap();
    assert_eq!(module.size(), bytes.len());
    assert_ne!(module.size(), 1);
    let mut exports = module.exports();
    exports.sort();
    assert_eq!(exports, vec!["add", "envcount", "memory"]);
    // A module loaded from bytes has no name; the name is never invented.
    assert_eq!(module.name(), None);
}

#[test]
fn a_module_without_exports_lists_none() {
    let rt = runtime();
    let bytes = wat::parse_str("(module)").unwrap();
    let module = rt.load_module(&bytes).unwrap();
    assert!(module.exports().is_empty());
}

#[test]
fn memory_usage_and_size_are_the_exported_memory() {
    let rt = runtime();
    let (_m, instance) = instance_with(&rt, WAT, Capabilities::minimal());
    // Two 64 KiB pages.
    assert_eq!(instance.memory_usage(), 2 * 65536);
    assert_eq!(instance.memory_size(), 2 * 65536);
}

#[test]
fn memory_usage_and_size_are_zero_without_an_exported_memory() {
    let rt = runtime();
    let (_m, instance) = instance_with(&rt, NO_MEMORY_WAT, Capabilities::minimal());
    assert_eq!(instance.memory_usage(), 0);
    assert_eq!(instance.memory_size(), 0);
    // SAFETY: only the Result is inspected; the pointer is not used.
    assert!(unsafe { instance.memory_ptr() }.is_err());
}

#[test]
fn the_exported_memory_is_found_so_its_pointer_is_available() {
    let rt = runtime();
    let (_m, instance) = instance_with(&rt, WAT, Capabilities::minimal());
    // SAFETY: only the Result is inspected; the pointer is not used.
    let ptr = unsafe { instance.memory_ptr() }.unwrap();
    assert!(!ptr.is_null());
}

#[test]
fn no_fuel_is_reported_because_none_is_metered() {
    let rt = runtime();
    let (_m, instance) = instance_with(&rt, WAT, Capabilities::minimal());
    assert_eq!(instance.fuel_usage(), None);
}

#[test]
fn an_unattached_caller_refuses_json_and_msgpack_with_the_function_name() {
    let caller = wasm_sandbox::runtime::wasmtime::WasmtimeFunctionCaller::new();
    let json = caller.call_function_json("add", "[1,2]").unwrap_err();
    assert!(
        matches!(json, wasm_sandbox::Error::UnsupportedOperation { .. }),
        "{json:?}"
    );
    assert!(json.to_string().contains("add"), "{json}");
    let mp = caller.call_function_msgpack("add", &[1]).unwrap_err();
    assert!(
        matches!(mp, wasm_sandbox::Error::UnsupportedOperation { .. }),
        "{mp:?}"
    );
    assert!(mp.to_string().contains("add"), "{mp}");
}

#[tokio::test]
async fn an_unattached_caller_refuses_the_async_calls_too() {
    let caller = wasm_sandbox::runtime::wasmtime::WasmtimeFunctionCaller::new();
    let json = caller.call_function_json_async("add", "[1,2]").await;
    assert!(matches!(
        json,
        Err(wasm_sandbox::Error::UnsupportedOperation { .. })
    ));
    let mp = caller.call_function_msgpack_async("add", &[1]).await;
    assert!(matches!(
        mp,
        Err(wasm_sandbox::Error::UnsupportedOperation { .. })
    ));
}

#[test]
fn metrics_count_modules_and_live_instances() {
    let rt = runtime();
    assert_eq!(rt.get_metrics().active_instances, 0);
    let (_m1, _i1) = instance_with(&rt, WAT, Capabilities::minimal());
    assert_eq!(rt.get_metrics().active_instances, 1);
    let (_m2, _i2) = instance_with(&rt, WAT, Capabilities::minimal());
    assert_eq!(rt.get_metrics().active_instances, 2);
    let (_m3, _i3) = instance_with(&rt, WAT, Capabilities::minimal());
    assert_eq!(rt.get_metrics().active_instances, 3);
    assert_eq!(rt.get_metrics().compiled_modules, 3);
}

#[test]
fn module_ids_are_the_loaded_modules() {
    let rt = runtime();
    assert!(rt.get_module_ids().is_empty());
    let bytes = wat::parse_str(WAT).unwrap();
    let a = rt.load_module(&bytes).unwrap();
    let b = rt.load_module(&bytes).unwrap();
    let mut ids = rt.get_module_ids();
    ids.sort_by_key(|i| i.as_uuid());
    let mut expected = vec![a.id(), b.id()];
    expected.sort_by_key(|i| i.as_uuid());
    assert_eq!(ids, expected);
}

#[test]
fn initialize_replaces_the_configuration_that_create_instance_reads() {
    // The engine is built without fuel metering, so asking for fuel fails; only a configuration
    // that `initialize` really stored makes `create_instance` try to set it.
    let mut rt = WasmtimeRuntime::new(&RuntimeConfig {
        enable_fuel: false,
        ..RuntimeConfig::default()
    })
    .unwrap();
    let bytes = wat::parse_str(WAT).unwrap();
    let module = rt.load_module(&bytes).unwrap();
    let limits = ResourceLimits {
        fuel: Some(1_000),
        ..ResourceLimits::default()
    };
    assert!(
        rt.create_instance(module.as_ref(), limits.clone(), Capabilities::minimal())
            .is_ok()
    );
    rt.initialize(RuntimeConfig {
        enable_fuel: true,
        ..RuntimeConfig::default()
    })
    .unwrap();
    let err = rt
        .create_instance(module.as_ref(), limits, Capabilities::minimal())
        .err()
        .expect("fuel was requested on an engine without fuel metering");
    assert!(err.to_string().contains("fuel"), "{err}");
}

const VAR: &str = "WASM_SANDBOX_TEST_DENYLISTED_VAR";

fn guest_env_count(env: EnvironmentCapability) -> i32 {
    let rt = runtime();
    let mut caps = Capabilities::minimal();
    caps.environment = env;
    let (_m, instance) = instance_with(&rt, WAT, caps);
    instance.call_simple_function("envcount", &[]).unwrap()
}

#[test]
fn a_denylist_hides_only_the_named_variable() {
    // SAFETY: set before any thread of this test reads it; no other test in this file uses it.
    unsafe { std::env::set_var(VAR, "1") };
    let all = std::env::vars().count() as i32;
    assert_eq!(
        guest_env_count(EnvironmentCapability::Denylist(vec![])),
        all
    );
    assert_eq!(
        guest_env_count(EnvironmentCapability::Denylist(vec![VAR.to_string()])),
        all - 1
    );
    assert_eq!(guest_env_count(EnvironmentCapability::None), 0);
    assert_eq!(
        guest_env_count(EnvironmentCapability::Allowlist(vec![VAR.to_string()])),
        1
    );
}
