//! One of the proven programs in the sandbox. It answers each line of input with a line.

use std::{
    io::{BufRead, BufReader, Write},
    process::{Child, ChildStdin, ChildStdout, Command, Stdio},
    thread,
};

pub struct Driver {
    child: Child,
    /// None once it is closed.
    input: Option<ChildStdin>,
    output: BufReader<ChildStdout>,
}

impl Driver {
    /// Needs the repository's root as the working directory.
    pub fn start(program: &str) -> Self {
        let mut child = Command::new("rattle/sandbox.sh")
            .args([
                "--offline",
                "--empty-home",
                "--ro-bind",
                ".tmp/third-party/proofs/verdicts",
                "/verdicts",
            ])
            .arg(format!("/verdicts/{program}.run"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("the sandbox starts");
        Self {
            input: child.stdin.take(),
            output: BufReader::new(child.stdout.take().expect("it is piped")),
            child,
        }
    }

    /// The answer to one line, for a program that writes it at once.
    pub fn ask(&mut self, line: &str) -> String {
        writeln!(self.input.as_mut().expect("it is open"), "{line}").expect("the program reads");
        let mut answer = String::new();
        self.output.read_line(&mut answer).expect("it answers");
        assert!(answer.ends_with('\n'), "no answer to {line:.80}");
        answer.pop();
        answer
    }
}

impl Drop for Driver {
    fn drop(&mut self) {
        // Only the sandbox itself, with all that is in it.
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// The program's answers to all of these lines.
pub fn answers(program: &str, lines: Vec<String>) -> Vec<String> {
    let mut driver = Driver::start(program);
    let count = lines.len();
    // Some write their answers only when the input ends.
    let mut input = driver.input.take().expect("it is open");
    let output = &mut driver.output;
    let found: Vec<String> = thread::scope(|scope| {
        scope.spawn(move || {
            for line in lines {
                // If it stopped, there are too few answers below.
                if writeln!(input, "{line}").is_err() {
                    return;
                }
            }
        });
        output
            .lines()
            .take(count)
            .map(|it| it.expect("it is text"))
            .collect()
    });
    assert_eq!(found.len(), count, "{program} stopped at a line");
    found
}

/// Bytes as these programs read them.
pub fn hex(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        "-".into()
    } else {
        hex::encode(bytes)
    }
}

pub fn unhex(text: &str) -> Vec<u8> {
    if text == "-" {
        Vec::new()
    } else {
        hex::decode(text).expect("the program writes hex")
    }
}
