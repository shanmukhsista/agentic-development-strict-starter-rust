//! Snapshot test locking in the shape of `agentkit --help`.

// Reason: integration-test plumbing uses expect() on process IO for clear failure messages;
// workspace-level clippy denies expect_used but tests should read naturally.
#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::process::Command;

#[test]
fn help_is_stable() {
    let bin = env!("CARGO_BIN_EXE_agentkit");
    let output = Command::new(bin)
        .arg("--help")
        .output()
        .expect("spawn agentkit --help in test");
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout)
        .expect("agentkit --help produced UTF-8 stdout");
    insta::assert_snapshot!("help_is_stable", stdout);
}
