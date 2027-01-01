//! Pre-flight failures stay machine-readable for commands that already support `--json`.

use serde_json::Value;
use std::process::Command;

#[test]
fn a_manifest_error_is_one_json_document_on_stdout() {
    let output = Command::new(env!("CARGO_BIN_EXE_snek"))
        .args(["explain", "moq_aut", "--json"])
        .current_dir("..")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    let value: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(value["ok"], false);
    assert_eq!(value["command"], "explain");
    let error = value["error"].as_str().unwrap();
    assert!(error.contains("moq_auth"), "{error}");
    assert!(String::from_utf8_lossy(&output.stderr).contains(error));
}

#[test]
fn only_the_selected_commands_json_flag_requests_an_envelope() {
    for args in [
        &["explain", "--", "--json"][..],
        &["pins", "--json"],
        &["explain", "moq_aut"],
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_snek"))
            .args(args)
            .current_dir("..")
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(2), "{args:?}");
        assert!(output.stdout.is_empty(), "{args:?}");
        assert!(!output.stderr.is_empty(), "{args:?}");
    }
}

#[test]
fn a_clap_error_is_one_json_document_on_stdout() {
    let output = Command::new(env!("CARGO_BIN_EXE_snek"))
        .args(["check", "--json", "--only", ""])
        .current_dir("..")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    let value: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(value["ok"], false);
    assert_eq!(value["command"], "check");
    assert!(
        value["error"]
            .as_str()
            .unwrap()
            .contains("value is required")
    );
}
