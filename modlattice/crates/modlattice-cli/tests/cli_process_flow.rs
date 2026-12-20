//! B01：真实 CLI 进程不能以退出码 0 表示未执行的业务。
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::process::Command;

#[test]
fn version_is_a_real_success() {
    let result = Command::new(env!("CARGO_BIN_EXE_modlattice"))
        .args(["version"])
        .output()
        .unwrap();
    assert!(result.status.success());
    assert!(
        String::from_utf8(result.stdout)
            .unwrap()
            .contains(env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn unwired_commands_return_resource_unavailable_without_success_output() {
    let commands: &[&[&str]] = &[
        &["doctor"],
        &["init"],
        &["config", "show"],
        &["model", "inspect", "m"],
        &["model", "validate", "m"],
        &["model", "baseline", "m"],
        &["schema", "list"],
        &["prototype", "list"],
        &["generate", "plan", "--project-id", "p"],
        &["generate", "run", "--project-id", "p"],
        &["project", "sync", "p"],
        &["execution", "list"],
        &["execution", "cancel", "e"],
        &["verify", "run", "--project-id", "p"],
    ];
    for args in commands {
        let result = Command::new(env!("CARGO_BIN_EXE_modlattice"))
            .args(["--output", "json"])
            .args(*args)
            .output()
            .unwrap();
        assert_eq!(result.status.code(), Some(10), "{args:?}");
        assert!(result.stdout.is_empty(), "{args:?}");
        let error: serde_json::Value = serde_json::from_slice(&result.stderr).unwrap();
        assert_eq!(error["error_code"], "RESOURCE_UNAVAILABLE", "{args:?}");
        assert!(error["execution_id"].is_null());
    }
}

#[test]
fn unknown_command_is_not_success() {
    let result = Command::new(env!("CARGO_BIN_EXE_modlattice"))
        .arg("unknown-command")
        .output()
        .unwrap();
    assert!(!result.status.success());
}
