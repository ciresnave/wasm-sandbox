//! Small behaviours of `WasmSandbox` and `InstanceId` that no other test pins down.

use wasm_sandbox::{Error, InstanceId, WasmSandbox};

const MODULE: &[u8] = include_bytes!("../fixtures/test_module.wasm");

fn sandbox_with_instance() -> (WasmSandbox, InstanceId) {
    let mut sandbox = WasmSandbox::new().unwrap();
    let module = sandbox.load_module(MODULE).unwrap();
    let id = sandbox.create_instance(module, None).unwrap();
    (sandbox, id)
}

#[test]
fn instance_id_displays_as_a_uuid_and_ids_differ() {
    let a = InstanceId::new();
    let b = InstanceId::new();
    let text = a.to_string();
    assert_eq!(text.len(), 36, "{text}");
    assert_eq!(text.matches('-').count(), 4, "{text}");
    assert!(text.parse::<uuid::Uuid>().is_ok(), "{text}");
    assert_ne!(a.to_string(), b.to_string());
}

#[tokio::test]
async fn execute_main_echoes_its_arguments() {
    let sandbox = WasmSandbox::new().unwrap();
    let out = sandbox.execute_main(&["--input", "f.txt"]).await.unwrap();
    assert_eq!(out, r#"Executed with args: ["--input", "f.txt"]"#);
}

#[test]
fn reset_instance_succeeds_for_a_known_instance_and_fails_for_an_unknown_one() {
    let (mut sandbox, id) = sandbox_with_instance();
    sandbox.reset_instance(id).unwrap();
    let unknown = InstanceId::new();
    match sandbox.reset_instance(unknown) {
        Err(Error::NotFound { identifier, .. }) => assert_eq!(identifier, unknown.to_string()),
        other => panic!("expected NotFound, got {other:?}"),
    }
}

#[test]
fn get_instance_mut_finds_only_existing_instances() {
    let (mut sandbox, id) = sandbox_with_instance();
    assert!(sandbox.get_instance_mut(id).is_some());
    assert!(sandbox.get_instance_mut(InstanceId::new()).is_none());
    sandbox.remove_instance(id);
    assert!(sandbox.get_instance_mut(id).is_none());
}

/// The generic call path currently echoes `Function <name> called with params: ...`. A result that does not
/// deserialise and mentions "error" or "Error" is reported as a failed call; anything else that carries
/// `"success": true` is reported as a function that is not implemented.
async fn call_reason(function: &str) -> String {
    let (sandbox, id) = sandbox_with_instance();
    let result: wasm_sandbox::Result<i32> = sandbox.call_function(id, function, ()).await;
    match result {
        Err(Error::FunctionCall {
            function_name,
            reason,
        }) => {
            assert_eq!(function_name, function);
            reason
        }
        other => panic!("{function}: expected FunctionCall, got {other:?}"),
    }
}

#[tokio::test]
async fn a_result_mentioning_lowercase_error_is_a_failed_call() {
    let reason = call_reason("make_error_now").await;
    assert!(reason.starts_with("Function call failed:"), "{reason}");
}

#[tokio::test]
async fn a_result_mentioning_capital_error_is_a_failed_call() {
    let reason = call_reason("makeErrorNow").await;
    assert!(reason.starts_with("Function call failed:"), "{reason}");
}

#[tokio::test]
async fn an_unknown_function_is_not_implemented() {
    let reason = call_reason("nothing_special").await;
    assert_eq!(reason, "Function not found or not properly implemented");
}

const MODULE_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures/test_module.wasm");

#[tokio::test]
async fn execute_builds_from_the_source_and_runs_main_with_the_arguments() {
    let out = wasm_sandbox::execute(MODULE_PATH, &["a", "b"])
        .await
        .unwrap();
    assert_eq!(out, r#"Executed with args: ["a", "b"]"#);
}

#[tokio::test]
async fn execute_reports_a_source_that_cannot_be_built() {
    assert!(matches!(
        wasm_sandbox::execute("no/such/file.py", &[]).await,
        Err(Error::Unsupported { .. })
    ));
}

#[tokio::test]
async fn the_builder_memory_limit_becomes_64k_pages_on_the_instance() {
    let sandbox = WasmSandbox::builder()
        .source(MODULE_PATH)
        .memory_limit(64 * 1024 * 1024)
        .timeout_duration(std::time::Duration::from_millis(1234))
        .build()
        .await
        .unwrap();
    let ids = sandbox.instance_ids();
    assert_eq!(ids.len(), 1);
    let config = &sandbox.get_instance(ids[0]).unwrap().config;
    assert_eq!(config.resource_limits.memory.max_memory_pages, 1024);
    assert_eq!(config.startup_timeout_ms, 1234);
}
