//! Tests for the capability verifiers in `security::capabilities`.
//!
//! One group per public item. Each documented allow and each error path has a named test, so a
//! mutation that flips a decision fails by name (see docs/MUTATION.md for the counts).

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::path::Path;

use tempfile::TempDir;
use wasm_sandbox::Error;
use wasm_sandbox::security::capabilities::{
    CapabilityManager, CapabilityVerifier, EnvironmentVerifier, FilesystemVerifier,
    NetworkVerifier, ProcessVerifier, RandomVerifier, TimeVerifier,
};
use wasm_sandbox::security::{
    EnvironmentCapability, FilesystemCapability, HostSpec, NetworkCapability, PortRange,
    ProcessCapability, RandomCapability, TimeCapability,
};

fn is_capability_err<T: std::fmt::Debug>(r: wasm_sandbox::Result<T>, needle: &str) -> bool {
    matches!(r, Err(Error::Capability { ref message }) if message.contains(needle))
}

fn is_violation<T: std::fmt::Debug>(r: wasm_sandbox::Result<T>, needle: &str) -> bool {
    matches!(r, Err(Error::SecurityViolation { ref violation, .. }) if violation.contains(needle))
}

// ---------------------------------------------------------------- NetworkVerifier

fn host(h: &str, ports: Option<PortRange>, secure: bool) -> HostSpec {
    HostSpec {
        host: h.to_string(),
        ports,
        secure,
    }
}

#[test]
fn network_none_denies_every_host_and_ip() {
    let v = NetworkVerifier::new(NetworkCapability::None);
    assert!(!v.is_host_allowed("localhost", 80, false));
    assert!(!v.is_ip_allowed(IpAddr::V4(Ipv4Addr::LOCALHOST), 80));
}

#[test]
fn network_full_allows_every_host_and_ip() {
    let v = NetworkVerifier::new(NetworkCapability::Full);
    assert!(v.is_host_allowed("example.com", 443, true));
    assert!(v.is_ip_allowed(IpAddr::V4(Ipv4Addr::new(8, 8, 8, 8)), 53));
}

#[test]
fn network_loopback_allows_only_the_three_loopback_names() {
    let v = NetworkVerifier::new(NetworkCapability::Loopback);
    assert!(v.is_host_allowed("localhost", 1, false));
    assert!(v.is_host_allowed("127.0.0.1", 1, false));
    assert!(v.is_host_allowed("::1", 1, false));
    assert!(!v.is_host_allowed("example.com", 1, false));
    assert!(!v.is_host_allowed("127.0.0.2", 1, false));
}

#[test]
fn network_loopback_ip_accepts_v4_and_v6_loopback_only() {
    let v = NetworkVerifier::new(NetworkCapability::Loopback);
    assert!(v.is_ip_allowed(IpAddr::V4(Ipv4Addr::LOCALHOST), 80));
    assert!(v.is_ip_allowed(IpAddr::V6(Ipv6Addr::LOCALHOST), 80));
    assert!(!v.is_ip_allowed(IpAddr::V4(Ipv4Addr::new(10, 0, 0, 1)), 80));
    assert!(!v.is_ip_allowed(
        IpAddr::V6(Ipv6Addr::new(0x2001, 0xdb8, 0, 0, 0, 0, 0, 1)),
        80
    ));
}

#[test]
fn network_allowed_hosts_requires_exact_host_match() {
    let v = NetworkVerifier::new(NetworkCapability::AllowedHosts(vec![host(
        "api.example.com",
        None,
        true,
    )]));
    assert!(v.is_host_allowed("api.example.com", 443, true));
    assert!(!v.is_host_allowed("example.com", 443, true));
    assert!(!v.is_host_allowed("evil.api.example.com", 443, true));
}

#[test]
fn network_allowed_hosts_enforces_port_range_inclusively() {
    let v = NetworkVerifier::new(NetworkCapability::AllowedHosts(vec![host(
        "h",
        Some(PortRange::new(8000, 8010)),
        true,
    )]));
    assert!(v.is_host_allowed("h", 8000, false));
    assert!(v.is_host_allowed("h", 8010, false));
    assert!(!v.is_host_allowed("h", 7999, false));
    assert!(!v.is_host_allowed("h", 8011, false));
}

