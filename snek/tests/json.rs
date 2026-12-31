//! Machine-readable results and pre-flight failures for commands with `--json`.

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

#[test]
fn lookup_refuses_ambiguous_stdin_before_opening_the_toolchain() {
    use std::io::Write;
    use std::process::Stdio;
    let mut child = Command::new(env!("CARGO_BIN_EXE_snek"))
        .args(["lookup", "--goal", "-", "--json"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all("⊢ A\ngoal other, line 3 : B".as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert_eq!(output.status.code(), Some(2));
    let value: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(value["command"], "lookup");
    assert!(
        value["error"]
            .as_str()
            .unwrap()
            .contains("one goal at a time")
    );
}

#[test]
fn lookup_stdin_and_patterns_use_the_same_versioned_results() {
    use std::{fs, io::Write, path::PathBuf, process::Stdio};
    let cache = tempfile::tempdir().unwrap();
    let command = || {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_snek"));
        cmd.current_dir("..")
            .env("XDG_CACHE_HOME", cache.path())
            .env_remove("SNEK_SEED_CACHE");
        cmd
    };
    let pins = command().arg("pins").output().unwrap();
    assert!(pins.status.success(), "{pins:?}");
    let pins = String::from_utf8(pins.stdout).unwrap();
    let path = |prefix| {
        PathBuf::from(
            pins.lines()
                .find_map(|line| line.strip_prefix(prefix))
                .unwrap()
                .trim_matches('\''),
        )
    };
    let library = path("RATTLE_CACHE=").join("src/rattle/library/core");
    let stdlib = path("STDLIB=");
    fs::create_dir_all(library).unwrap();
    fs::create_dir_all(stdlib.join("crates")).unwrap();
    fs::create_dir_all(stdlib.join("logic/test/src")).unwrap();
    fs::write(stdlib.join("crates/core.rti"), "").unwrap();
    fs::write(stdlib.join("logic.hashes"), "test\n").unwrap();
    fs::write(stdlib.join("linux_logic.hashes"), "").unwrap();
    fs::write(
        stdlib.join("logic/test/src/Lib.antt"),
        "pub lemma : (n : ℕ) → P n",
    )
    .unwrap();

    let lookup = |args: [&str; 2], input: &str, status| {
        let mut child = command()
            .args(["lookup", "--json"])
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(input.as_bytes())
            .unwrap();
        let output = child.wait_with_output().unwrap();
        assert_eq!(output.status.code(), Some(status), "{output:?}");
        serde_json::from_slice::<Value>(&output.stdout).unwrap()
    };
    let found = lookup(["--goal", "-"], "goal ok, line 1 : P known.args.x", 0);
    assert_eq!(found["schema_version"], 1);
    assert_eq!(found["advisory"], true);
    assert_eq!(found["lemmas"][0]["import"], "from test use lemma");
    assert_eq!(found, lookup(["--conclusion", "(a : ℕ) -> P a"], "", 0));
    assert_eq!(
        lookup(["--goal", "⊢ Q"], "", 1)["total"],
        serde_json::json!([0, 0])
    );
}
