//! Tests for `utils::manifest`: parsing (TOML first, then JSON), loading from a path, the
//! defaults of every manifest section, `to_runtime_config`, and `to_capabilities` for every mode,
//! spec format and error. Sizes are observed through `max_file_size` since `parse_size` is private.

use std::path::PathBuf;

use wasm_sandbox::security::{
    EnvironmentCapability, HostSpec, NetworkCapability, PortRange, ProcessCapability,
    RandomCapability, TimeCapability,
};
use wasm_sandbox::utils::manifest::{
    ManifestCapabilities, ManifestCpuLimits, ManifestEnvironmentCapabilities,
    ManifestFilesystemCapabilities, ManifestIoLimits, ManifestMemoryLimits,
    ManifestNetworkCapabilities, ManifestProcessCapabilities, ManifestResourceLimits,
    ManifestRuntime,
};
use wasm_sandbox::{Error, SandboxManifest};

const BASE: &str = "name = \"app\"\nversion = \"1.2.3\"\n";

fn manifest(extra: &str) -> SandboxManifest {
    SandboxManifest::from_str(&format!("{BASE}{extra}")).expect("manifest parses")
}

fn cfg_err<T: std::fmt::Debug>(r: wasm_sandbox::Result<T>, needle: &str) -> bool {
    matches!(r, Err(Error::Configuration { ref message, .. }) if message.contains(needle))
}

fn net(mode: &str, extra: &str) -> wasm_sandbox::Result<NetworkCapability> {
    manifest(&format!(
        "[capabilities.network]\nmode = \"{mode}\"\n{extra}\n"
    ))
    .to_capabilities()
    .map(|c| c.network)
}

fn max_file_size(size: &str) -> Option<u64> {
    manifest(&format!(
        "[capabilities.filesystem]\nmax_file_size = \"{size}\"\n"
    ))
    .to_capabilities()
    .unwrap()
    .filesystem
    .max_file_size
}

// ------------------------------------------------------------------------- parsing

#[test]
fn toml_manifest_parses_with_every_section_defaulted() {
    let m = manifest("");
    assert_eq!(m.name, "app");
    assert_eq!(m.version, "1.2.3");
    assert_eq!(m.description, None);
    assert_eq!(m.runtime.engine, "wasmtime");
    assert_eq!(m.capabilities.network.mode, "none");
    assert_eq!(m.resource_limits.memory.max_memory.as_deref(), Some("64MB"));
}

#[test]
fn toml_description_is_read() {
    let m = manifest("description = \"hello\"\n");
    assert_eq!(m.description.as_deref(), Some("hello"));
}

