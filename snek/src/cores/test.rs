use super::*;
use std::fs;
use std::io::Read;
use std::process::Stdio;

/// Stands in for `mirtext`, and fails if more than `limit` of its interpreters run at once.
const MIRTEXT: &str = r#"#!/usr/bin/env bash
set -euo pipefail
[ "$1" = run ] || exit 0
cd ..
for ((it = 0; it < $(cat limit); it++)); do
    if mkdir "core.$it" 2>/dev/null; then
        # Long enough for the others to come.
        sleep 0.01
        rmdir "core.$it"
        [ "$3" != p::fails ] || exit 1
        cat
        exit
    fi
done
echo "too many at once" >&2
exit 1
"#;

/// Prints two crates at once with this many cores, one of which interprets this function. Says how each ended.
fn print(count: usize, function: &str) -> [(bool, String); 2] {
    let folder = tempfile::tempdir().unwrap();
    fs::write(folder.path().join("limit"), count.to_string()).unwrap();
    let cores = Cores::new(count).unwrap();
    let script = include_str!("../../../rattle/print.sh").replace("cd /proofs\n", "");
    let runs = ["p::f", function].map(|function| {
        let own = tempfile::tempdir_in(folder.path()).unwrap().keep();
        fs::write(own.join("mirtext.sh"), MIRTEXT).unwrap();
        // A test that runs a file that it wrote fails if another one forks in between.
        let script = script.replace("./mirtext ", "bash ./mirtext.sh ");
        let script = script.replace("\"./$crate\" >/dev/null 5<&-\n", "");
        let mut command = cores.bash().unwrap();
        let cases: String = (0..64).map(|it| format!("{it:02x}\n")).collect();
        fs::write(own.join("cases"), &cases).unwrap();
        let script = script.replace("cat >\"$work/cases.txt\"", "cat cases >\"$work/cases.txt\"");
        command
            .args(["-c", &script, "print.sh", "p", "", "", "", function, ""])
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
    let mut file = cores.0;
    file.write_all(b"!").unwrap();
    let mut left = vec![0; count + 2];
    let size = file.read(&mut left).unwrap();
    assert_eq!(left[..size], [&vec![b'.'; count][..], b"!"].concat());
    ended
}

#[test]
fn all_crates_share_the_cores() {
    for count in [1, 3] {
        for (is_whole, said) in print(count, "p::g") {
            assert!(is_whole, "{said}");
            let cases: String = (0..64).map(|it| format!("{it:02x}\n")).collect();
            assert!(said.ends_with(&cases), "{said}");
        }
    }
}

#[test]
fn an_interpreter_that_fails_gives_its_core_back() {
    let [(is_whole, said), (failed, _)] = print(2, "p::fails").map(|it| it);
    assert!(is_whole, "{said}");
    assert!(!failed);
}
