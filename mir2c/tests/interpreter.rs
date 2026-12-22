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
            "-std=c11",
            "-O2",
            "-g",
            "-Wall",
            "-Wextra",
            "-Werror",
            "-Wno-empty-body",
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
