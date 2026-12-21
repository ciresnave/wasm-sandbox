//! `call_function` runs any exported function: typed arguments and results, and distinct errors.
//! The guest is assembled from WAT at test time, so no compiler is needed.

use wasm_sandbox::{Error, InstanceId, WasmSandbox};

const WAT: &str = r#"
(module
  (func (export "mul") (param i32 i32) (result i32) local.get 0 local.get 1 i32.mul)
  (func (export "add64") (param i64 i64) (result i64) local.get 0 local.get 1 i64.add)
  (func (export "half") (param f64) (result f64) local.get 0 f64.const 2 f64.div)
  (func (export "single") (param f32) (result f32) local.get 0 f32.const 1.5 f32.add)
  (func (export "answer") (result i32) i32.const 42)
  (func (export "nothing"))
  (func (export "pair") (result i32 i32) i32.const 1 i32.const 2)
  (func (export "boom") unreachable)
  (func (export "div") (param i32 i32) (result i32) local.get 0 local.get 1 i32.div_s)
  (func (export "nan") (result f64) f64.const nan)
)"#;

fn sandbox() -> (WasmSandbox, InstanceId) {
    let bytes = wat::parse_str(WAT).unwrap();
    let mut sandbox = WasmSandbox::new().unwrap();
    let module = sandbox.load_module(&bytes).unwrap();
    let id = sandbox.create_instance(module, None).unwrap();
    (sandbox, id)
}

#[tokio::test]
async fn an_export_with_any_name_runs() {
    let (s, id) = sandbox();
    let product: i32 = s.call_function(id, "mul", (3, 4)).await.unwrap();
    assert_eq!(product, 12);
}

#[tokio::test]
async fn i64_f64_and_f32_arguments_and_results() {
    let (s, id) = sandbox();
    let big: i64 = s
        .call_function(id, "add64", (4_000_000_000i64, 5_000_000_000i64))
        .await
        .unwrap();
    assert_eq!(big, 9_000_000_000);
    let h: f64 = s.call_function(id, "half", 5.0).await.unwrap();
    assert_eq!(h, 2.5);
    let f: f32 = s.call_function(id, "single", 1.0f32).await.unwrap();
    assert_eq!(f, 2.5);
}

#[tokio::test]
async fn no_argument_no_result_and_several_results() {
    let (s, id) = sandbox();
    let a: i32 = s.call_function(id, "answer", ()).await.unwrap();
    assert_eq!(a, 42);
    let unit: () = s.call_function(id, "nothing", ()).await.unwrap();
    assert_eq!(unit, ());
    let pair: (i32, i32) = s.call_function(id, "pair", ()).await.unwrap();
    assert_eq!(pair, (1, 2));
}

#[tokio::test]
async fn a_missing_export_is_not_found() {
    let (s, id) = sandbox();
    let r: wasm_sandbox::Result<i32> = s.call_function(id, "no_such_export", (1, 2)).await;
    match r {
        Err(Error::NotFound {
            resource_type,
            identifier,
        }) => {
            assert_eq!(resource_type, "export");
            assert_eq!(identifier, "no_such_export");
        }
        other => panic!("expected NotFound, got {other:?}"),
    }
}

#[tokio::test]
async fn the_wrong_number_of_arguments_is_invalid_input() {
    let (s, id) = sandbox();
    for params in [
        serde_json::json!([3]),
        serde_json::json!([1, 2, 3]),
        serde_json::json!(null),
    ] {
        let r: wasm_sandbox::Result<i32> = s.call_function(id, "mul", params.clone()).await;
        match r {
            Err(Error::InvalidInput { field, reason, .. }) => {
                assert_eq!(field, "params", "{params}");
                assert!(reason.contains("takes 2 argument"), "{reason}");
            }
            other => panic!("{params}: expected InvalidInput, got {other:?}"),
        }
    }
}

#[tokio::test]
async fn a_wrongly_typed_argument_is_invalid_input() {
    let (s, id) = sandbox();
    let r: wasm_sandbox::Result<i32> = s.call_function(id, "mul", ("three", 4)).await;
    assert!(
        matches!(r, Err(Error::InvalidInput { ref field, .. }) if field == "params[0]"),
        "{r:?}"
    );
    // 3_000_000_000 does not fit an i32.
    let r: wasm_sandbox::Result<i32> = s.call_function(id, "mul", (3_000_000_000i64, 1)).await;
    assert!(
        matches!(r, Err(Error::InvalidInput { ref field, .. }) if field == "params[0]"),
        "{r:?}"
    );
}

#[tokio::test]
async fn a_trap_is_a_runtime_error_that_names_the_function() {
    let (s, id) = sandbox();
    let r: wasm_sandbox::Result<()> = s.call_function(id, "boom", ()).await;
    match r {
        Err(Error::WasmRuntime { function, .. }) => assert_eq!(function, "boom"),
        other => panic!("expected WasmRuntime, got {other:?}"),
    }
    let r: wasm_sandbox::Result<i32> = s.call_function(id, "div", (1, 0)).await;
    assert!(
        matches!(r, Err(Error::WasmRuntime { ref function, .. }) if function == "div"),
        "{r:?}"
    );
    // The instance still works after a trap.
    let ok: i32 = s.call_function(id, "div", (8, 2)).await.unwrap();
    assert_eq!(ok, 4);
}

#[tokio::test]
async fn a_result_that_is_not_a_json_number_is_a_serialization_error() {
    let (s, id) = sandbox();
    let r: wasm_sandbox::Result<f64> = s.call_function(id, "nan", ()).await;
    assert!(matches!(r, Err(Error::Serialization { .. })), "{r:?}");
}

#[tokio::test]
async fn a_result_of_the_wrong_shape_is_a_function_call_error() {
    let (s, id) = sandbox();
    let r: wasm_sandbox::Result<String> = s.call_function(id, "answer", ()).await;
    assert!(
        matches!(r, Err(Error::FunctionCall { ref function_name, .. }) if function_name == "answer"),
        "{r:?}"
    );
}

#[test]
fn the_json_caller_returns_the_result_and_never_echoes_its_input() {
    let (s, id) = sandbox();
    let caller = s.get_instance(id).unwrap().instance.function_caller();
    assert_eq!(caller.call_function_json("mul", "[6,7]").unwrap(), "42");
    assert_eq!(caller.call_function_json("answer", "null").unwrap(), "42");
    assert_eq!(caller.call_function_json("pair", "[]").unwrap(), "[1,2]");
    assert_eq!(
        caller.call_function_json("nothing", "null").unwrap(),
        "null"
    );
    assert!(caller.call_function_json("mul", "not json").is_err());
}
