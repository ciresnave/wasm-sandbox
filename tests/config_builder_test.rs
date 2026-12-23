//! `InstanceConfigBuilder`, `SandboxConfigBuilder` and the unit helpers in `config`.

use std::time::Duration;
use wasm_sandbox::security::{EnvironmentCapability, NetworkCapability, ProcessCapability};
use wasm_sandbox::{
    Error, InstanceConfig, InstanceConfigBuilder, MemoryUnit, SandboxConfig, SandboxConfigBuilder,
    SandboxConfigExt, TimeUnit,
};

#[test]
fn memory_units_multiply_by_1024() {
    assert_eq!(7u64.bytes(), 7);
    assert_eq!(3u64.kb(), 3 * 1024);
    assert_eq!(3u64.mb(), 3 * 1024 * 1024);
    assert_eq!(3u64.gb(), 3 * 1024 * 1024 * 1024);
}

#[test]
fn time_units_convert_to_durations() {
    assert_eq!(1500u64.millis(), Duration::from_millis(1500));
    assert_eq!(90u64.seconds(), Duration::from_secs(90));
    assert_eq!(5u64.minutes(), Duration::from_secs(300));
}

#[test]
fn the_builder_applies_limits_and_flags() {
    let cfg = InstanceConfig::builder()
        .memory_limit(8u64.mb())
        .timeout(2500u64)
        .cpu_time_limit(3000u64)
        .io_ops_limit(4096)
        .enable_debug()
        .build()
        .unwrap();
    assert_eq!(cfg.resource_limits.memory.max_memory_pages, 128); // 8 MiB / 64 KiB
    assert_eq!(cfg.startup_timeout_ms, 2500);
    assert_eq!(cfg.resource_limits.cpu.max_execution_time_ms, 3000);
    assert_eq!(cfg.resource_limits.io.max_read_bytes_per_second, Some(4096));
    assert!(cfg.enable_debug);
}

#[test]
fn zero_limits_are_rejected() {
    // 1 KiB is less than one 64 KiB page, so it rounds down to zero pages.
    match InstanceConfigBuilder::new().memory_limit(1u64.kb()).build() {
        Err(Error::Configuration { message, .. }) => {
            assert!(message.contains("Memory limit"), "{message}")
        }
        other => panic!("expected a memory error, got {other:?}"),
    }
    match InstanceConfigBuilder::new().timeout(0u64).build() {
        Err(Error::Configuration { message, .. }) => {
            assert!(message.contains("Timeout"), "{message}")
        }
        other => panic!("expected a timeout error, got {other:?}"),
    }
}

#[test]
fn a_missing_read_path_is_rejected_and_an_existing_one_is_granted() {
    let missing = std::env::temp_dir().join("wasm-sandbox-config-test-missing-dir-xyz");
    match InstanceConfigBuilder::new()
        .filesystem_read(&[missing])
        .build()
    {
        Err(Error::Configuration { message, .. }) => {
            assert!(message.contains("Read path does not exist"), "{message}")
        }
        other => panic!("expected a path error, got {other:?}"),
    }
    let here = std::env::current_dir().unwrap();
    let cfg = InstanceConfigBuilder::new()
        .filesystem_read(std::slice::from_ref(&here))
        .build()
        .unwrap();
    assert_eq!(cfg.capabilities.filesystem.readable_dirs, vec![here]);
    assert!(cfg.capabilities.filesystem.writable_dirs.is_empty());
    assert!(!cfg.capabilities.filesystem.allow_create);
    assert!(!cfg.capabilities.filesystem.allow_delete);
}

#[test]
fn a_write_path_needs_an_existing_parent_and_allows_create_and_delete() {
    let orphan = std::env::temp_dir()
        .join("wasm-sandbox-config-test-no-such-parent")
        .join("out");
    match InstanceConfigBuilder::new()
        .filesystem_write(&[orphan])
        .build()
    {
        Err(Error::Configuration { message, .. }) => {
            assert!(
                message.contains("parent directory does not exist"),
                "{message}"
            )
        }
        other => panic!("expected a parent error, got {other:?}"),
    }
    let target = std::env::temp_dir().join("wasm-sandbox-config-test-out");
    let cfg = InstanceConfigBuilder::new()
        .filesystem_write(std::slice::from_ref(&target))
        .build()
        .unwrap();
    assert_eq!(cfg.capabilities.filesystem.writable_dirs, vec![target]);
    assert!(cfg.capabilities.filesystem.allow_create);
    assert!(cfg.capabilities.filesystem.allow_delete);
}

