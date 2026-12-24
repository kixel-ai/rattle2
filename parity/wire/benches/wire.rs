//! What the translated port costs, beside moq's own crates, for `just wire-sim`.

use moq_net::open;
use std::fmt;
use std::hint::black_box;
use swole::bench;

#[derive(Clone, Copy, PartialEq)]
enum By {
    Moq,
    Port,
}

#[derive(Clone, Copy)]
struct Case {
    what: &'static str,
    by: By,
}

impl fmt::Display for By {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(match self {
            By::Moq => "moq",
            By::Port => "port",
        })
    }
}

impl fmt::Display for Case {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}/{}", self.what, self.by)
    }
}

fn cases(all: &[&'static str]) -> Vec<Case> {
    all.iter()
        .flat_map(|what| [By::Moq, By::Port].map(|by| Case { what, by }))
        .collect()
}

type Again = Option<(usize, Option<Vec<u8>>)>;

fn moq(what: &str, kind: u8, bytes: &[u8]) -> Again {
    match what {
        "lite" => open::again::lite(kind, bytes),
        _ => open::again::ietf(kind, bytes),
    }
}

fn port(what: &str, kind: u8, bytes: &[u8]) -> Option<moq_wire::Decoded> {
    match what {
        "lite" => moq_wire::lite(6, kind, bytes),
        _ => moq_wire::ietf(22, kind, bytes),
    }
}

/// The messages that moq-net measures its codec with, each with its number.
fn messages(case: Case) -> (Case, Vec<(u8, Vec<u8>)>) {
    let mut wire = Vec::new();
    let messages = moq_net::fuzz::Messages::default();
    let kinds: &[u8] = match case.what {
        "lite" => {
            messages.encode_lite(&mut wire);
            &[6, 10, 12, 16, 13]
        }
        _ => {
            messages.encode_ietf(&mut wire);
            &[11, 12, 19]
        }
    };
    let mut parts = Vec::new();
    for &kind in kinds {
        let (consumed, written) = moq(case.what, kind, &wire).expect("a message");
        let rest = wire.split_off(consumed);
        // Both do the same work.
        let ours = port(case.what, kind, &wire).expect("a message");
        assert!(written.is_some());
        assert_eq!(ours.written(), written.as_deref());
        parts.push((kind, std::mem::replace(&mut wire, rest)));
    }
    assert!(wire.is_empty());
    (case, parts)
}

/// Reads each message, and writes it to a new `Vec`.
#[bench(args = cases(&["lite", "ietf"]), setup = messages)]
fn read_and_write((case, parts): &(Case, Vec<(u8, Vec<u8>)>)) {
    for (kind, bytes) in parts {
        match case.by {
            By::Moq => drop(black_box(moq(case.what, *kind, bytes))),
            By::Port => drop(black_box(port(case.what, *kind, bytes))),
        }
    }
}

/// Not `clock`, since only kio's wakes who waits for it.
const SCRIPTS: [&str; 5] = ["ledger", "paths", "objects", "ranges", "requests"];

/// The recorded inputs of a script, which is the same source on both sides.
fn script(case: Case) -> (Case, Vec<Vec<u8>>) {
    let recorded = include_str!("../../../rattle/moq_wire/moq.txt");
    let mut inputs = Vec::new();
    for line in recorded.lines() {
        let mut parts = line.split(' ');
        let (Some(target), Some(hex)) = (parts.next(), parts.next()) else {
            continue;
        };
        if target == case.what {
            let byte = |at: usize| u8::from_str_radix(&hex[at..at + 2], 16).expect("hexadecimal");
            inputs.push((0..hex.len()).step_by(2).map(byte).collect());
        }
    }
    assert!(!inputs.is_empty());
    (case, inputs)
}

/// Runs all of a script's recorded inputs.
#[bench(args = cases(&SCRIPTS), setup = script)]
fn run((case, inputs): &(Case, Vec<Vec<u8>>)) {
    for bytes in inputs {
        match case.by {
            By::Moq => {
                let run = match case.what {
                    "ledger" => open::ledger::run,
                    "paths" => open::paths::run,
                    "objects" => open::objects::run,
                    "ranges" => open::ranges::run,
                    _ => open::requests::run,
                };
                drop(black_box(run(bytes)));
            }
            By::Port => {
                let run = match case.what {
                    "ledger" => moq_wire::ledger,
                    "paths" => moq_wire::paths,
                    "objects" => moq_wire::objects,
                    "ranges" => moq_wire::ranges,
                    _ => moq_wire::requests,
                };
                drop(black_box(run(bytes)));
            }
        }
    }
}

/// A subscriber's own steps for 2,000 groups, of which `late` in 256 come late.
#[derive(Clone, Copy)]
struct Flow {
    late: u8,
    by: By,
}

impl fmt::Display for Flow {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}/{}", self.late, self.by)
    }
}

impl Flow {
    fn run(self) -> u64 {
        let run = match self.by {
            By::Moq => open::ledger::flow,
            By::Port => moq_wire::ledger_flow,
        };
        run(black_box(self.late), 2000)
    }
}

fn flows() -> Vec<Flow> {
    [0, 10, 100]
        .iter()
        .flat_map(|&late| [By::Moq, By::Port].map(|by| Flow { late, by }))
        .collect()
}

fn same_answer(flow: Flow) -> Flow {
    assert_eq!(
        Flow {
            by: By::Moq,
            ..flow
        }
        .run(),
        Flow {
            by: By::Port,
            ..flow
        }
        .run()
    );
    flow
}

#[bench(args = flows(), setup = same_answer)]
fn ledger_flow(flow: &Flow) {
    black_box(flow.run());
}

fn main() {
    swole::main();
}
