//! The `Capabilities` presets and the custom-capability map, asserted field by field.
//!
//! Written to kill three mutants that `cargo mutants -f src/security/mod.rs` reported as missed
//! (see docs/MUTATION.md): `development()` replaced by `Default::default()`, `add_custom` replaced
//! by a no-op, and `get_custom` replaced by `None`.

use wasm_sandbox::security::{Capabilities, CustomCapability};
use wasm_sandbox::{
    EnvironmentCapability, NetworkCapability, ProcessCapability, RandomCapability, TimeCapability,
};

#[test]
fn development_is_looser_than_minimal_in_the_documented_ways() {
    let dev = Capabilities::development();
    let min = Capabilities::minimal();

    assert_eq!(dev.network, NetworkCapability::None);
    assert_eq!(dev.process, ProcessCapability::None);
    assert_eq!(dev.time, TimeCapability::ReadOnly);
    assert_eq!(dev.random, RandomCapability::Full);
    assert_eq!(
        dev.environment,
        EnvironmentCapability::Allowlist(vec!["PATH".into(), "TEMP".into(), "TMP".into()])
    );
    assert!(!dev.filesystem.readable_dirs.is_empty());
    assert!(dev.filesystem.writable_dirs.contains(&std::env::temp_dir()));
    assert!(dev.filesystem.allow_create && dev.filesystem.allow_delete);

    // And `minimal()` is the opposite on every one of those points.
    assert_eq!(min.random, RandomCapability::PseudoOnly);
    assert_eq!(min.environment, EnvironmentCapability::None);
    assert!(min.filesystem.readable_dirs.is_empty());
    assert!(min.filesystem.writable_dirs.is_empty());
}

#[test]
fn default_capabilities_are_the_minimal_set() {
    let d = Capabilities::default();
    let m = Capabilities::minimal();
    assert_eq!(d.random, m.random);
    assert_eq!(d.environment, m.environment);
    assert_eq!(d.network, m.network);
}

#[test]
fn custom_capabilities_round_trip() {
    let mut caps = Capabilities::minimal();
    assert!(caps.get_custom("feature").is_none());

    caps.add_custom("feature", CustomCapability::Boolean(true));
    caps.add_custom("other", CustomCapability::Boolean(false));
    assert_eq!(
        caps.get_custom("feature"),
        Some(&CustomCapability::Boolean(true))
    );
    assert_eq!(
        caps.get_custom("other"),
        Some(&CustomCapability::Boolean(false))
    );
    assert!(caps.get_custom("absent").is_none());

    // Adding under an existing name replaces the value.
    caps.add_custom("feature", CustomCapability::Boolean(false));
    assert_eq!(
        caps.get_custom("feature"),
        Some(&CustomCapability::Boolean(false))
    );
}
