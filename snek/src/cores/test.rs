use super::*;
use std::fs;
use std::io::Read;
use std::process::Stdio;

/// Stands in for the interpreter, and fails if more than `limit` of it run at once.
const INTERPRET: &str = r#"#!/usr/bin/env bash
set -euo pipefail
cd ..
for ((it = 0; it < $(cat limit); it++)); do
    if mkdir "core.$it" 2>/dev/null; then
        # Long enough for the others to come.
        sleep 0.01
        rmdir "core.$it"
        [ "$2" != p::fails ] || exit 1
        cat
        exit
    fi
done
echo "too many at once" >&2
exit 1
"#;

/// Runs two functions at once with this many cores, one of which is this one. Says how each ended.
fn interpret(count: usize, function: &str, cases: &str) -> [(bool, String); 2] {
    let folder = tempfile::tempdir().unwrap();
    fs::write(folder.path().join("limit"), count.to_string()).unwrap();
    let cores = Cores::new(count).unwrap();
    // A test that runs a file that it wrote fails if another one forks in between.
    let script = include_str!("../../../rattle/interpret.sh")
        .replace("cd /proofs\n", "")
        .replace("./interpret ", "bash ./interpret.sh ");
    let runs = ["p::f", function].map(|function| {
        let own = tempfile::tempdir_in(folder.path()).unwrap().keep();
        fs::write(own.join("interpret.sh"), INTERPRET).unwrap();
        fs::write(own.join("cases"), cases).unwrap();
        let mut command = cores.lend("bash").unwrap();
        command
            .args(["-c", &script, "interpret.sh", "slice", function, "cases"])
            .current_dir(&own)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        command.spawn().unwrap()
    });
    let ended = runs.map(|it| {
        let done = it.wait_with_output().unwrap();
        let said = String::from_utf8([done.stdout, done.stderr].concat()).unwrap();
        (done.status.success(), said)
    });
    // All of them came back. The last byte is ours, so this never waits.
    let mut file = cores.pipe;
    file.write_all(b"!").unwrap();
    let mut left = vec![0; count + 2];
    let size = file.read(&mut left).unwrap();
    assert_eq!(left[..size], [&vec![b'.'; count][..], b"!"].concat());
    ended
}

#[test]
fn all_functions_share_the_cores() {
    let cases: String = (0..64).map(|it| format!("{it:02x}\n")).collect();
    for count in [1, 3] {
        for (is_whole, said) in interpret(count, "p::g", &cases) {
            assert!(is_whole, "{said}");
            assert!(said == cases, "{said}");
        }
    }
}

#[test]
fn short_and_empty_cases_are_split_safely() {
    for cases in ["1f\n7e\n00121c0e10\n", "00\n", "", "1f\n7e\n00121c0e10"] {
        for (is_whole, said) in interpret(1, "p::g", cases) {
            assert!(is_whole, "{said}");
            assert_eq!(said, cases);
        }
    }
}

#[test]
fn an_interpreter_that_fails_gives_its_core_back() {
    let cases: String = (0..64).map(|it| format!("{it:02x}\n")).collect();
    let [(is_whole, said), (failed, _)] = interpret(2, "p::fails", &cases);
    assert!(is_whole, "{said}");
    assert!(!failed);
}