#[test]
fn json_manifest_parses_when_it_is_not_toml() {
    let m = SandboxManifest::from_str(r#"{"name":"j","version":"9"}"#).unwrap();
    assert_eq!((m.name.as_str(), m.version.as_str()), ("j", "9"));
}

#[test]
fn toml_is_tried_before_json() {
    // Valid TOML wins; the result carries the TOML values.
    assert_eq!(manifest("").name, "app");
}

#[test]
fn garbage_is_a_configuration_error_naming_the_manifest() {
    let r = SandboxManifest::from_str("this is neither toml nor json");
    match r {
        Err(Error::Configuration {
            message,
            suggestion,
            field,
        }) => {
            assert!(
                message.starts_with("Failed to parse manifest:"),
                "{message}"
            );
            assert_eq!(
                suggestion.as_deref(),
                Some("Check manifest syntax - supports both TOML and JSON")
            );
            assert_eq!(field.as_deref(), Some("manifest"));
        }
        other => panic!("expected Configuration, got {other:?}"),
    }
}

#[test]
fn missing_required_fields_are_rejected_in_both_formats() {
    assert!(SandboxManifest::from_str("name = \"only\"\n").is_err());
    assert!(SandboxManifest::from_str(r#"{"name":"only"}"#).is_err());
}

#[test]
fn from_path_reads_a_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("m.toml");
    std::fs::write(&path, BASE).unwrap();
    let m = SandboxManifest::from_path(&path).unwrap();
    assert_eq!(m.name, "app");
}

#[test]
fn from_path_on_a_missing_file_reports_the_read_and_the_path() {
    let path = PathBuf::from("definitely/not/here/manifest.toml");
    match SandboxManifest::from_path(&path) {
        Err(Error::Filesystem {
            operation,
            path: p,
            reason,
        }) => {
            assert_eq!(operation, "read_manifest");
            assert_eq!(p, path);
            assert!(!reason.is_empty());
        }
        other => panic!("expected Filesystem, got {other:?}"),
    }
}

#[test]
fn from_path_with_an_unparsable_file_is_a_configuration_error() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("bad.txt");
    std::fs::write(&path, "nope").unwrap();
    assert!(cfg_err(
        SandboxManifest::from_path(&path),
        "Failed to parse manifest"
    ));
}

// ------------------------------------------------------------------------ defaults

#[test]
fn section_defaults_are_the_documented_values() {
    let r = ManifestRuntime::default();
    assert_eq!(r.engine, "wasmtime");
    assert!(!r.debug);
    assert!(r.cache_modules);
    assert_eq!(r.compilation_threads, num_cpus::get());

    let n = ManifestNetworkCapabilities::default();
    assert_eq!(n.mode, "none");
    assert!(n.allowed_hosts.is_empty() && n.allowed_ports.is_empty());

    let f = ManifestFilesystemCapabilities::default();
    assert!(f.readable_dirs.is_empty() && f.writable_dirs.is_empty());
    assert!(!f.allow_create && !f.allow_delete);
    assert_eq!(f.max_file_size, None);

    let e = ManifestEnvironmentCapabilities::default();
    assert_eq!(e.mode, "none");
    assert!(e.vars.is_empty());

    let p = ManifestProcessCapabilities::default();
    assert!(!p.allow_execution && p.allowed_commands.is_empty());

    let c = ManifestCapabilities::default();
    assert_eq!(c.time_mode, "readonly");
    assert_eq!(c.random_mode, "pseudo");
    assert!(c.custom.is_empty());

    let m = ManifestMemoryLimits::default();
    assert_eq!(m.max_memory.as_deref(), Some("64MB"));
    assert_eq!(m.reserved_memory.as_deref(), Some("16MB"));

    let cpu = ManifestCpuLimits::default();
    assert_eq!(cpu.max_execution_time.as_deref(), Some("10s"));
    assert_eq!(cpu.cpu_usage_percentage, Some(50));
    assert_eq!(cpu.max_threads, Some(1));

    let io = ManifestIoLimits::default();
    assert_eq!(io.max_read_bytes.as_deref(), Some("10MB"));
    assert_eq!(io.max_write_bytes.as_deref(), Some("5MB"));
    assert_eq!(io.max_open_files, Some(10));

    let l = ManifestResourceLimits::default();
    assert_eq!(l.memory.max_memory.as_deref(), Some("64MB"));
    assert_eq!(l.cpu.max_threads, Some(1));
    assert_eq!(l.io.max_open_files, Some(10));
}

#[test]
fn a_runtime_table_gets_serde_defaults_for_the_fields_it_omits() {
    let m = manifest("[runtime]\nengine = \"wasmer\"\n");
    assert_eq!(m.runtime.engine, "wasmer");
    assert!(!m.runtime.debug);
    assert!(m.runtime.cache_modules);
    assert_eq!(m.runtime.compilation_threads, num_cpus::get());
}

// ------------------------------------------------------------- to_runtime_config

#[test]
fn runtime_config_follows_the_manifest_runtime_section() {
    let m = manifest(
        "[runtime]\nengine = \"wasmtime\"\ndebug = true\ncache_modules = false\ncompilation_threads = 3\n",
    );
    let c = m.to_runtime_config();
    assert!(c.enable_fuel);
    assert!(c.enable_memory_limits);
    assert!(c.native_stack_trace);
    assert!(c.debug_info);
    assert!(!c.cache_modules);
    assert_eq!(c.compilation_threads, 3);
    assert_eq!(c.cache_directory, None);
}

#[test]
fn runtime_config_without_debug_turns_the_debug_outputs_off() {
    let c = manifest("").to_runtime_config();
    assert!(!c.native_stack_trace);
    assert!(!c.debug_info);
    assert!(c.cache_modules);
}

// ------------------------------------------------------------ to_capabilities: network

#[test]
fn network_fixed_modes() {
    assert_eq!(net("none", "").unwrap(), NetworkCapability::None);
    assert_eq!(net("loopback", "").unwrap(), NetworkCapability::Loopback);
    assert_eq!(net("full", "").unwrap(), NetworkCapability::Full);
}

#[test]
fn network_default_manifest_is_none() {
    assert_eq!(
        manifest("").to_capabilities().unwrap().network,
        NetworkCapability::None
    );
}

#[test]
fn network_unknown_mode_is_rejected_with_the_mode_in_the_message() {
    assert!(cfg_err(net("weird", ""), "Invalid network mode: weird"));
}

#[test]
fn network_allowed_hosts_single_port_and_range() {
    let c = net(
        "allowed_hosts",
        "allowed_hosts = [\"a.com:80\", \"b.com:8000-8010\"]",
    )
    .unwrap();
    assert_eq!(
        c,
        NetworkCapability::AllowedHosts(vec![
            HostSpec {
                host: "a.com".to_string(),
                ports: Some(PortRange::single(80)),
                secure: true,
            },
            HostSpec {
                host: "b.com".to_string(),
                ports: Some(PortRange::new(8000, 8010)),
                secure: true,
            },
        ])
    );
}

#[test]
fn network_allowed_hosts_empty_list_is_an_empty_allow_list() {
    assert_eq!(
        net("allowed_hosts", "").unwrap(),
        NetworkCapability::AllowedHosts(vec![])
    );
}

#[test]
fn network_allowed_hosts_rejects_malformed_specs() {
    for (spec, msg) in [
        ("nohost", "Invalid host spec: nohost"),
        ("a:b:c", "Invalid host spec: a:b:c"),
        ("h:1-2-3", "Invalid port range: 1-2-3"),
        ("h:x", "Invalid port: x"),
        ("h:70000", "Invalid port: 70000"),
        ("h:x-5", "Invalid port: x"),
        ("h:5-y", "Invalid port: y"),
        ("h:5-70000", "Invalid port: 70000"),
    ] {
        let r = net("allowed_hosts", &format!("allowed_hosts = [\"{spec}\"]"));
        assert!(cfg_err(r, msg), "{spec}");
    }
}

#[test]
fn network_allowed_ports_single_and_range() {
    let c = net("allowed_ports", "allowed_ports = [\"80\", \"9000-9002\"]").unwrap();
    assert_eq!(
        c,
        NetworkCapability::AllowedPorts(vec![PortRange::single(80), PortRange::new(9000, 9002)])
    );
}

#[test]
fn network_allowed_ports_rejects_malformed_specs() {
    for (spec, msg) in [
        ("1-2-3", "Invalid port range: 1-2-3"),
        ("x", "Invalid port: x"),
        ("65536", "Invalid port: 65536"),
        ("x-5", "Invalid port: x"),
        ("5-y", "Invalid port: y"),
    ] {
        let r = net("allowed_ports", &format!("allowed_ports = [\"{spec}\"]"));
        assert!(cfg_err(r, msg), "{spec}");
    }
}

#[test]
fn network_mode_is_exact_and_case_sensitive() {
    assert!(net("Full", "").is_err());
    assert!(net("", "").is_err());
}

// --------------------------------------------------------- to_capabilities: filesystem

#[test]
fn filesystem_dirs_and_flags_are_carried_over() {
    let m = manifest(
        "[capabilities.filesystem]\nreadable_dirs = [\"/r1\", \"/r2\"]\nwritable_dirs = [\"/w\"]\nallow_create = true\nallow_delete = true\n",
    );
    let fs = m.to_capabilities().unwrap().filesystem;
    assert_eq!(
        fs.readable_dirs,
        [PathBuf::from("/r1"), PathBuf::from("/r2")]
    );
    assert_eq!(fs.writable_dirs, [PathBuf::from("/w")]);
    assert!(fs.allow_create);
    assert!(fs.allow_delete);
    assert_eq!(fs.max_file_size, None);
}

#[test]
fn filesystem_flags_default_to_false() {
    let fs = manifest("").to_capabilities().unwrap().filesystem;
    assert!(!fs.allow_create);
    assert!(!fs.allow_delete);
    assert!(fs.readable_dirs.is_empty() && fs.writable_dirs.is_empty());
}

#[test]
fn filesystem_create_and_delete_are_independent() {
    let m = manifest("[capabilities.filesystem]\nallow_create = true\n");
    let fs = m.to_capabilities().unwrap().filesystem;
    assert!(fs.allow_create && !fs.allow_delete);
    let m = manifest("[capabilities.filesystem]\nallow_delete = true\n");
    let fs = m.to_capabilities().unwrap().filesystem;
    assert!(!fs.allow_create && fs.allow_delete);
}

#[test]
fn file_size_units_use_powers_of_1024() {
    for (s, bytes) in [
        ("100", 100),
        ("100B", 100),
        ("1K", 1024),
        ("1KB", 1024),
        ("1M", 1024 * 1024),
        ("1MB", 1024 * 1024),
        ("1G", 1024 * 1024 * 1024),
        ("2GB", 2 * 1024 * 1024 * 1024),
        ("10MB", 10 * 1024 * 1024),
    ] {
        assert_eq!(max_file_size(s), Some(bytes), "{s}");
    }
}

#[test]
fn file_size_accepts_fractions_spaces_case_and_surrounding_whitespace() {
    assert_eq!(max_file_size("1.5K"), Some(1536));
    assert_eq!(max_file_size("0.5MB"), Some(512 * 1024));
    assert_eq!(max_file_size("5 kb"), Some(5 * 1024));
    assert_eq!(max_file_size("  7mb  "), Some(7 * 1024 * 1024));
    assert_eq!(max_file_size("3b"), Some(3));
}

#[test]
fn file_size_that_does_not_parse_leaves_the_limit_unset() {
    for bad in ["", "   ", "abc", "MB", "5TB", "5XB", "1.2.3", "1..2"] {
        assert_eq!(max_file_size(bad), None, "{bad:?}");
    }
}

// -------------------------------------------------------- to_capabilities: environment

fn env(mode: &str, vars: &str) -> wasm_sandbox::Result<EnvironmentCapability> {
    manifest(&format!(
        "[capabilities.environment]\nmode = \"{mode}\"\nvars = [{vars}]\n"
    ))
    .to_capabilities()
    .map(|c| c.environment)
}

#[test]
fn environment_modes() {
    assert_eq!(env("none", "").unwrap(), EnvironmentCapability::None);
    assert_eq!(env("full", "").unwrap(), EnvironmentCapability::Full);
    assert_eq!(
        env("allowlist", "\"A\", \"B\"").unwrap(),
        EnvironmentCapability::Allowlist(vec!["A".to_string(), "B".to_string()])
    );
    assert_eq!(
        env("denylist", "\"SECRET\"").unwrap(),
        EnvironmentCapability::Denylist(vec!["SECRET".to_string()])
    );
}

#[test]
fn environment_default_manifest_is_none() {
    assert_eq!(
        manifest("").to_capabilities().unwrap().environment,
        EnvironmentCapability::None
    );
}

#[test]
fn environment_unknown_mode_is_rejected() {
    assert!(cfg_err(env("some", ""), "Invalid environment mode: some"));
}

// ----------------------------------------------------------- to_capabilities: process

fn process(extra: &str) -> ProcessCapability {
    manifest(&format!("[capabilities.process]\n{extra}\n"))
        .to_capabilities()
        .unwrap()
        .process
}

#[test]
fn process_is_none_unless_execution_is_allowed() {
    assert_eq!(process(""), ProcessCapability::None);
    assert_eq!(
        process("allow_execution = false\nallowed_commands = [\"ls\"]"),
        ProcessCapability::None
    );
}

#[test]
fn process_allowed_without_a_command_list_is_full() {
    assert_eq!(process("allow_execution = true"), ProcessCapability::Full);
}

#[test]
fn process_allowed_with_commands_is_that_list() {
    assert_eq!(
        process("allow_execution = true\nallowed_commands = [\"ls\", \"git*\"]"),
        ProcessCapability::AllowedCommands(vec!["ls".to_string(), "git*".to_string()])
    );
}

// ------------------------------------------------------------ to_capabilities: time, rng

fn time(mode: &str) -> TimeCapability {
    manifest(&format!("[capabilities]\ntime_mode = \"{mode}\"\n"))
        .to_capabilities()
        .unwrap()
        .time
}

fn random(mode: &str) -> RandomCapability {
    manifest(&format!("[capabilities]\nrandom_mode = \"{mode}\"\n"))
        .to_capabilities()
        .unwrap()
        .random
}

#[test]
fn time_modes_and_the_read_only_fallback() {
    assert_eq!(time("readonly"), TimeCapability::ReadOnly);
    assert_eq!(time("full"), TimeCapability::Full);
    assert_eq!(time("anything-else"), TimeCapability::ReadOnly);
    assert_eq!(time(""), TimeCapability::ReadOnly);
}

#[test]
fn random_modes_and_the_pseudo_fallback() {
    assert_eq!(random("none"), RandomCapability::None);
    assert_eq!(random("pseudo"), RandomCapability::PseudoOnly);
    assert_eq!(random("full"), RandomCapability::Full);
    assert_eq!(random("anything-else"), RandomCapability::PseudoOnly);
    assert_eq!(random(""), RandomCapability::PseudoOnly);
}

#[test]
fn default_manifest_capabilities_are_the_locked_down_set() {
    let c = manifest("").to_capabilities().unwrap();
    assert_eq!(c.time, TimeCapability::ReadOnly);
    assert_eq!(c.random, RandomCapability::PseudoOnly);
    assert_eq!(c.process, ProcessCapability::None);
    assert!(c.custom.is_empty());
}

#[test]
fn custom_capabilities_in_the_manifest_are_not_carried_over() {
    let m = manifest("[capabilities.custom]\nfoo = \"bar\"\n");
    assert_eq!(
        m.capabilities.custom.get("foo").map(String::as_str),
        Some("bar")
    );
    assert!(m.to_capabilities().unwrap().custom.is_empty());
}

#[test]
fn a_json_manifest_converts_the_same_way() {
    let m = SandboxManifest::from_str(
        r#"{"name":"j","version":"1","capabilities":{"network":{"mode":"loopback"},"environment":{"mode":"full"},"time_mode":"full","random_mode":"none"}}"#,
    )
    .unwrap();
    let c = m.to_capabilities().unwrap();
    assert_eq!(c.network, NetworkCapability::Loopback);
    assert_eq!(c.environment, EnvironmentCapability::Full);
    assert_eq!(c.time, TimeCapability::Full);
    assert_eq!(c.random, RandomCapability::None);
}
