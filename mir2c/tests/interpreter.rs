//! Compares the C with the answers of Rattle's interpreter, which `rattle/mir.sh` wrote.

use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

const MIR: &str = "../rattle/spike/mir";
const FUNCTIONS: [&str; 2] = ["sum", "tally"];

fn read(name: &str) -> String {
    fs::read_to_string(format!("{MIR}/{name}")).expect(name)
}

fn translation() -> String {
    let exports = FUNCTIONS.map(|name| format!("spike::{name}"));
    mir2c::translate(&read("program.mir"), &exports).expect("the program has a translation")
}

/// Compiles the C with sanitizers and runs a function on every case. An error is what the C did wrong.
fn run(c: &str, function: &str, test: &str) -> Result<String, String> {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{test}-{function}"));
    fs::create_dir_all(&folder).expect("a folder for the test");
    let (program, binary) = (folder.join("program.c"), folder.join("check"));
    fs::write(&program, c).expect("the C can be written");
    let compiler = Command::new("clang")
        .args([
            "-std=gnu11",
            "-O2",
            "-g",
            "-Wall",
            "-Wextra",
            "-Werror",
            "-Wno-empty-body",
            "-Wno-unused-label",
        ])
        .args(["-fsanitize=address,undefined", "-fno-sanitize-recover=all"])
        .arg(format!("-DPROGRAM=\"{}\"", program.display()))
        .arg(format!("-DFUNCTION=spike_{function}"))
        .args(["tests/check.c", "-o"])
        .arg(&binary)
        .output()
        .expect("clang runs");
    assert!(
        compiler.status.success(),
        "{}",
        String::from_utf8_lossy(&compiler.stderr)
    );

    let mut check = Command::new(&binary)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("runs");
    let mut stdin = check.stdin.take().expect("a pipe");
    let cases = read("cases.txt");
    // A broken program can stop before it reads everything.
    let writer = std::thread::spawn(move || drop(stdin.write_all(cases.as_bytes())));
    let output = check.wait_with_output().expect("it ends");
    writer.join().expect("the cases are written");
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into_owned());
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

#[test]
fn the_committed_c_is_current() {
    let committed = fs::read_to_string("../python/src/spike.c").expect("the committed C");
    assert!(committed == translation(), "run `just mir`");
}

#[test]
fn c_and_interpreter_agree() {
    for function in FUNCTIONS {
        let answers = read(&format!("{function}.txt"));
        assert_eq!(answers.lines().count(), read("cases.txt").lines().count());
        assert_eq!(
            run(&translation(), function, "agree").as_ref(),
            Ok(&answers),
            "{function}"
        );
    }
}

/// Each edit is what the C would be if one rule of the translator were wrong.
#[test]
fn the_comparison_sees_a_broken_translator() {
    let broken = [
        // It lets a loop run once too often, which only the sanitizer may see.
        ("sum", "_4 = _5 < _6;", "_4 = _5 <= _6;"),
        // It widens a byte with its sign.
        ("sum", "_7 = (uint64_t)_9;", "_7 = (uint64_t)(int8_t)_9;"),
        // It gives an integer too few bits.
        ("sum", "uint64_t _2 = 0;", "uint16_t _2 = 0;"),
        // It leaves the wrong scope.
        ("tally", "goto end5;", "goto end4;"),
        // It lays out two fields in one place.
        ("tally", "UINT64_C(6)", "UINT64_C(4)"),
        // It loads too few bytes.
        ("tally", "memcpy(&_24, _12, 4);", "memcpy(&_24, _12, 2);"),
        // It takes the wrong operator.
        ("tally", "(uint64_t)_11 % ", "(uint64_t)_11 / "),
        // It drops one of an arm's keys.
        ("tally", " || _16 == UINT64_C(32)", ""),
    ];
    for (index, (function, rule, mistake)) in broken.into_iter().enumerate() {
        let c = translation();
        assert!(c.contains(rule), "the C has no `{rule}`");
        let result = run(
            &c.replace(rule, mistake),
            function,
            &format!("broken-{index}"),
        );
        assert_ne!(
            result,
            Ok(read(&format!("{function}.txt"))),
            "nothing saw `{mistake}`"
        );
    }
}
