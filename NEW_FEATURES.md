# New Features in v0.4.0

This document summarizes the major new features added in the v0.4.0 release of wasm-sandbox.

## 🧩 WebAssembly Component Model

The WebAssembly Component Model represents the next evolution of WebAssembly, focusing on modularity, composition, and language interoperability.

- **Full Documentation**: [Component Model Guide](./docs/guides/COMPONENT_MODEL.md)
- **Example**: [component_model.rs](./examples/component_model.rs)
- **Feature Flag**: `component-model`

Key capabilities:

- Rich interface types beyond basic WebAssembly types
- Components load and run through the `wasmtime::component` `Linker` (`src/runtime/component.rs`); composing several components is not tested
- Multi-language support with interface-first design
- Enhanced security through interface-based access controls

## 🐍 Python Language Bindings

Use wasm-sandbox directly from Python with a native API that mirrors the Rust interface.

- **Full Documentation**: [Python Bindings Guide](./docs/bindings/PYTHON_BINDINGS.md)
- **Example**: [python_bindings.rs](./examples/python_bindings.rs)
- **Feature Flag**: `python-bindings`

Key capabilities:

- A generated Python package (`src/bindings/python.rs`) whose classes mirror the builder: `WasmSandbox`, `SandboxBuilder`, `run`, `run_with_timeout`
- Seamless type conversion between Python and WebAssembly
- No asyncio support: the generator emits none
- Not published on PyPI: the package is generated from source

## 📊 Streaming APIs for Large Data

Process datasets larger than available memory with efficient streaming interfaces.

- **Full Documentation**: [Streaming APIs Guide](./docs/guides/STREAMING_APIS.md)
- **Example**: [streaming_data.rs](./examples/streaming_data.rs)
- **Feature Flag**: `streaming-apis`

Key capabilities:

- Memory-efficient processing of large datasets
- Both memory and file-based streaming channels
- Zero-copy: not tested (no test or code names it)
- `StreamTransformer` converts a byte stream to a text stream or a JSON stream, and objects to a JSON byte stream (`src/communication/streaming.rs`); there is no pipeline type, and the overhead is not measured, and these functions are not tested
- Built-in backpressure handling

## Using These Features

Enable these features in your Cargo.toml. Of the three flags, `component-model` and `streaming-apis` are declared feature flags that currently enable nothing (placeholders); `python-bindings` enables the `bindings` module:

```toml
[dependencies]
wasm-sandbox = { version = "0.9", features = ["component-model", "python-bindings", "streaming-apis"] }
```

Or individually as needed:

```toml
[dependencies]
wasm-sandbox = { version = "0.9", features = ["streaming-apis"] }
```
