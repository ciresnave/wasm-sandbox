//! Wasmtime runtime implementation

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use dashmap::DashMap;
use wasmtime::{Config, Engine, Instance, Linker, Memory, Module, Store, Val, ValType};
use wasmtime_wasi::{
    FsPerms, WasiCtxBuilder,
    p1::{WasiP1Ctx, add_to_linker_sync},
};

use crate::error::{Error, Result};
use crate::runtime::{
    ModuleId, RuntimeConfig, RuntimeMetrics, WasmFunctionCaller, WasmFunctionCallerAsync,
    WasmInstance, WasmInstanceState, WasmModule, WasmRuntime,
};
use crate::security::{Capabilities, ResourceLimits};
// Removed unused imports

/// Wasmtime module implementation
pub struct WasmtimeModule {
    /// Module ID
    id: ModuleId,

    /// Module name
    name: Option<String>,

    /// Wasmtime module
    module: Module,

    /// Module exports
    exports: Vec<String>,

    /// Module size in bytes
    size: usize,
}

impl WasmtimeModule {
    /// Create a new Wasmtime module
    pub fn new(module: Module, wasm_bytes: &[u8]) -> Self {
        // Extract exports
        let mut exports = Vec::new();

        // Get all export names from the module
        for export in module.exports() {
            exports.push(export.name().to_string());
        }

        Self {
            id: ModuleId::new(),
            name: None,
            module,
            exports,
            size: wasm_bytes.len(),
        }
    }

    /// Get a reference to the Wasmtime module
    pub fn module(&self) -> &Module {
        &self.module
    }
}

impl WasmModule for WasmtimeModule {
    fn id(&self) -> ModuleId {
        self.id
    }

    fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    fn size(&self) -> usize {
        self.size
    }

    fn exports(&self) -> Vec<String> {
        self.exports.clone()
    }

