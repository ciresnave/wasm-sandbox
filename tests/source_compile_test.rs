//! `from_source` picks a compiler by file extension. Only Rust (needs `cargo` and the
//! `wasm32-unknown-unknown` target, so not exercised here) and prebuilt `.wasm` are implemented; the other
//! languages report `Unsupported`. These tests need no toolchain: the stubs never touch the file.

use wasm_sandbox::{Error, WasmSandbox};

async fn error_for(path: &str) -> Error {
    match WasmSandbox::from_source(path).await {
        Ok(_) => panic!("{path} unexpectedly built"),
        Err(e) => e,
    }
}

async fn unsupported_operation(path: &str) -> String {
    match error_for(path).await {
        Error::Unsupported {
            operation,
            suggestion,
            ..
        } => {
            assert_eq!(
                suggestion.as_deref(),
                Some("Use Rust compilation instead"),
                "{path}"
            );
            operation
        }
        other => panic!("{path}: expected Unsupported, got {other:?}"),
    }
}

#[tokio::test]
async fn python_is_unsupported() {
    assert_eq!(
        unsupported_operation("no/such/file.py").await,
        "Python compilation"
    );
}

#[tokio::test]
async fn c_and_cpp_are_unsupported() {
    for p in ["a.c", "a.cpp", "a.cc"] {
        assert_eq!(unsupported_operation(p).await, "C/C++ compilation", "{p}");
    }
}

#[tokio::test]
async fn javascript_and_typescript_are_unsupported() {
    for p in ["a.js", "a.ts"] {
        assert_eq!(
            unsupported_operation(p).await,
            "JavaScript/TypeScript compilation",
            "{p}"
        );
    }
}

#[tokio::test]
async fn go_is_unsupported() {
    assert_eq!(unsupported_operation("a.go").await, "Go compilation");
}

#[tokio::test]
async fn an_unknown_extension_names_the_language() {
    match error_for("a.zig").await {
        Error::Unsupported {
            operation,
            suggestion,
            ..
        } => {
            assert_eq!(operation, "compile source language: zig");
            assert!(
                suggestion
                    .unwrap()
                    .contains("rs, py, c, cpp, js, ts, go, wasm")
            );
        }
        other => panic!("expected Unsupported, got {other:?}"),
    }
}

#[tokio::test]
async fn a_path_with_no_extension_is_a_configuration_error() {
    assert!(matches!(
        error_for("noextension").await,
        Error::Configuration { .. }
    ));
}

#[tokio::test]
async fn a_missing_rust_file_is_not_found() {
    match error_for("no/such/file.rs").await {
        Error::NotFound {
            resource_type,
            identifier,
        } => {
            assert_eq!(resource_type, "source file");
            assert!(identifier.contains("file.rs"), "{identifier}");
        }
        other => panic!("expected NotFound, got {other:?}"),
    }
}

#[tokio::test]
async fn a_prebuilt_wasm_file_is_read_and_loaded() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures/test_module.wasm");
    assert!(WasmSandbox::from_source(path).await.is_ok());
}

#[tokio::test]
async fn a_missing_wasm_file_is_a_filesystem_error() {
    assert!(matches!(
        error_for("no/such/module.wasm").await,
        Error::Filesystem { .. }
    ));
}
