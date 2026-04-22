//! Smoke tests that prove `agentkit_core::Error` is usable as a public error type.

use agentkit_core::Error;

#[test]
fn display_is_stable_for_config_not_found() {
    let err = Error::ConfigNotFound {
        path: "/tmp/missing.toml".into(),
    };
    assert_eq!(err.to_string(), "config file not found: /tmp/missing.toml");
}

#[test]
fn error_is_send_sync_and_static() {
    fn assert_send_sync_static<T: Send + Sync + 'static>() {}
    assert_send_sync_static::<Error>();
}
