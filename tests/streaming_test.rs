//! Tests for `streaming`: the config, its builder, and the executor's stream, batch, streaming
//! input and streaming output entry points.
//!
//! The executor is a documented placeholder (it does not call into a sandbox yet), so these tests
//! pin what it does promise: one result per call, the call carried back, the `error_function`
//! failure path, the placeholder result text, and the shape of the output chunks.

use std::time::Duration;

use futures::StreamExt;
use serde_json::{Value, json};
use wasm_sandbox::streaming::StreamingConfigBuilder;
use wasm_sandbox::{
    Error, FunctionCall, StreamingConfig, StreamingConfigExt, StreamingExecution, StreamingExecutor,
};

fn call(name: &str) -> FunctionCall {
    FunctionCall {
        function_name: name.to_string(),
        parameters: vec![json!(1), json!("two")],
        timeout: Some(Duration::from_millis(5)),
    }
}

fn executor() -> StreamingExecutor {
    StreamingExecutor::with_defaults(uuid::Uuid::nil())
}

// ------------------------------------------------------------------ StreamingConfig

#[test]
fn config_default_values_are_the_documented_ones() {
    let c = StreamingConfig::default();
    assert_eq!(c.max_concurrency, 10);
    assert_eq!(c.buffer_size, 1000);
    assert_eq!(c.operation_timeout, Duration::from_secs(30));
    assert!(!c.fail_fast);
    assert!(c.monitor_resources);
}

#[test]
fn builder_new_starts_from_the_defaults() {
    let b = StreamingConfigBuilder::new().build();
    let d = StreamingConfig::default();
    assert_eq!(b.max_concurrency, d.max_concurrency);
    assert_eq!(b.buffer_size, d.buffer_size);
    assert_eq!(b.operation_timeout, d.operation_timeout);
    assert_eq!(b.fail_fast, d.fail_fast);
    assert_eq!(b.monitor_resources, d.monitor_resources);
}

#[test]
fn builder_default_equals_builder_new() {
    let a = StreamingConfigBuilder::default().build();
    let b = StreamingConfigBuilder::new().build();
    assert_eq!(a.max_concurrency, b.max_concurrency);
    assert_eq!(a.buffer_size, b.buffer_size);
}

#[test]
fn builder_each_setter_sets_only_its_own_field() {
    let d = StreamingConfig::default();

    let c = StreamingConfigBuilder::new().max_concurrency(3).build();
    assert_eq!(c.max_concurrency, 3);
    assert_eq!(c.buffer_size, d.buffer_size);

    let c = StreamingConfigBuilder::new().buffer_size(7).build();
    assert_eq!(c.buffer_size, 7);
    assert_eq!(c.max_concurrency, d.max_concurrency);

    let c = StreamingConfigBuilder::new()
        .operation_timeout(Duration::from_millis(250))
        .build();
    assert_eq!(c.operation_timeout, Duration::from_millis(250));
    assert_eq!(c.buffer_size, d.buffer_size);

    let c = StreamingConfigBuilder::new().fail_fast(true).build();
    assert!(c.fail_fast);
    assert!(c.monitor_resources);

    let c = StreamingConfigBuilder::new()
        .monitor_resources(false)
        .build();
    assert!(!c.monitor_resources);
    assert!(!c.fail_fast);
}

#[test]
fn builder_setters_chain() {
    let c = StreamingConfigBuilder::new()
        .max_concurrency(2)
        .buffer_size(4)
        .operation_timeout(Duration::from_secs(1))
        .fail_fast(true)
        .monitor_resources(false)
        .build();
    assert_eq!(
        (c.max_concurrency, c.buffer_size, c.operation_timeout),
        (2, 4, Duration::from_secs(1))
    );
    assert!(c.fail_fast);
    assert!(!c.monitor_resources);
}

#[test]
fn config_ext_builder_returns_a_default_builder() {
    let c = StreamingConfig::builder().max_concurrency(5).build();
    assert_eq!(c.max_concurrency, 5);
    assert_eq!(c.buffer_size, StreamingConfig::default().buffer_size);
}

// ---------------------------------------------------------------- StreamingExecutor

#[tokio::test]
async fn execute_batch_returns_one_result_per_call() {
    let results = executor()
        .execute_batch(vec![call("a"), call("b"), call("c")])
        .await;
    assert_eq!(results.len(), 3);
}

#[tokio::test]
async fn execute_batch_of_nothing_is_empty() {
    let results = executor().execute_batch(Vec::<FunctionCall>::new()).await;
    assert!(results.is_empty());
}