#[test]
fn network_allowed_hosts_secure_flag_blocks_only_secure_requests_on_insecure_entries() {
    let insecure_only = NetworkVerifier::new(NetworkCapability::AllowedHosts(vec![host(
        "h", None, false,
    )]));
    assert!(insecure_only.is_host_allowed("h", 80, false));
    assert!(!insecure_only.is_host_allowed("h", 443, true));

    let secure_ok =
        NetworkVerifier::new(NetworkCapability::AllowedHosts(vec![host("h", None, true)]));
    assert!(secure_ok.is_host_allowed("h", 80, false));
    assert!(secure_ok.is_host_allowed("h", 443, true));
}

#[test]
fn network_allowed_hosts_checks_every_entry() {
    let v = NetworkVerifier::new(NetworkCapability::AllowedHosts(vec![
        host("a", None, true),
        host("b", Some(PortRange::single(9)), true),
    ]));
    assert!(v.is_host_allowed("a", 1, false));
    assert!(v.is_host_allowed("b", 9, false));
    assert!(!v.is_host_allowed("b", 10, false));
}

#[test]
fn network_allowed_hosts_never_allows_an_ip() {
    let v = NetworkVerifier::new(NetworkCapability::AllowedHosts(vec![host(
        "127.0.0.1",
        None,
        true,
    )]));
    assert!(!v.is_ip_allowed(IpAddr::V4(Ipv4Addr::LOCALHOST), 80));
}

#[test]
fn network_allowed_ports_allows_any_host_on_listed_ports() {
    let v = NetworkVerifier::new(NetworkCapability::AllowedPorts(vec![
        PortRange::single(80),
        PortRange::new(8000, 8002),
    ]));
    assert!(v.is_host_allowed("anything", 80, false));
    assert!(v.is_host_allowed("anything", 8002, false));
    assert!(!v.is_host_allowed("anything", 81, false));
    assert!(v.is_ip_allowed(IpAddr::V4(Ipv4Addr::new(1, 2, 3, 4)), 8001));
    assert!(!v.is_ip_allowed(IpAddr::V4(Ipv4Addr::new(1, 2, 3, 4)), 8003));
}

#[test]
fn network_socket_check_uses_the_socket_ip_and_port() {
    let v = NetworkVerifier::new(NetworkCapability::AllowedPorts(vec![PortRange::single(
        443,
    )]));
    let ok = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(9, 9, 9, 9)), 443);
    let bad = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(9, 9, 9, 9)), 444);
    assert!(v.is_socket_allowed(ok));
    assert!(!v.is_socket_allowed(bad));
}

#[test]
fn network_verify_connect_allowed_and_denied() {
    let v = NetworkVerifier::new(NetworkCapability::Loopback);
    assert!(v.verify("connect", &["localhost", "80"]).is_ok());
    assert!(is_violation(
        v.verify("connect", &["example.com", "80"]),
        "Network access denied to example.com:80"
    ));
}

#[test]
fn network_verify_connect_secure_param_is_honoured() {
    let v = NetworkVerifier::new(NetworkCapability::AllowedHosts(vec![host(
        "h", None, false,
    )]));
    assert!(v.verify("connect", &["h", "80"]).is_ok());
    assert!(v.verify("connect", &["h", "443", "secure"]).is_err());
    // Only the exact word "secure" opts in.
    assert!(v.verify("connect", &["h", "443", "plain"]).is_ok());
}

#[test]
fn network_verify_connect_missing_params_and_bad_port() {
    let v = NetworkVerifier::new(NetworkCapability::Full);
    assert!(is_capability_err(
        v.verify("connect", &["h"]),
        "Missing host and port for connect"
    ));
    assert!(is_capability_err(
        v.verify("connect", &["h", "http"]),
        "Invalid port: http"
    ));
    assert!(is_capability_err(
        v.verify("connect", &["h", "70000"]),
        "Invalid port: 70000"
    ));
}

#[test]
fn network_verify_bind_allowed_denied_missing_and_bad_port() {
    let v = NetworkVerifier::new(NetworkCapability::Loopback);
    assert!(v.verify("bind", &["127.0.0.1", "8080"]).is_ok());
    assert!(is_violation(
        v.verify("bind", &["0.0.0.0", "8080"]),
        "Network binding denied to 0.0.0.0:8080"
    ));
    assert!(is_capability_err(
        v.verify("bind", &["127.0.0.1"]),
        "Missing host and port for bind"
    ));
    assert!(is_capability_err(
        v.verify("bind", &["127.0.0.1", "x"]),
        "Invalid port: x"
    ));
}

