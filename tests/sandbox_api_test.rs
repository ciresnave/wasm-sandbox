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