#[tokio::test]
async fn execute_batch_carries_each_call_back_with_its_result() {
    let mut results = executor().execute_batch(vec![call("a"), call("b")]).await;
    results.sort_by(|x, y| x.call.function_name.cmp(&y.call.function_name));
    assert_eq!(results[0].call.function_name, "a");
    assert_eq!(results[1].call.function_name, "b");
    assert_eq!(results[0].call.parameters, vec![json!(1), json!("two")]);
    assert_eq!(results[0].call.timeout, Some(Duration::from_millis(5)));
    assert_eq!(
        results[0].result.as_ref().unwrap(),
        &Value::String("Result for a".to_string())
    );
    assert_eq!(
        results[1].result.as_ref().unwrap(),
        &Value::String("Result for b".to_string())
    );
}

#[tokio::test]
async fn execute_batch_error_function_fails_with_a_function_call_error_and_others_succeed() {
    let results = executor()
        .execute_batch(vec![call("ok"), call("error_function"), call("ok2")])
        .await;
    assert_eq!(results.len(), 3);
    for r in &results {
        if r.call.function_name == "error_function" {
            assert!(matches!(
                r.result,
                Err(Error::FunctionCall { ref function_name, ref reason })
                    if function_name == "error_function" && reason == "Simulated error"
            ));
        } else {
            assert!(r.result.is_ok(), "{}", r.call.function_name);
        }
    }
}

#[tokio::test]
async fn execute_batch_with_fail_fast_still_reports_every_call() {
    // The placeholder executor does not stop early; the flag is carried in the config only.
    let config = StreamingConfig::builder().fail_fast(true).build();
    let e = StreamingExecutor::new(uuid::Uuid::nil(), config);
    let results = e
        .execute_batch(vec![call("error_function"), call("after")])
        .await;
    assert_eq!(results.len(), 2);
}

#[tokio::test]
async fn execute_batch_records_a_small_execution_time_and_no_resource_usage() {
    for monitor in [true, false] {
        let config = StreamingConfig::builder()
            .monitor_resources(monitor)
            .build();
        let e = StreamingExecutor::new(uuid::Uuid::nil(), config);
        let results = e.execute_batch(vec![call("a")]).await;
        assert!(results[0].execution_time < Duration::from_secs(5));
        assert!(results[0].resource_usage.is_none());
    }
}

#[tokio::test]
async fn execute_batch_works_with_one_at_a_time_concurrency() {
    let config = StreamingConfig::builder().max_concurrency(1).build();
    let e = StreamingExecutor::new(uuid::Uuid::nil(), config);
    let results = e
        .execute_batch((0..20).map(|i| call(&format!("f{i}"))))
        .await;
    assert_eq!(results.len(), 20);
}

#[tokio::test]
async fn execute_stream_yields_a_result_per_input_item() {
    let input = futures::stream::iter(vec![call("a"), call("b"), call("error_function")]);
    let out: Vec<_> = executor().execute_stream(input).await.collect().await;
    assert_eq!(out.len(), 3);
    assert_eq!(out.iter().filter(|r| r.result.is_err()).count(), 1);
    assert_eq!(out.iter().filter(|r| r.result.is_ok()).count(), 2);
}

#[tokio::test]
async fn execute_stream_on_an_empty_input_ends_immediately() {
    let input = futures::stream::iter(Vec::<FunctionCall>::new());
    let out: Vec<_> = executor().execute_stream(input).await.collect().await;
    assert!(out.is_empty());
}

#[tokio::test]
async fn execute_with_streaming_input_yields_one_processed_result_per_value() {
    let input = futures::stream::iter(vec![json!(1), json!(2), json!(3)]);
    let out: Vec<_> = executor()
        .execute_with_streaming_input("sum", input)
        .await
        .collect()
        .await;
    assert_eq!(out.len(), 3);
    for r in out {
        assert_eq!(
            r.unwrap(),
            Value::String("Processed sum with input".to_string())
        );
    }
}

#[tokio::test]
async fn execute_with_streaming_input_on_an_empty_stream_yields_nothing() {
    let input = futures::stream::iter(Vec::<Value>::new());
    let out: Vec<_> = executor()
        .execute_with_streaming_input("sum", input)
        .await
        .collect()
        .await;
    assert!(out.is_empty());
}

#[tokio::test]
async fn execute_with_streaming_output_yields_five_numbered_chunks_in_order() {
    let params = [json!("x"), json!(2)];
    let out: Vec<_> = executor()
        .execute_with_streaming_output("gen", &params)
        .await
        .collect()
        .await;
    assert_eq!(out.len(), 5);
    for (i, r) in out.into_iter().enumerate() {
        let v = r.unwrap();
        assert_eq!(v["chunk"], json!(i));
        assert_eq!(v["function"], json!("gen"));
        assert_eq!(v["params"], json!(["x", 2]));
    }
}

#[tokio::test]
async fn execute_with_streaming_output_with_no_parameters_has_an_empty_params_array() {
    let out: Vec<_> = executor()
        .execute_with_streaming_output("gen", &[])
        .await
        .collect()
        .await;
    assert_eq!(out[0].as_ref().unwrap()["params"], json!([]));
}