#[test]
fn network_verify_bind_never_counts_as_secure() {
    // bind passes secure=false, so an insecure-only host entry is bindable.
    let v = NetworkVerifier::new(NetworkCapability::AllowedHosts(vec![host(
        "h", None, false,
    )]));
    assert!(v.verify("bind", &["h", "80"]).is_ok());
}

#[test]
fn network_verify_listen_checks_loopback_on_the_port() {
    let ports = NetworkVerifier::new(NetworkCapability::AllowedPorts(vec![PortRange::single(
        9000,
    )]));
    assert!(ports.verify("listen", &["9000"]).is_ok());
    assert!(is_violation(
        ports.verify("listen", &["9001"]),
        "Network listening denied on port 9001"
    ));
    let none = NetworkVerifier::new(NetworkCapability::None);
    assert!(none.verify("listen", &["9000"]).is_err());
}

#[test]
fn network_verify_listen_missing_and_bad_port() {
    let v = NetworkVerifier::new(NetworkCapability::Full);
    assert!(is_capability_err(
        v.verify("listen", &[]),
        "Missing port for listen"
    ));
    assert!(is_capability_err(
        v.verify("listen", &["-1"]),
        "Invalid port: -1"
    ));
}

#[test]
fn network_verify_unknown_operation() {
    let v = NetworkVerifier::new(NetworkCapability::Full);
    assert!(is_capability_err(
        v.verify("teleport", &[]),
        "Unknown network operation: teleport"
    ));
}

// ------------------------------------------------------------- FilesystemVerifier

struct Fixture {
    _tmp: TempDir,
    read: std::path::PathBuf,
    write: std::path::PathBuf,
    outside: std::path::PathBuf,
}

fn fixture() -> Fixture {
    let tmp = TempDir::new().unwrap();
    let read = tmp.path().join("ro");
    let write = tmp.path().join("rw");
    let outside = tmp.path().join("other");
    for d in [&read, &write, &outside] {
        std::fs::create_dir(d).unwrap();
        std::fs::write(d.join("f.txt"), b"x").unwrap();
    }
    Fixture {
        _tmp: tmp,
        read,
        write,
        outside,
    }
}

fn fs_cap(f: &Fixture, create: bool, delete: bool, max: Option<u64>) -> FilesystemCapability {
    FilesystemCapability {
        readable_dirs: vec![f.read.clone()],
        writable_dirs: vec![f.write.clone()],
        max_file_size: max,
        allow_create: create,
        allow_delete: delete,
    }
}

#[test]
fn fs_readable_inside_readable_dir_only() {
    let f = fixture();
    let v = FilesystemVerifier::new(fs_cap(&f, false, false, None));
    assert!(v.is_readable(&f.read.join("f.txt")));
    assert!(!v.is_readable(&f.outside.join("f.txt")));
}

#[test]
fn fs_writable_implies_readable() {
    let f = fixture();
    let v = FilesystemVerifier::new(fs_cap(&f, false, false, None));
    assert!(v.is_readable(&f.write.join("f.txt")));
}

#[test]
fn fs_readable_dir_is_not_writable() {
    let f = fixture();
    let v = FilesystemVerifier::new(fs_cap(&f, true, true, None));
    assert!(!v.is_writable(&f.read.join("f.txt")));
    assert!(v.is_writable(&f.write.join("f.txt")));
}

#[test]
fn fs_missing_path_is_not_readable() {
    let f = fixture();
    let v = FilesystemVerifier::new(fs_cap(&f, false, false, None));
    assert!(!v.is_readable(&f.read.join("nope.txt")));
}

#[test]
fn fs_new_file_is_writable_when_its_parent_is() {
    let f = fixture();
    let v = FilesystemVerifier::new(fs_cap(&f, true, false, None));
    assert!(v.is_writable(&f.write.join("new.txt")));
    assert!(!v.is_writable(&f.outside.join("new.txt")));
}

#[test]
fn fs_new_file_in_missing_parent_is_not_writable() {
    let f = fixture();
    let v = FilesystemVerifier::new(fs_cap(&f, true, false, None));
    assert!(!v.is_writable(&f.write.join("no_such_dir").join("new.txt")));
}

