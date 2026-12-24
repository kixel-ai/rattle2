//! What the frames of a window cost to send and to read, in `rattle-json` and in moq-json, for `snek rs bench`.

use std::fmt;

use moq_json::window;
use serde::{Deserialize, Serialize};
use swole::bench;

/// An entry, as moq-json's documentation of a window has it.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
struct Entry {
    group: u64,
    pts: u64,
    name: String,
    keyframe: bool,
}

fn entry(at: u64) -> Entry {
    Entry {
        group: at,
        pts: at * 2_002,
        name: format!("segment-{at:06}.m4s"),
        keyframe: at % 4 == 0,
    }
}

#[derive(Clone, Copy)]
struct Case {
    /// How many entries the window has.
    count: u64,
    is_port: bool,
}

impl fmt::Display for Case {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let by = if self.is_port { "port" } else { "moq" };
        write!(f, "{} entries/{by}", self.count)
    }
}

fn all() -> Vec<Case> {
    let both = |count| [false, true].map(|is_port| Case { count, is_port });
    [1, 100, 10_000].into_iter().flat_map(both).collect()
}

enum Encoder {
    Moq(Box<window::Encoder<Entry>>),
    Port(Box<rattle_json::window::Encoder>),
}

struct Writing {
    encoder: Encoder,
    next: u64,
}

impl Writing {
    fn new(case: Case) -> Self {
        let encoder = if case.is_port {
            Encoder::Port(Box::new(rattle_json::window::Encoder::new(
                Default::default(),
            )))
        } else {
            Encoder::Moq(Box::new(window::Encoder::new(Default::default())))
        };
        let mut it = Self { encoder, next: 0 };
        for _ in 0..case.count {
            it.push();
        }
        // So that the group has room for what is measured.
        it.header();
        it
    }

    fn push(&mut self) -> Vec<u8> {
        let entry = entry(self.next);
        self.next += 1;
        match &mut self.encoder {
            Encoder::Moq(it) => {
                let frame = it.push(&entry).expect("an entry");
                let text = frame.payload.to_vec();
                frame.commit();
                text
            }
            Encoder::Port(it) => {
                let frame = it.push(&entry).expect("an entry");
                let text = frame.text().to_vec();
                frame.commit();
                text
            }
        }
    }

    fn pop(&mut self) -> Vec<u8> {
        match &mut self.encoder {
            Encoder::Moq(it) => {
                let frame = it.pop(1).expect("a pop").expect("an entry");
                let text = frame.payload.to_vec();
                frame.commit();
                text
            }
            Encoder::Port(it) => {
                let frame = it.pop(1).expect("a pop").expect("an entry");
                let text = frame.text().to_vec();
                frame.commit();
                text
            }
        }
    }

    fn header(&mut self) -> Vec<u8> {
        match &mut self.encoder {
            Encoder::Moq(it) => {
                let frame = it.snapshot().expect("a header");
                let text = frame.payload.to_vec();
                frame.commit();
                text
            }
            Encoder::Port(it) => {
                let frame = it.restate().expect("a header");
                let text = frame.text().to_vec();
                frame.commit();
                text
            }
        }
    }
}

/// A push and a pop, by ops.
#[bench(args = all(), setup = Writing::new)]
fn slide(it: &mut Writing) -> [Vec<u8>; 2] {
    [it.push(), it.pop()]
}

/// The whole window, for a new group.
#[bench(args = all(), setup = Writing::new)]
fn restate(it: &mut Writing) -> Vec<u8> {
    it.header()
}

enum Decoder {
    Moq(Box<window::Decoder<Entry>>),
    Port(Box<rattle_json::window::Decoder>),
}

impl Decoder {
    fn new(case: Case) -> Self {
        if case.is_port {
            Self::Port(Box::new(rattle_json::window::Decoder::new(
                1 << 28,
                1 << 20,
            )))
        } else {
            Self::Moq(Box::new(window::Decoder::new(Default::default())))
        }
    }

    /// Reads a group, and counts the entries that are new.
    fn read(&mut self, group: &[Vec<u8>]) -> usize {
        let mut count = 0;
        match self {
            Self::Moq(it) => {
                let mut frames = it.group();
                for text in group {
                    frames.decode(text).expect("a frame");
                    while let Some(event) = frames.next_event() {
                        if let window::Event::Push { value, .. } = event {
                            std::hint::black_box(value);
                            count += 1;
                        }
                    }
                }
            }
            Self::Port(it) => {
                for (index, text) in group.iter().enumerate() {
                    let change = if index == 0 {
                        it.header(text)
                    } else {
                        it.op(text)
                    };
                    for (_, value) in change.expect("a frame").pushed {
                        std::hint::black_box(value.decode::<Entry>().expect("an entry"));
                        count += 1;
                    }
                }
            }
        }
        count
    }
}

struct Reading {
    case: Case,
    group: Vec<Vec<u8>>,
}

fn joining(case: Case) -> Reading {
    Reading {
        case,
        group: vec![Writing::new(case).header()],
    }
}

/// A new reader's header.
#[bench(args = all(), setup = joining)]
fn join(it: &Reading) -> usize {
    Decoder::new(it.case).read(&it.group)
}

fn following(case: Case) -> Reading {
    let mut writer = Writing::new(case);
    let mut group = vec![writer.header()];
    for _ in 0..500 {
        group.extend([writer.push(), writer.pop()]);
    }
    Reading { case, group }
}

/// A header, 500 pushes and 500 pops.
#[bench(args = all(), setup = following)]
fn follow(it: &Reading) -> usize {
    Decoder::new(it.case).read(&it.group)
}

fn main() {
    swole::main();
}
