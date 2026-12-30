//! Run the optional command as a downstream repository would.
#![cfg(feature = "tv")]

use std::fs;
use std::path::Path;
use std::process::Command;

fn tv() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_snek"));
    command.env_remove("CARGO_MANIFEST_DIR").arg("tv");
    command
}

#[test]
fn rejects_unknown_or_unsupported_targets_and_invalid_limits() {
    for (flag, value) in [
        ("--target", "x86_64-linux"),
        ("--target", "linux-x64,mac-arm64"),
        ("--timeout", "0"),
        ("--timeout", "4294968"),
    ] {
        let output = tv().args([flag, value]).output().unwrap();
        assert_eq!(output.status.code(), Some(2));
        let why = String::from_utf8_lossy(&output.stderr);
        assert!(why.contains(value.rsplit(',').next().unwrap()), "{why}");
    }
}

#[test]
fn requires_solvers_even_for_trivial_goals() {
    let bin = tempfile::tempdir().unwrap();
    let output = tv().arg("spike").env("PATH", bin.path()).output().unwrap();
    assert!(!output.status.success());
    let why = String::from_utf8_lossy(&output.stderr);
    for word in ["z3", "Bitwuzla", "PATH", "nix develop .#tv"] {
        assert!(why.contains(word), "{why}");
    }
}

// Use spike's real package and committed hashes. Only the repository layout
// and Rust package name change. No compiler or network access is required.
fn checkout() -> tempfile::TempDir {
    let root = tempfile::tempdir().unwrap();
    fs::write(
        root.path().join("snek.toml"),
        "repository = \"a/b\"\ncrates-dir = \"cores\"\n",
    )
    .unwrap();
    let folder = root.path().join("cores/codecs/spike");
    fs::create_dir_all(folder.join("mir")).unwrap();
    let source = Path::new("../rattle/spike");
    let config = fs::read_to_string(source.join("snek.toml")).unwrap();
    fs::write(
        folder.join("snek.toml"),
        config + "\npackage = \"example\"\n",
    )
    .unwrap();
    for file in fs::read_dir(source.join("mir")).unwrap() {
        let file = file.unwrap();
        fs::copy(file.path(), folder.join("mir").join(file.file_name())).unwrap();
    }
    root
}

#[test]
fn validates_proven_packages_by_name_from_a_nested_directory() {
    let root = checkout();
    let output = tv()
        .current_dir(root.path().join("cores"))
        .args([
            "example",
            "--target",
            "linux-arm64,linux-x64",
            "--target",
            "wasm32",
            "--timeout",
            "5",
            "--report",
            "report.tsv",
            "--dump-smt",
            "goals",
        ])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let text = String::from_utf8(output.stdout).unwrap();
    let report = fs::read_to_string(root.path().join("cores/report.tsv")).unwrap();
    for target in ["linux-x64", "linux-arm64", "wasm32"] {
        assert!(
            text.contains(&format!("cores/codecs/spike for {target}:")),
            "{text}"
        );
        assert!(
            report.lines().any(|it| it
                .starts_with(&format!("validated\tcores/codecs/spike\t{target}\t"))
                && it.contains("spike::sum_of")),
            "{report}"
        );
    }
    assert!(text.contains("0 refused, 0 timeout, 0 failed"), "{text}");
    assert!(text.contains("for the solvers"), "{text}");
    assert!(root.path().join("cores/goals").is_dir());

    fs::write(
        root.path().join("cores/codecs/spike/mir/cases.txt"),
        "damaged",
    )
    .unwrap();
    let bad = tv().current_dir(root.path()).output().unwrap();
    assert!(!bad.status.success());
    assert!(String::from_utf8_lossy(&bad.stderr).contains("cases.txt"));
}

#[test]
fn checks_the_selected_targets_exact_list() {
    let root = checkout();
    let path = root.path().join("coverage.toml");
    fs::write(
        &path,
        "[\"cores/codecs/spike\".wasm32]\nrefused = [\"spike::sum_of\"]\n",
    )
    .unwrap();
    let run = |args: &[&str]| {
        tv().current_dir(root.path())
            .args(["--coverage", "coverage.toml"])
            .args(args)
            .output()
            .unwrap()
    };
    assert!(run(&["spike", "--target", "linux-x64"]).status.success());
    let stale = run(&[]);
    assert_eq!(stale.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&stale.stdout).contains("no longer Refused"));

    fs::write(
        &path,
        "[\"cores/codecs/spike\"]\ntimeout = [\"spike::sum_of\"]\n",
    )
    .unwrap();
    let invalid = run(&[]);
    assert!(!invalid.status.success());
    assert!(String::from_utf8_lossy(&invalid.stderr).contains("timeout"));
}