#[test]
fn fs_root_without_parent_is_not_writable() {
    let f = fixture();
    let v = FilesystemVerifier::new(fs_cap(&f, true, false, None));
    assert!(!v.is_writable(Path::new("")));
}

#[test]
fn fs_sibling_with_shared_name_prefix_is_not_inside() {
    // "rw" is writable; "rw-evil" shares its prefix but is a different directory.
    let f = fixture();
    let evil = f.write.parent().unwrap().join("rw-evil");
    std::fs::create_dir(&evil).unwrap();
    std::fs::write(evil.join("f.txt"), b"x").unwrap();
    let v = FilesystemVerifier::new(fs_cap(&f, true, true, None));
    assert!(!v.is_writable(&evil.join("f.txt")));
    assert!(!v.is_readable(&evil.join("f.txt")));
}

#[test]
fn fs_dotdot_escape_is_resolved_before_checking() {
    let f = fixture();
    let v = FilesystemVerifier::new(fs_cap(&f, true, true, None));
    let escape = f.write.join("..").join("other").join("f.txt");
    assert!(!v.is_writable(&escape));
    assert!(!v.is_readable(&escape));
}

#[test]
fn fs_directory_itself_is_inside_itself() {
    let f = fixture();
    let v = FilesystemVerifier::new(fs_cap(&f, false, false, None));
    assert!(v.is_readable(&f.read));
}

#[test]
fn fs_nonexistent_configured_dir_grants_nothing() {
    let f = fixture();
    let cap = FilesystemCapability {
        readable_dirs: vec![f.read.join("gone")],
        ..FilesystemCapability::default()
    };
    let v = FilesystemVerifier::new(cap);
    assert!(!v.is_readable(&f.read.join("f.txt")));
}

#[test]
fn fs_can_create_and_can_delete_mirror_the_flags() {
    let f = fixture();
    let v = FilesystemVerifier::new(fs_cap(&f, true, false, None));
    assert!(v.can_create());
    assert!(!v.can_delete());
    let v = FilesystemVerifier::new(fs_cap(&f, false, true, None));
    assert!(!v.can_create());
    assert!(v.can_delete());
}

#[test]
fn fs_size_limit_is_inclusive_and_none_is_unlimited() {
    let f = fixture();
    let limited = FilesystemVerifier::new(fs_cap(&f, false, false, Some(100)));
    assert!(limited.is_size_allowed(0));
    assert!(limited.is_size_allowed(100));
    assert!(!limited.is_size_allowed(101));
    let open = FilesystemVerifier::new(fs_cap(&f, false, false, None));
    assert!(open.is_size_allowed(u64::MAX));
}

#[test]
fn fs_verify_read_and_open_allowed_and_denied() {
    let f = fixture();
    let v = FilesystemVerifier::new(fs_cap(&f, false, false, None));
    let ok = f.read.join("f.txt");
    let bad = f.outside.join("f.txt");
    for op in ["read", "open"] {
        assert!(v.verify(op, &[ok.to_str().unwrap()]).is_ok(), "{op}");
        assert!(is_violation(
            v.verify(op, &[bad.to_str().unwrap()]),
            "File read access denied"
        ));
    }
}

#[test]
fn fs_verify_write_and_append_allowed_denied_and_size_checked() {
    let f = fixture();
    let v = FilesystemVerifier::new(fs_cap(&f, false, false, Some(10)));
    let ok = f.write.join("f.txt");
    let ro = f.read.join("f.txt");
    for op in ["write", "append"] {
        assert!(v.verify(op, &[ok.to_str().unwrap()]).is_ok(), "{op}");
        assert!(
            v.verify(op, &[ok.to_str().unwrap(), "10"]).is_ok(),
            "{op} at limit"
        );
        assert!(is_violation(
            v.verify(op, &[ro.to_str().unwrap()]),
            "File write access denied"
        ));
    }
}

#[test]
fn fs_verify_write_over_size_limit_is_resource_limit() {
    let f = fixture();
    let v = FilesystemVerifier::new(fs_cap(&f, false, false, Some(10)));
    let p = f.write.join("f.txt");
    let r = v.verify("write", &[p.to_str().unwrap(), "11"]);
    assert!(matches!(r, Err(Error::ResourceLimit { ref message }) if message.contains("11")));
}

