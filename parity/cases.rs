//! Runs each recorded input again, through an original's own code and through the translation of its port, for
//! `snek rs bench`.

use std::fmt;
use std::hint::black_box;

/// The recorded inputs of one kind, and one of the two that answer them.
pub struct Case {
    name: String,
    run: Box<dyn Fn(&[u8])>,
    inputs: Vec<Vec<u8>>,
}

impl fmt::Display for Case {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&self.name)
    }
}

impl Case {
    pub fn run(&self) {
        for it in &self.inputs {
            (self.run)(it);
        }
    }

    /// What swole builds before it counts, which is all there already.
    pub fn ready(self) -> Self {
        self
    }
}

/// The inputs of lines such as `claims 0a0a 7`: a kind, an input and its answer.
#[allow(dead_code, reason = "each harness needs one of these")]
pub fn of_kind(recorded: &str, kind: &str) -> Vec<Vec<u8>> {
    let own = recorded
        .lines()
        .filter_map(|it| it.strip_prefix(kind)?.strip_prefix(' '));
    own.map(input).collect()
}

/// The inputs of lines such as `0a0a 7 9`: an input for all kinds, and the answer of each.
#[allow(dead_code, reason = "the same")]
pub fn of_all(recorded: &str) -> Vec<Vec<u8>> {
    recorded.lines().map(input).collect()
}

fn input(line: &str) -> Vec<u8> {
    let hex = line.split(' ').next().unwrap_or_default();
    let byte = |at: usize| u8::from_str_radix(&hex[at..at + 2], 16).expect("hexadecimal");
    (0..hex.len()).step_by(2).map(byte).collect()
}

/// `NAME/original` and `NAME/port`.
pub fn pair<Real, Ours>(
    name: &str,
    inputs: Vec<Vec<u8>>,
    original: impl Fn(&[u8]) -> Real + 'static,
    port: impl Fn(&[u8]) -> Ours + 'static,
) -> [Case; 2] {
    assert!(!inputs.is_empty(), "nothing is recorded for {name}");
    [
        Case {
            name: format!("{name}/original"),
            run: Box::new(move |it| drop(black_box(original(it)))),
            inputs: inputs.clone(),
        },
        Case {
            name: format!("{name}/port"),
            run: Box::new(move |it| drop(black_box(port(it)))),
            inputs,
        },
    ]
}