    fn clone_module(&self) -> Box<dyn WasmModule> {
        Box::new(Self {
            id: self.id,
            name: self.name.clone(),
            module: self.module.clone(),
            exports: self.exports.clone(),
            size: self.size,
        })
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// Store data for Wasmtime instance
pub struct WasmtimeStoreData {
    /// WASI context
    pub wasi: WasiP1Ctx,

    /// Instance state
    state: WasmInstanceState,

    /// Cached memory export
    memory: Option<Memory>,
}

/// Wasmtime instance implementation
pub struct WasmtimeInstance {
    /// Store for the instance (with interior mutability)
    store: Arc<Mutex<Store<WasmtimeStoreData>>>,

    /// Instance
    instance: Instance,

    /// Module ID
    #[allow(dead_code)]
    module_id: ModuleId,
}

impl WasmtimeInstance {
    /// Create a new Wasmtime instance
    pub fn new(
        mut store: Store<WasmtimeStoreData>,
        instance: Instance,
        module_id: ModuleId,
    ) -> Result<Self> {
        // Cache the memory export if available
        let memory = instance
            .get_export(&mut store, "memory")
            .and_then(|ext| ext.into_memory());

        store.data_mut().memory = memory;

        // Update instance state
        store.data_mut().state = WasmInstanceState::Running;

        Ok(Self {
            store: Arc::new(Mutex::new(store)),
            instance,
            module_id,
        })
    }

    /// Helper method to get the memory instance
    fn get_memory(&self) -> Option<Memory> {
        self.store.lock().unwrap().data().memory
    }
}

/// Function caller implementation for Wasmtime
///
/// This value is not attached to an instance, so every call returns [`Error::UnsupportedOperation`].
/// [`WasmInstance::function_caller`] returns a caller attached to its instance.
pub struct WasmtimeFunctionCaller;

impl Default for WasmtimeFunctionCaller {
    fn default() -> Self {
        Self::new()
    }
}

impl WasmtimeFunctionCaller {
    pub fn new() -> Self {
        Self
    }
}

impl WasmFunctionCaller for WasmtimeFunctionCaller {
    fn call_function_json(&self, function_name: &str, _params_json: &str) -> Result<String> {
        Err(Error::UnsupportedOperation {
            message: format!(
                "this function caller is not attached to an instance (function '{function_name}'); use WasmInstance::function_caller"
            ),
        })
    }

    fn call_function_msgpack(
        &self,
        function_name: &str,
        _params_msgpack: &[u8],
    ) -> Result<Vec<u8>> {
        Err(Error::UnsupportedOperation {
            message: format!(
                "MessagePack calls are not implemented (function '{function_name}'); use call_function_json"
            ),
        })
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// The caller of one Wasmtime instance: runs its exports by name with typed JSON arguments.
struct AttachedCaller {
    store: Arc<Mutex<Store<WasmtimeStoreData>>>,
    instance: Instance,
}

impl AttachedCaller {
    fn call_json_blocking(&self, function_name: &str, params_json: &str) -> Result<String> {
        let (store, instance) = (&self.store, &self.instance);
        let invalid = |field: String, reason: String| Error::InvalidInput {
            field,
            reason,
            suggestion: None,
        };

        let parsed: serde_json::Value = serde_json::from_str(params_json)
            .map_err(|e| invalid("params".to_string(), format!("not valid JSON: {e}")))?;
        let args: Vec<serde_json::Value> = match parsed {
            serde_json::Value::Null => Vec::new(),
            serde_json::Value::Array(items) => items,
            single => vec![single],
        };

        let mut store_guard = store.lock().unwrap();
        let func = instance
            .get_func(&mut *store_guard, function_name)
            .ok_or_else(|| Error::NotFound {
                resource_type: "export".to_string(),
                identifier: function_name.to_string(),
            })?;
        let ty = func.ty(&*store_guard);
        let param_types: Vec<ValType> = ty.params().collect();
        if param_types.len() != args.len() {
            return Err(invalid(
                "params".to_string(),
                format!(
                    "function '{function_name}' takes {} argument(s), got {}",
                    param_types.len(),
                    args.len()
                ),
            ));
        }

        let unsupported = |what: String| Error::Unsupported {
            operation: what,
            context: "calling an export by name".to_string(),
            suggestion: Some("use i32, i64, f32 or f64 parameters and results".to_string()),
        };

        let mut vals = Vec::with_capacity(args.len());
        for (i, (value, pty)) in args.iter().zip(&param_types).enumerate() {
            let field = format!("params[{i}]");
            let val = match pty {
                ValType::I32 => value
                    .as_i64()
                    .and_then(|n| i32::try_from(n).ok())
                    .map(Val::I32)
                    .ok_or_else(|| invalid(field, format!("{value} is not an i32")))?,
                ValType::I64 => value
                    .as_i64()
                    .map(Val::I64)
                    .ok_or_else(|| invalid(field, format!("{value} is not an i64")))?,
                ValType::F32 => value
                    .as_f64()
                    .map(|n| Val::F32((n as f32).to_bits()))
                    .ok_or_else(|| invalid(field, format!("{value} is not an f32")))?,
                ValType::F64 => value
                    .as_f64()
                    .map(|n| Val::F64(n.to_bits()))
                    .ok_or_else(|| invalid(field, format!("{value} is not an f64")))?,
                other => {
                    return Err(unsupported(format!(
                        "parameter type {other} of '{function_name}'"
                    )));
                }
            };
            vals.push(val);
        }

        let mut results = Vec::new();
        for rty in ty.results() {
            results.push(match rty {
                ValType::I32 => Val::I32(0),
                ValType::I64 => Val::I64(0),
                ValType::F32 => Val::F32(0),
                ValType::F64 => Val::F64(0),
                other => {
                    return Err(unsupported(format!(
                        "result type {other} of '{function_name}'"
                    )));
                }
            });
        }

        func.call(&mut *store_guard, &vals, &mut results)
            .map_err(|e| Error::WasmRuntime {
                function: function_name.to_string(),
                instance_id: None,
                message: format!("{e:#}"),
            })?;

        let not_finite = || Error::Serialization {
            format: "json".to_string(),
            operation: "serialize".to_string(),
            reason: format!("'{function_name}' returned a NaN or infinite number"),
        };
        let mut out = Vec::with_capacity(results.len());
        for val in &results {
            out.push(match val {
                Val::I32(n) => serde_json::Value::from(*n),
                Val::I64(n) => serde_json::Value::from(*n),
                Val::F32(bits) => serde_json::Number::from_f64(f64::from(f32::from_bits(*bits)))
                    .map(serde_json::Value::Number)
                    .ok_or_else(not_finite)?,
                Val::F64(bits) => serde_json::Number::from_f64(f64::from_bits(*bits))
                    .map(serde_json::Value::Number)
                    .ok_or_else(not_finite)?,
                _ => return Err(unsupported(format!("result of '{function_name}'"))),
            });
        }
        let json = match out.len() {
            0 => serde_json::Value::Null,
            1 => out.remove(0),
            _ => serde_json::Value::Array(out),
        };
        Ok(json.to_string())
    }
}

impl WasmFunctionCaller for AttachedCaller {
    fn call_function_json(&self, function_name: &str, params_json: &str) -> Result<String> {
        // A guest that uses WASI would otherwise panic when called from a Tokio worker thread.
        off_runtime(|| self.call_json_blocking(function_name, params_json))
    }

    fn call_function_msgpack(
        &self,
        function_name: &str,
        _params_msgpack: &[u8],
    ) -> Result<Vec<u8>> {
        Err(Error::UnsupportedOperation {
            message: format!(
                "MessagePack calls are not implemented (function '{function_name}'); use call_function_json"
            ),
        })
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

impl WasmFunctionCallerAsync for WasmtimeFunctionCaller {
    async fn call_function_json_async(
        &self,
        function_name: &str,
        params_json: &str,
    ) -> Result<String> {
        // For now, just call the sync version
        // In a real implementation, this would be truly async
        self.call_function_json(function_name, params_json)
    }

    async fn call_function_msgpack_async(
        &self,
        function_name: &str,
        params_msgpack: &[u8],
    ) -> Result<Vec<u8>> {
        // For now, just call the sync version
        // In a real implementation, this would be truly async
        self.call_function_msgpack(function_name, params_msgpack)
    }
}

impl WasmInstance for WasmtimeInstance {
    fn state(&self) -> WasmInstanceState {
        self.store.lock().unwrap().data().state
    }

    fn memory_usage(&self) -> usize {
        if let Some(memory) = self.get_memory() {
            let store = self.store.lock().unwrap();
            return memory.data_size(&*store);
        }

        0
    }

    fn fuel_usage(&self) -> Option<u64> {
        // Note: Fuel API has changed in Wasmtime 13.0
        // For now, return None until we implement the correct API
        None
    }

    fn reset_fuel(&self) -> Result<()> {
        // Fuel API needs to be updated for Wasmtime 13.0
        Ok(())
    }

    fn add_fuel(&self, _fuel: u64) -> Result<()> {
        // Fuel API needs to be updated for Wasmtime 13.0
        Ok(())
    }

    unsafe fn memory_ptr(&self) -> Result<*mut u8> {
        let memory = self.get_memory().ok_or_else(|| {
            Error::config_error("No memory exported by the module".to_string(), None)
        })?;

        let store = self.store.lock().unwrap();
        let ptr = memory.data_ptr(&*store);
        Ok(ptr)
    }

    fn memory_size(&self) -> usize {
        self.memory_usage()
    }

    fn function_caller(&self) -> Box<dyn WasmFunctionCaller> {
        Box::new(AttachedCaller {
            store: Arc::clone(&self.store),
            instance: self.instance,
        }) as Box<dyn WasmFunctionCaller>
    }

    fn call_simple_function(&self, function_name: &str, params: &[i32]) -> Result<i32> {
        // A guest that uses WASI would otherwise panic when called from a Tokio worker thread.
        off_runtime(|| self.call_simple_function_blocking(function_name, params))
    }
}

impl WasmtimeInstance {
    fn call_simple_function_blocking(&self, function_name: &str, params: &[i32]) -> Result<i32> {
        let mut store_guard = self.store.lock().unwrap();

        // Get the function export
        let func = self
            .instance
            .get_func(&mut *store_guard, function_name)
            .ok_or_else(|| Error::FunctionCall {
                function_name: function_name.to_string(),
                reason: "Function not found".to_string(),
            })?;

        // Convert parameters to wasmtime values
        let args: Vec<Val> = params.iter().map(|&p| Val::I32(p)).collect();

        // Call the function
        let mut results = vec![Val::I32(0)]; // Pre-allocate result
        func.call(&mut *store_guard, &args, &mut results)
            .map_err(|e| Error::FunctionCall {
                function_name: function_name.to_string(),
                reason: format!("Call failed: {}", e),
            })?;

        // Extract the result
        match &results[0] {
            Val::I32(result) => Ok(*result),
            _ => Err(Error::FunctionCall {
                function_name: function_name.to_string(),
                reason: "Unexpected return type".to_string(),
            }),
        }
    }
}

/// Run `f` on a thread that is not driving a Tokio runtime.
///
/// WASI preview 1 (`wasmtime-wasi`'s sync adapter) blocks on a runtime of its own for every call,
/// which panics ("Cannot start a runtime from within a runtime") on a runtime worker thread. When
/// we are on one, `f` runs on a short-lived scoped thread instead; otherwise it runs inline.
pub(crate) fn off_runtime<R: Send>(f: impl FnOnce() -> R + Send) -> R {
    if tokio::runtime::Handle::try_current().is_err() {
        return f();
    }
    std::thread::scope(|scope| match scope.spawn(f).join() {
        Ok(result) => result,
        Err(panic) => std::panic::resume_unwind(panic),
    })
}

/// A directory to preopen for the guest, with the permissions it was granted.
#[derive(Debug, PartialEq)]
pub(crate) struct Preopen {
    pub(crate) host: std::path::PathBuf,
    pub(crate) guest: String,
    pub(crate) perms: FsPerms,
}

/// Refuse capability grants the Wasmtime core-module backend cannot apply.
///
/// A grant that is accepted but does nothing reads as a working permission, so these are
/// errors rather than silent no-ops. WASI preview 1 has no socket API and no process API, cannot
/// grant create, delete and modify separately (a preopen is read-only or read-write) and cannot
/// cap file sizes.
fn validate_capabilities(capabilities: &Capabilities) -> Result<()> {
    use crate::security::{NetworkCapability, ProcessCapability};

    let unsupported = |what: &str, why: &str| {
        Err(Error::Capability {
            message: format!("{what} is not supported by the Wasmtime backend: {why}"),
        })
    };

    if capabilities.network != NetworkCapability::None {
        return unsupported(
            "a network capability",
            "core modules have no socket API, so the guest has no network access; use NetworkCapability::None",
        );
    }
    if capabilities.process != ProcessCapability::None {
        return unsupported(
            "a process capability",
            "the guest cannot start processes; use ProcessCapability::None",
        );
    }

    validate_filesystem(&capabilities.filesystem)
}

/// The filesystem part of [`validate_capabilities`], shared with the component-model backend.
pub(crate) fn validate_filesystem(fs: &crate::security::FilesystemCapability) -> Result<()> {
    let unsupported = |what: &str, why: &str| {
        Err(Error::Capability {
            message: format!("{what} is not supported by the Wasmtime backend: {why}"),
        })
    };

    if !fs.writable_dirs.is_empty() {
        if !(fs.allow_create && fs.allow_delete) {
            return unsupported(
                "writable_dirs without allow_create and allow_delete",
                "a writable preopen allows creating, deleting and modifying files together; set both flags to true",
            );
        }
        if fs.max_file_size.is_some() {
            return unsupported(
                "max_file_size",
                "WASI cannot cap file sizes; set it to None",
            );
        }
    }
    Ok(())
}

/// Directories to preopen, in fd order starting at 3. A directory listed as both readable and
/// writable is mounted once, read-write. The guest sees each directory
/// at the path it was given (with `\` written as `/`).
pub(crate) fn preopen_plan(fs: &crate::security::FilesystemCapability) -> Vec<Preopen> {
    let mut plan: Vec<Preopen> = Vec::new();

    let mut add = |path: &std::path::Path, perms: FsPerms| {
        if let Some(existing) = plan.iter_mut().find(|p| p.host == path) {
            if perms == FsPerms::ReadWrite {
                existing.perms = FsPerms::ReadWrite;
            }
        } else {
            plan.push(Preopen {
                host: path.to_path_buf(),
                guest: path.to_string_lossy().replace('\\', "/"),
                perms,
            });
        }
    };

    for dir in &fs.readable_dirs {
        add(dir, FsPerms::ReadOnly);
    }
    for dir in &fs.writable_dirs {
        add(dir, FsPerms::ReadWrite);
    }
    plan
}

/// Wasmtime runtime implementation
pub struct WasmtimeRuntime {
    /// Wasmtime engine
    engine: Engine,

    /// Configuration
    config: RuntimeConfig,

    /// Loaded modules
    modules: DashMap<ModuleId, Arc<WasmtimeModule>>,

    /// Runtime metrics
    metrics: Mutex<RuntimeMetrics>,
}

impl WasmtimeRuntime {
    /// Create a new Wasmtime runtime
    pub fn new(config: &RuntimeConfig) -> Result<Self> {
        // Create Wasmtime configuration
        let mut wasmtime_config = Config::new();

        // Configure features
        if config.enable_fuel {
            wasmtime_config.consume_fuel(true);
        }

        // Configure memory limits
        if config.enable_memory_limits {
            // Bounds the wasm call stack, not linear memory. Wasmtime 50 rejects a value above
            // `async_stack_size`; the former 4GB setting could never be honoured by a host stack.
            wasmtime_config.max_wasm_stack(1024 * 1024);
        }

        if config.debug_info {
            wasmtime_config.debug_info(true);
        }

        // Configure compilation
        if config.compilation_threads > 0 {
            wasmtime_config.cranelift_opt_level(wasmtime::OptLevel::Speed);
            wasmtime_config.parallel_compilation(true);
        }

        // Configure caching
        if config.cache_modules {
            // Modern Wasmtime versions handle caching differently
            // The caching is usually configured through the engine configuration
            // For now, we'll document this as a feature that needs runtime-specific implementation
            // TODO: Update caching configuration for the current Wasmtime version

            // In newer versions, caching might be configured with:
            // wasmtime_config.cache_config_load_default().ok();
            // But this API has changed, so we'll leave it disabled for now
        }

        // Create engine
        let engine = Engine::new(&wasmtime_config).map_err(|e| {
            Error::config_error(
                format!("Failed to create Wasmtime engine: {}", e),
                Some("Check Wasmtime configuration".to_string()),
            )
        })?;

        Ok(Self {
            engine,
            config: config.clone(),
            modules: DashMap::new(),
            metrics: Mutex::new(RuntimeMetrics {
                compiled_modules: 0,
                active_instances: 0,
                total_memory_usage: 0,
                peak_memory_usage: 0,
                fuel_consumption_rate: None,
                cache_hit_rate: None,
                last_compilation_time_ms: None,
            }),
        })
    }
}

impl WasmtimeRuntime {
    fn create_instance_inner(
        &self,
        module: &dyn WasmModule,
        resources: ResourceLimits,
        capabilities: Capabilities,
    ) -> Result<Box<dyn WasmInstance>> {
        // Try to downcast the module to a WasmtimeModule using the modules map
        let wasmtime_module = if let Some(id) = self.modules.iter().find_map(|m| {
            if m.id() == module.id() {
                Some(m.id())
            } else {
                None
            }
        }) {
            self.modules.get(&id).unwrap().clone()
        } else {
            return Err(Error::InstanceCreation {
                reason: "Module is not a valid Wasmtime module".to_string(),
                instance_id: None,
            });
        };

        // Create WASI context builder
        let mut wasi_builder = WasiCtxBuilder::new();

        // Configure environment variables based on capabilities
        match &capabilities.environment {
            crate::security::EnvironmentCapability::None => {
                // No environment variables
            }
            crate::security::EnvironmentCapability::Allowlist(vars) => {
                // Only allow specific variables
                let env_vars = std::env::vars()
                    .filter(|(k, _)| vars.contains(k))
                    .collect::<HashMap<String, String>>();

                for (k, v) in env_vars {
                    wasi_builder.env(&k, &v);
                }
            }
            crate::security::EnvironmentCapability::Denylist(vars) => {
                // Allow all except specific variables
                let env_vars = std::env::vars()
                    .filter(|(k, _)| !vars.contains(k))
                    .collect::<HashMap<String, String>>();

                for (k, v) in env_vars {
                    wasi_builder.env(&k, &v);
                }
            }
            crate::security::EnvironmentCapability::Full => {
                // Allow all environment variables
                for (k, v) in std::env::vars() {
                    wasi_builder.env(&k, &v);
                }
            }
        }

        // Reject grants this backend cannot apply, then preopen the granted directories.
        // Preopens are the only filesystem access the guest gets; fds 0-2 are stdio, so the
        // first preopened directory is fd 3, in the order returned by `preopen_plan`.
        validate_capabilities(&capabilities)?;
        for dir in preopen_plan(&capabilities.filesystem) {
            wasi_builder
                .preopened_dir(&dir.host, &dir.guest, dir.perms)
                .map_err(|e| Error::Capability {
                    message: format!(
                        "cannot preopen directory '{}' for the guest: {}",
                        dir.host.display(),
                        e
                    ),
                })?;
        }

        // Build the WASI context
        let wasi_ctx = wasi_builder.build_p1();

        // Create the store
        let mut store = Store::new(
            &self.engine,
            WasmtimeStoreData {
                wasi: wasi_ctx,
                state: WasmInstanceState::Created,
                memory: None,
            },
        );

        // Set fuel if enabled
        if self.config.enable_fuel
            && let Some(fuel) = resources.fuel
        {
            store.set_fuel(fuel).map_err(|e| Error::InstanceCreation {
                reason: format!("Failed to set fuel: {}", e),
                instance_id: None,
            })?;
        }

        // Create linker
        let mut linker = Linker::new(&self.engine);

        // Add WASI to the linker
        add_to_linker_sync(&mut linker, |s: &mut WasmtimeStoreData| &mut s.wasi).map_err(|e| {
            Error::InstanceCreation {
                reason: format!("Failed to add WASI to linker: {}", e),
                instance_id: None,
            }
        })?;

        // Add "env" memory if needed by the module
        let memory_type = wasmtime::MemoryType::new(1, None);
        let memory = memory_type
            .and_then(|ty| Memory::new(&mut store, ty))
            .map_err(|e| Error::InstanceCreation {
                reason: format!("Failed to create memory: {}", e),
                instance_id: None,
            })?;

        linker
            .define(&mut store, "env", "memory", memory)
            .map_err(|e| Error::InstanceCreation {
                reason: format!("Failed to define env memory: {}", e),
                instance_id: None,
            })?;

        // Instantiate the module
        let instance = linker
            .instantiate(&mut store, &wasmtime_module.module)
            .map_err(|e| Error::InstanceCreation {
                reason: format!("Failed to instantiate module: {}", e),
                instance_id: None,
            })?;

        // Create the instance
        let instance = WasmtimeInstance::new(store, instance, wasmtime_module.id)?;

        // Update metrics
        {
            let mut metrics = self.metrics.lock().unwrap();
            metrics.active_instances += 1;
        }

        Ok(Box::new(instance) as Box<dyn WasmInstance>)
    }
}

impl WasmRuntime for WasmtimeRuntime {
    fn initialize(&mut self, config: RuntimeConfig) -> Result<()> {
        // Update configuration
        self.config = config;

        Ok(())
    }

    fn load_module(&self, wasm_bytes: &[u8]) -> Result<Box<dyn WasmModule>> {
        // Compile the module
        let start_time = std::time::Instant::now();

        let module = Module::new(&self.engine, wasm_bytes)
            .map_err(|e| Error::module_load_error(format!("Failed to compile module: {}", e)))?;

        let elapsed_ms = start_time.elapsed().as_millis() as u64;

        // Update metrics
        {
            let mut metrics = self.metrics.lock().unwrap();
            metrics.compiled_modules += 1;
            metrics.last_compilation_time_ms = Some(elapsed_ms);
        }

        // Create the module
        let module = Arc::new(WasmtimeModule::new(module, wasm_bytes));
        let id = module.id();

        // Store in the modules map
        self.modules.insert(id, module.clone());

        Ok(Box::new(WasmtimeModule {
            id,
            name: module.name.clone(),
            module: module.module.clone(),
            exports: module.exports.clone(),
            size: module.size,
        }))
    }

    fn get_module(&self, id: ModuleId) -> Result<Arc<dyn WasmModule>> {
        // Get the module
        let module = self
            .modules
            .get(&id)
            .ok_or_else(|| Error::config_error(format!("Module not found: {}", id), None))?;

        // Return as Arc<dyn WasmModule>
        let clone: Box<dyn WasmModule> = Box::new(WasmtimeModule {
            id: module.id,
            name: module.name.clone(),
            module: module.module.clone(),
            exports: module.exports.clone(),
            size: module.size,
        });

        Ok(Arc::from(clone))
    }

    fn create_instance(
        &self,
        module: &dyn WasmModule,
        resources: ResourceLimits,
        capabilities: Capabilities,
    ) -> Result<Box<dyn WasmInstance>> {
        // WASI preview 1 blocks on its own runtime, which panics on a Tokio worker thread.
        off_runtime(|| self.create_instance_inner(module, resources, capabilities))
    }

    fn get_metrics(&self) -> RuntimeMetrics {
        self.metrics.lock().unwrap().clone()
    }

    fn get_module_ids(&self) -> Vec<ModuleId> {
        self.modules.iter().map(|entry| *entry.key()).collect()
    }

    fn shutdown(&self) -> Result<()> {
        // Nothing specific to do for Wasmtime
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::security::FilesystemCapability;
    use std::path::PathBuf;

    fn fs(readable: &[&str], writable: &[&str]) -> FilesystemCapability {
        FilesystemCapability {
            readable_dirs: readable.iter().map(PathBuf::from).collect(),
            writable_dirs: writable.iter().map(PathBuf::from).collect(),
            ..FilesystemCapability::default()
        }
    }

    fn entry(host: &str, perms: FsPerms) -> Preopen {
        Preopen {
            host: PathBuf::from(host),
            guest: host.to_string(),
            perms,
        }
    }

    #[test]
    fn different_directories_are_mounted_separately_with_their_own_permissions() {
        assert_eq!(
            preopen_plan(&fs(&["a"], &["b"])),
            vec![
                entry("a", FsPerms::ReadOnly),
                entry("b", FsPerms::ReadWrite)
            ]
        );
    }

    #[test]
    fn a_directory_both_readable_and_writable_is_mounted_once_read_write() {
        assert_eq!(
            preopen_plan(&fs(&["a"], &["a"])),
            vec![entry("a", FsPerms::ReadWrite)]
        );
    }

    #[test]
    fn a_directory_listed_twice_as_readable_stays_read_only() {
        assert_eq!(
            preopen_plan(&fs(&["a", "a"], &[])),
            vec![entry("a", FsPerms::ReadOnly)]
        );
    }
}