#[test]
fn fs_verify_write_bad_size_is_capability_error() {
    let f = fixture();
    let v = FilesystemVerifier::new(fs_cap(&f, false, false, Some(10)));
    let p = f.write.join("f.txt");
    assert!(is_capability_err(
        v.verify("write", &[p.to_str().unwrap(), "big"]),
        "Invalid size: big"
    ));
}

#[test]
fn fs_verify_create_needs_flag_and_writable_parent() {
    let f = fixture();
    let new = f.write.join("new.txt");
    let allowed = FilesystemVerifier::new(fs_cap(&f, true, false, None));
    assert!(allowed.verify("create", &[new.to_str().unwrap()]).is_ok());
    assert!(is_violation(
        allowed.verify("create", &[f.read.join("new.txt").to_str().unwrap()]),
        "File creation access denied"
    ));
    let denied = FilesystemVerifier::new(fs_cap(&f, false, false, None));
    assert!(is_violation(
        denied.verify("create", &[new.to_str().unwrap()]),
        "File creation is not allowed"
    ));
}

#[test]
fn fs_verify_delete_and_remove_need_flag_and_writable_path() {
    let f = fixture();
    let target = f.write.join("f.txt");
    let allowed = FilesystemVerifier::new(fs_cap(&f, false, true, None));
    for op in ["delete", "remove"] {
        assert!(
            allowed.verify(op, &[target.to_str().unwrap()]).is_ok(),
            "{op}"
        );
        assert!(is_violation(
            allowed.verify(op, &[f.read.join("f.txt").to_str().unwrap()]),
            "File deletion access denied"
        ));
    }
    let denied = FilesystemVerifier::new(fs_cap(&f, false, false, None));
    assert!(is_violation(
        denied.verify("delete", &[target.to_str().unwrap()]),
        "File deletion is not allowed"
    ));
}

#[test]
fn fs_verify_missing_path_for_every_operation_group() {
    let f = fixture();
    let v = FilesystemVerifier::new(fs_cap(&f, true, true, None));
    assert!(is_capability_err(
        v.verify("open", &[]),
        "Missing path for open/read"
    ));
    assert!(is_capability_err(
        v.verify("read", &[]),
        "Missing path for open/read"
    ));
    assert!(is_capability_err(
        v.verify("write", &[]),
        "Missing path for write/append"
    ));
    assert!(is_capability_err(
        v.verify("append", &[]),
        "Missing path for write/append"
    ));
    assert!(is_capability_err(
        v.verify("create", &[]),
        "Missing path for create"
    ));
    assert!(is_capability_err(
        v.verify("delete", &[]),
        "Missing path for delete/remove"
    ));
    assert!(is_capability_err(
        v.verify("remove", &[]),
        "Missing path for delete/remove"
    ));
}

#[test]
fn fs_verify_unknown_operation() {
    let f = fixture();
    let v = FilesystemVerifier::new(fs_cap(&f, true, true, None));
    assert!(is_capability_err(
        v.verify("chmod", &[]),
        "Unknown filesystem operation: chmod"
    ));
}

// ------------------------------------------------------------ EnvironmentVerifier

