//! Compares `rattle/moq_mux_core` with moq-mux itself. Both run `rattle/moq_mux_core/src/cases.rt`.

mod inputs;

use std::collections::{BTreeMap, BTreeSet};
use std::panic::catch_unwind;

use rand::SeedableRng;
use rand_pcg::Pcg64Mcg;

pub type Run = fn(&[u8]) -> Vec<u8>;

pub struct Target {
    pub name: &'static str,
    pub real: Run,
    pub port: Run,
    input: fn(&mut Pcg64Mcg) -> Vec<u8>,
}

pub const TARGETS: [Target; 4] = [
    Target {
        name: "annexb",
        real: moq_mux::open::annexb,
        port: moq_mux_core::annexb,
        input: inputs::annexb,
    },
    Target {
        name: "av1",
        real: moq_mux::open::av1,
        port: moq_mux_core::av1,
        input: inputs::av1,
    },
    Target {
        name: "fmp4",
        real: moq_mux::open::fmp4,
        port: moq_mux_core::fmp4,
        input: inputs::fmp4,
    },
    Target {
        name: "times",
        real: moq_mux::open::times,
        port: moq_mux_core::times,
        input: inputs::times,
    },
];

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|it| format!("{it:02x}")).collect()
}

/// As `mix` in `rattle/moq_mux_core/src/main.rt`.
fn mix(bytes: &[u8]) -> u64 {
    bytes.iter().fold(1, |hash: u64, &it| {
        hash.wrapping_mul(31).wrapping_add(u64::from(it))
    })
}

/// What an answer ends with: the error of a fragment, or that it was read, so that we see that the inputs reach each.
fn outcome(name: &str, answer: &[u8]) -> String {
    match answer.last() {
        Some(error) if name == "fmp4" && answer.len() < 28 => format!("error {error}"),
        _ if name == "fmp4" => "read".into(),
        _ => "answered".into(),
    }
}

fn fuzz(target: &Target, count: u64) {
    let threads = std::thread::available_parallelism().map_or(1, |it| it.get() as u64);
    let mut outcomes: BTreeMap<String, u64> = BTreeMap::new();
    std::thread::scope(|scope| {
        let part = |seed| {
            move || {
                let mut random = Pcg64Mcg::seed_from_u64(seed);
                let mut outcomes: BTreeMap<String, u64> = BTreeMap::new();
                for _ in 0..count.div_ceil(threads) {
                    let input = (target.input)(&mut random);
                    let real = catch_unwind(|| (target.real)(&input));
                    let Ok(real) = real else {
                        panic!("moq-mux panics: {} {}", target.name, hex(&input));
                    };
                    let port = (target.port)(&input);
                    assert!(
                        real == port,
                        "{} {}\nmoq-mux {}\nport    {}",
                        target.name,
                        hex(&input),
                        hex(&real),
                        hex(&port)
                    );
                    *outcomes.entry(outcome(target.name, &real)).or_default() += 1;
                }
                outcomes
            }
        };
        let parts: Vec<_> = (0..threads).map(|it| scope.spawn(part(it))).collect();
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

/// Prints inputs and moq-mux's answers: of each outcome a few, since most changed fragments fail alike.
fn record(target: &Target) {
    let mut random = Pcg64Mcg::seed_from_u64(9);
    let mut inputs = BTreeSet::new();
    let mut outcomes: BTreeMap<String, usize> = BTreeMap::new();
    for _ in 0..100_000 {
        let input = (target.input)(&mut random);
        // The interpreter is slow.
        if input.len() > 300 {
            continue;
        }
        let outcome = outcome(target.name, &(target.real)(&input));
        let most = if outcome.starts_with("error") {
            12
        } else {
            250
        };
        let count = outcomes.entry(outcome).or_default();
        if *count < most && inputs.insert(input) {
            *count += 1;
        }
    }
    for it in inputs {
        println!("{} {} {}", target.name, hex(&it), mix(&(target.real)(&it)));
    }
}

/// With a number, compares that many random inputs of each kind. With `record`, writes `rattle/moq_mux_core/moq.txt`: inputs,
/// and what moq-mux answers, for the tests that can't download it.
pub fn run() {
    let argument = std::env::args().nth(1);
    if argument.as_deref() == Some("record") {
        return TARGETS.iter().for_each(record);
    }
    let count = argument.map_or(100_000, |it| it.parse().expect("a count, or `record`"));
    for target in &TARGETS {
        fuzz(target, count);
    }
}
