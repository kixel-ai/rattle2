//! Compares `rattle/hls_export` with moq-hls itself. Both run its `src/cases.rt`.

mod inputs;
#[path = "../../words.rs"]
mod words;

use std::collections::{BTreeMap, BTreeSet};
use std::panic::catch_unwind;

use rand::SeedableRng;
use rand_pcg::Pcg64Mcg;
use words::Work;

pub type Run = fn(&[u8]) -> Vec<u8>;

pub struct Target {
    pub name: &'static str,
    pub real: Run,
    pub port: Run,
    input: fn(&mut Pcg64Mcg) -> Vec<u8>,
    /// What an answer may have, so that we see that the inputs reach each.
    marks: &'static [&'static str],
}

pub const TARGETS: [Target; 8] = [
    Target {
        name: "grid",
        real: moq_hls::open::grid,
        port: port::grid,
        input: inputs::grid,
        marks: &[],
    },
    Target {
        name: "export",
        real: moq_hls::open::export,
        port: port::export,
        input: inputs::export,
        marks: &[
            "EXTINF",
            "GAP",
            "DISCONTINUITY-SEQUENCE",
            "ENDLIST",
            "DATE-TIME",
        ],
    },
    Target {
        name: "replace",
        real: moq_hls::open::replace,
        port: port::replace,
        input: inputs::replace,
        marks: &["EXTINF", "X-DISCONTINUITY\n", "ENDLIST", "run2"],
    },
    Target {
        name: "low_latency",
        real: moq_hls::open::low_latency,
        port: port::low_latency,
        input: inputs::low_latency,
        marks: &["X-PART:", "SKIP:", "PRELOAD-HINT", "ENDLIST"],
    },
    Target {
        name: "media",
        real: moq_hls::open::media,
        port: port::media,
        input: inputs::text,
        marks: &["EXTINF", "SKIP:", "PRELOAD-HINT", "ENDLIST", "BYTERANGE"],
    },
    Target {
        name: "master",
        real: moq_hls::open::master,
        port: port::master,
        input: inputs::text,
        marks: &["TYPE=AUDIO", "STREAM-INF", "RESOLUTION", "LANGUAGE"],
    },
    Target {
        name: "mpd",
        real: moq_hls::open::mpd,
        port: port::mpd,
        input: inputs::text,
        marks: &["dynamic", "<S ", "frameRate", "Channel"],
    },
    Target {
        name: "request",
        real: moq_hls::open::requests,
        port: port::requests,
        input: inputs::text,
        marks: &[
            "waits", " delta", "bytes ", "media", "init", "segment", " of ",
        ],
    },
];

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|it| format!("{it:02x}")).collect()
}

/// As `mix` in `rattle/hls_export/src/main.rt`.
fn mix(bytes: &[u8]) -> u64 {
    bytes.iter().fold(1, |hash: u64, &it| {
        hash.wrapping_mul(31).wrapping_add(u64::from(it))
    })
}

fn has(text: &[u8], mark: &str) -> bool {
    text.windows(mark.len()).any(|it| it == mark.as_bytes())
}

fn outcome(target: &Target, answer: &[u8]) -> String {
    let marks = target.marks.iter().filter(|it| has(answer, it));
    let marks: Vec<&str> = marks.map(|it| it.trim()).collect();
    match (target.name, answer.len()) {
        ("grid", 0..100) => "a short log".into(),
        ("grid", 100..1000) => "a log".into(),
        ("grid", _) => "a long log".into(),
        _ if marks.is_empty() => "none".into(),
        _ => marks.join(", "),
    }
}

/// Its lines, with the other bytes escaped.
fn shown(answer: &[u8]) -> String {
    answer.escape_ascii().to_string().replace("\\n", "\n")
}

/// Leaves out parts of an input for as long as the answers differ.
fn shrink(target: &Target, mut input: Vec<u8>) -> Vec<u8> {
    let mut size = input.len();
    while size > 0 {
        let mut at = 0;
        while at < input.len() {
            let mut less = input.clone();
            less.drain(at..(at + size).min(input.len()));
            let real = catch_unwind(|| (target.real)(&less));
            if real.is_ok_and(|it| it != (target.port)(&less)) {
                input = less;
            } else {
                at += size;
            }
        }
        size /= 2;
    }
    input
}

fn fuzz(target: &Target, count: u64) {
    let threads = std::thread::available_parallelism().map_or(1, |it| it.get() as u64);
    let part = |seed| {
        let mut random = Pcg64Mcg::seed_from_u64(seed);
        let mut outcomes: BTreeMap<String, u64> = BTreeMap::new();
        for _ in 0..count.div_ceil(threads) {
            let input = (target.input)(&mut random);
            let Ok(real) = catch_unwind(|| (target.real)(&input)) else {
                panic!("moq-hls panics: {} {}", target.name, hex(&input));
            };
            if real != (target.port)(&input) {
                let input = shrink(target, input);
                panic!(
                    "{} {}\nmoq-hls {}\nport    {}",
                    target.name,
                    hex(&input),
                    shown(&(target.real)(&input)),
                    shown(&(target.port)(&input))
                );
            }
            *outcomes.entry(outcome(target, &real)).or_default() += 1;
        }
        outcomes
    };
    let mut outcomes: BTreeMap<String, u64> = BTreeMap::new();
    std::thread::scope(|scope| {
        let parts: Vec<_> = (0..threads)
            .map(|it| scope.spawn(move || part(it)))
            .collect();
        for it in parts {
            let Ok(part) = it.join() else {
                std::process::exit(1);
            };
            for (outcome, count) in part {
                *outcomes.entry(outcome).or_default() += count;
            }
        }
    });
    println!("{}: {outcomes:?}", target.name);
}

/// Prints inputs and moq-hls's answers: a few of each outcome.
fn record(target: &Target) {
    let mut random = Pcg64Mcg::seed_from_u64(9);
    let mut inputs = BTreeSet::new();
    let mut outcomes: BTreeMap<String, usize> = BTreeMap::new();
    let most = match target.name {
        "grid" => 80,
        "export" => 48,
        "replace" | "low_latency" => 24,
        _ => 16,
    };
    for _ in 0..50_000 {
        let input = (target.input)(&mut random);
        // The interpreter is slow.
        if !(1..=300).contains(&input.len()) || input.windows(2).any(|it| it == [0xab, 0xcd]) {
            continue;
        }
        let answer = (target.real)(&input);
        if answer.len() > 20_000 {
            continue;
        }
        let count = outcomes.entry(outcome(target, &answer)).or_default();
        if *count < most && inputs.insert(input) {
            *count += 1;
        }
    }
    for it in inputs {
        println!(
            "{}_cases {} {}",
            target.name,
            hex(&it),
            mix(&(target.real)(&it))
        );
    }
}

/// Compares that many random scripts of each kind, or records inputs and what moq-hls answers, for the tests that can't download it.
pub fn run() {
    let work = words::asked().1;
    for target in &TARGETS {
        match work {
            Work::Compare(count) => fuzz(target, count),
            Work::Record => record(target),
        }
    }
}