#[test]
fn network_policies_map_to_network_capabilities() {
    let deny = InstanceConfigBuilder::new()
        .network_deny_all()
        .build()
        .unwrap();
    assert!(matches!(deny.capabilities.network, NetworkCapability::None));

    let lo = InstanceConfigBuilder::new()
        .network_loopback_only()
        .build()
        .unwrap();
    assert!(matches!(
        lo.capabilities.network,
        NetworkCapability::Loopback
    ));

    let hosts = InstanceConfigBuilder::new()
        .network_allow_domains(&["example.com", "api.test"])
        .build()
        .unwrap();
    match hosts.capabilities.network {
        NetworkCapability::AllowedHosts(h) => {
            let names: Vec<_> = h.iter().map(|s| s.host.as_str()).collect();
            assert_eq!(names, ["example.com", "api.test"]);
            assert!(h.iter().all(|s| s.ports.is_none() && !s.secure));
        }
        other => panic!("expected AllowedHosts, got {other:?}"),
    }

    let ports = InstanceConfigBuilder::new()
        .network_allow_ports(&[80, 8080])
        .build()
        .unwrap();
    match ports.capabilities.network {
        NetworkCapability::AllowedPorts(p) => {
            let starts: Vec<_> = p.iter().map(|r| (r.start, r.end)).collect();
            assert_eq!(starts, [(80, 80), (8080, 8080)]);
        }
        other => panic!("expected AllowedPorts, got {other:?}"),
    }

    // Allowing a connection cap alone leaves the default (deny all); lifting deny_all with an empty list is full access.
    let capped = InstanceConfigBuilder::new()
        .network_max_connections(3)
        .build()
        .unwrap();
    assert!(matches!(
        capped.capabilities.network,
        NetworkCapability::None
    ));
    let full = InstanceConfigBuilder::new()
        .network_allow_domains(&[] as &[&str])
        .build()
        .unwrap();
    assert!(matches!(full.capabilities.network, NetworkCapability::Full));
}

#[test]
fn loopback_wins_over_domains_and_deny_wins_over_loopback() {
    let both = InstanceConfigBuilder::new()
        .network_allow_domains(&["example.com"])
        .network_loopback_only()
        .build()
        .unwrap();
    assert!(matches!(
        both.capabilities.network,
        NetworkCapability::Loopback
    ));
    let denied = InstanceConfigBuilder::new()
        .network_loopback_only()
        .network_deny_all()
        .build()
        .unwrap();
    assert!(matches!(
        denied.capabilities.network,
        NetworkCapability::None
    ));
}

#[test]
fn environment_and_process_settings_map_to_capabilities() {
    let base = InstanceConfigBuilder::new().build().unwrap();
    assert!(matches!(
        base.capabilities.environment,
        EnvironmentCapability::None
    ));
    assert!(matches!(base.capabilities.process, ProcessCapability::None));

    let cfg = InstanceConfigBuilder::new()
        .env_vars(&["HOME", "PATH"])
        .allow_process_spawn()
        .max_threads(4)
        .build()
        .unwrap();
    match cfg.capabilities.environment {
        EnvironmentCapability::Allowlist(v) => assert_eq!(v, ["HOME", "PATH"]),
        other => panic!("expected Allowlist, got {other:?}"),
    }
    assert!(matches!(cfg.capabilities.process, ProcessCapability::Full));
}

#[test]
fn sandbox_config_builder_keeps_the_instance_config_it_is_given() {
    let instance = InstanceConfig::builder().timeout(777u64).build().unwrap();
    let cfg = SandboxConfig::builder()
        .default_instance_config(instance)
        .use_wasmtime()
        .use_wasmer()
        .build()
        .unwrap();
    assert_eq!(cfg.default_instance_config.startup_timeout_ms, 777);
    let plain = SandboxConfigBuilder::new().build().unwrap();
    assert_ne!(plain.default_instance_config.startup_timeout_ms, 777);
}

#[test]
fn chained_setters_keep_what_earlier_calls_set() {
    // A setter that returned a fresh builder would drop the timeout set before it.
    let after_deny = InstanceConfigBuilder::new()
        .timeout(777u64)
        .network_deny_all()
        .build()
        .unwrap();
    assert_eq!(after_deny.startup_timeout_ms, 777);

    let after_cap = InstanceConfigBuilder::new()
        .timeout(888u64)
        .network_max_connections(3)
        .build()
        .unwrap();
    assert_eq!(after_cap.startup_timeout_ms, 888);
}

#[test]
fn lifting_filesystem_deny_with_no_paths_grants_nothing() {
    // `filesystem_read(&[])` lifts the default deny without naming a path: the capability stays empty.
    let cfg = InstanceConfigBuilder::new()
        .filesystem_read(&[] as &[&str])
        .build()
        .unwrap();
    assert!(cfg.capabilities.filesystem.readable_dirs.is_empty());
    assert!(cfg.capabilities.filesystem.writable_dirs.is_empty());
    assert!(!cfg.capabilities.filesystem.allow_create);
    assert!(!cfg.capabilities.filesystem.allow_delete);
    assert_eq!(cfg.capabilities.filesystem.max_file_size, None);
}