fn strs(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

#[test]
fn env_none_denies_all_and_full_allows_all() {
    assert!(!EnvironmentVerifier::new(EnvironmentCapability::None).is_var_allowed("PATH"));
    assert!(EnvironmentVerifier::new(EnvironmentCapability::Full).is_var_allowed("PATH"));
}

#[test]
fn env_allowlist_allows_only_listed_names() {
    let v = EnvironmentVerifier::new(EnvironmentCapability::Allowlist(strs(&["HOME"])));
    assert!(v.is_var_allowed("HOME"));
    assert!(!v.is_var_allowed("PATH"));
    assert!(!v.is_var_allowed("HOME2"));
}

#[test]
fn env_denylist_denies_only_listed_names() {
    let v = EnvironmentVerifier::new(EnvironmentCapability::Denylist(strs(&["SECRET"])));
    assert!(!v.is_var_allowed("SECRET"));
    assert!(v.is_var_allowed("PATH"));
}

#[test]
fn env_verify_get_allowed_denied_and_missing() {
    let v = EnvironmentVerifier::new(EnvironmentCapability::Allowlist(strs(&["HOME"])));
    assert!(v.verify("get", &["HOME"]).is_ok());
    assert!(is_violation(
        v.verify("get", &["PATH"]),
        "Environment variable access denied: PATH"
    ));
    assert!(is_capability_err(
        v.verify("get", &[]),
        "Missing variable name"
    ));
}

#[test]
fn env_verify_set_requires_full_even_for_an_allowed_name() {
    let allow = EnvironmentVerifier::new(EnvironmentCapability::Allowlist(strs(&["HOME"])));
    assert!(is_violation(
        allow.verify("set", &["HOME"]),
        "Setting environment variables is not allowed: HOME"
    ));
    let deny = EnvironmentVerifier::new(EnvironmentCapability::Denylist(strs(&["X"])));
    assert!(deny.verify("set", &["Y"]).is_err());
    let full = EnvironmentVerifier::new(EnvironmentCapability::Full);
    assert!(full.verify("set", &["Y"]).is_ok());
}

#[test]
fn env_verify_set_checks_name_before_mode() {
    // A denied name reports the access error, not the "setting" error.
    let v = EnvironmentVerifier::new(EnvironmentCapability::Allowlist(strs(&["HOME"])));
    assert!(is_violation(
        v.verify("set", &["PATH"]),
        "access denied: PATH"
    ));
}

#[test]
fn env_verify_unknown_operation() {
    let v = EnvironmentVerifier::new(EnvironmentCapability::Full);
    assert!(is_capability_err(
        v.verify("list", &[]),
        "Unknown environment operation: list"
    ));
}

// --------------------------------------------------------------- ProcessVerifier

#[test]
fn process_none_denies_and_full_allows() {
    assert!(!ProcessVerifier::new(ProcessCapability::None).is_command_allowed("ls"));
    assert!(ProcessVerifier::new(ProcessCapability::Full).is_command_allowed("ls"));
}

#[test]
fn process_allowed_commands_exact_match() {
    let v = ProcessVerifier::new(ProcessCapability::AllowedCommands(strs(&["ls"])));
    assert!(v.is_command_allowed("ls"));
    assert!(!v.is_command_allowed("lsof"));
    assert!(!v.is_command_allowed("l"));
}

#[test]
fn process_allowed_commands_trailing_star_is_a_prefix_match() {
    let v = ProcessVerifier::new(ProcessCapability::AllowedCommands(strs(&["git*"])));
    assert!(v.is_command_allowed("git"));
    assert!(v.is_command_allowed("git-lfs"));
    assert!(!v.is_command_allowed("gi"));
    assert!(!v.is_command_allowed("xgit"));
}

#[test]
fn process_star_only_in_the_middle_is_not_a_wildcard() {
    let v = ProcessVerifier::new(ProcessCapability::AllowedCommands(strs(&["a*b"])));
    assert!(!v.is_command_allowed("axb"));
    assert!(v.is_command_allowed("a*b"));
}

#[test]
fn process_verify_exec_and_spawn_allowed_denied_and_missing() {
    let v = ProcessVerifier::new(ProcessCapability::AllowedCommands(strs(&["ls"])));
    for op in ["exec", "spawn"] {
        assert!(v.verify(op, &["ls"]).is_ok(), "{op}");
        assert!(is_violation(
            v.verify(op, &["rm"]),
            "Process execution denied: rm"
        ));
        assert!(is_capability_err(v.verify(op, &[]), "Missing command"));
    }
}

#[test]
fn process_verify_unknown_operation() {
    let v = ProcessVerifier::new(ProcessCapability::Full);
    assert!(is_capability_err(
        v.verify("kill", &["1"]),
        "Unknown process operation: kill"
    ));
}

// ------------------------------------------------------------------- TimeVerifier

#[test]
fn time_can_set_only_when_full() {
    assert!(TimeVerifier::new(TimeCapability::Full).can_set_time());
    assert!(!TimeVerifier::new(TimeCapability::ReadOnly).can_set_time());
}

#[test]
fn time_verify_get_always_allowed() {
    assert!(
        TimeVerifier::new(TimeCapability::ReadOnly)
            .verify("get", &[])
            .is_ok()
    );
    assert!(
        TimeVerifier::new(TimeCapability::Full)
            .verify("get", &[])
            .is_ok()
    );
}

#[test]
fn time_verify_set_allowed_only_with_full() {
    assert!(
        TimeVerifier::new(TimeCapability::Full)
            .verify("set", &[])
            .is_ok()
    );
    assert!(is_violation(
        TimeVerifier::new(TimeCapability::ReadOnly).verify("set", &[]),
        "Setting time is not allowed"
    ));
}

#[test]
fn time_verify_unknown_operation() {
    assert!(is_capability_err(
        TimeVerifier::new(TimeCapability::Full).verify("warp", &[]),
        "Unknown time operation: warp"
    ));
}

// ----------------------------------------------------------------- RandomVerifier

#[test]
fn random_secure_only_with_full() {
    assert!(RandomVerifier::new(RandomCapability::Full).can_secure_random());
    assert!(!RandomVerifier::new(RandomCapability::PseudoOnly).can_secure_random());
    assert!(!RandomVerifier::new(RandomCapability::None).can_secure_random());
}

#[test]
fn random_pseudo_unless_none() {
    assert!(RandomVerifier::new(RandomCapability::Full).can_pseudo_random());
    assert!(RandomVerifier::new(RandomCapability::PseudoOnly).can_pseudo_random());
    assert!(!RandomVerifier::new(RandomCapability::None).can_pseudo_random());
}

#[test]
fn random_verify_pseudo() {
    assert!(
        RandomVerifier::new(RandomCapability::PseudoOnly)
            .verify("pseudo", &[])
            .is_ok()
    );
    assert!(is_violation(
        RandomVerifier::new(RandomCapability::None).verify("pseudo", &[]),
        "Pseudo-random generation is not allowed"
    ));
}

#[test]
fn random_verify_secure() {
    assert!(
        RandomVerifier::new(RandomCapability::Full)
            .verify("secure", &[])
            .is_ok()
    );
    assert!(is_violation(
        RandomVerifier::new(RandomCapability::PseudoOnly).verify("secure", &[]),
        "Secure random generation is not allowed"
    ));
}

#[test]
fn random_verify_unknown_operation() {
    assert!(is_capability_err(
        RandomVerifier::new(RandomCapability::Full).verify("dice", &[]),
        "Unknown random operation: dice"
    ));
}

// ------------------------------------------------------------- CapabilityManager

fn manager() -> CapabilityManager {
    CapabilityManager::new(
        NetworkCapability::Loopback,
        FilesystemCapability::default(),
        EnvironmentCapability::Full,
        ProcessCapability::None,
        TimeCapability::ReadOnly,
        RandomCapability::PseudoOnly,
    )
}

#[test]
fn manager_routes_each_domain_and_its_alias_to_the_right_verifier() {
    let m = manager();
    // network: loopback connect allowed
    assert!(m.verify("network", "connect", &["localhost", "1"]).is_ok());
    // env / environment: Full allows set
    assert!(m.verify("env", "set", &["A"]).is_ok());
    assert!(m.verify("environment", "set", &["A"]).is_ok());
    // process / proc: None denies exec
    assert!(is_violation(
        m.verify("process", "exec", &["ls"]),
        "Process execution denied"
    ));
    assert!(is_violation(
        m.verify("proc", "exec", &["ls"]),
        "Process execution denied"
    ));
    // time: read-only
    assert!(m.verify("time", "get", &[]).is_ok());
    assert!(m.verify("time", "set", &[]).is_err());
    // random / rand: pseudo only
    assert!(m.verify("random", "pseudo", &[]).is_ok());
    assert!(m.verify("rand", "pseudo", &[]).is_ok());
    assert!(m.verify("rand", "secure", &[]).is_err());
}

#[test]
fn manager_filesystem_and_fs_are_the_same_domain() {
    let m = manager();
    // Default filesystem capability grants nothing: an unknown-operation error proves the
    // filesystem verifier was reached under both names.
    assert!(is_capability_err(
        m.verify("filesystem", "chmod", &[]),
        "Unknown filesystem operation"
    ));
    assert!(is_capability_err(
        m.verify("fs", "chmod", &[]),
        "Unknown filesystem operation"
    ));
}

#[test]
fn manager_unknown_domain_is_a_capability_error() {
    assert!(is_capability_err(
        manager().verify("gpu", "use", &[]),
        "Unknown capability domain: gpu"
    ));
}

#[test]
fn manager_exposes_verifiers_as_public_fields() {
    let m = manager();
    assert!(m.network.is_host_allowed("localhost", 1, false));
    assert!(m.environment.is_var_allowed("X"));
    assert!(!m.process.is_command_allowed("ls"));
    assert!(!m.time.can_set_time());
    assert!(m.random.can_pseudo_random());
    assert!(!m.filesystem.can_create());
}
