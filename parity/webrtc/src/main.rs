//! Compares `rattle/moq_webrtc` with moq-webrtc itself. Both run `rattle/moq_webrtc/src/cases.rt`.

mod inputs;

use std::collections::BTreeSet;
use std::panic::catch_unwind;
use std::sync::atomic::{AtomicU64, Ordering};

use rand::SeedableRng;
use rand_pcg::Pcg64Mcg;

type Run = fn(&[u8]) -> Vec<u8>;

struct Target {
    name: &'static str,
    real: Run,
    port: Run,
    input: fn(&mut Pcg64Mcg) -> Vec<u8>,
    /// How many times cheaper than a script it is.
    ease: u64,
}

macro_rules! targets {
    ($($name:ident $ease:literal)*) => {
        [$(Target {
            name: stringify!($name),
            real: moq_webrtc::open::$name,
            port: moq_webrtc_port::$name,
            input: inputs::$name,
            ease: $ease,
        }),*]
    };
}

const TARGETS: [Target; 9] = targets! {
    mux 1 paths 2 driver 1 answer 8 history 1 egress 1 payload 8 sdp 1 codec 4
};

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|it| format!("{it:02x}")).collect()
}

/// As `mix` in `rattle/moq_webrtc/src/main.rt`.
fn mix(bytes: &[u8]) -> u64 {
    bytes.iter().fold(1, |hash: u64, &it| {
        hash.wrapping_mul(31).wrapping_add(u64::from(it))
    })
}

fn fuzz(target: &Target, count: u64) {
    let threads = std::thread::available_parallelism().map_or(1, |it| it.get() as u64);
    let answers = AtomicU64::new(0);
    std::thread::scope(|scope| {
        let part = |seed| {
            let answers = &answers;
            move || {
                let mut random = Pcg64Mcg::seed_from_u64(seed);
                let mut seen = BTreeSet::new();
                for _ in 0..(count * target.ease).div_ceil(threads) {
                    let input = (target.input)(&mut random);
                    let Ok(real) = catch_unwind(|| (target.real)(&input)) else {
                        panic!("moq-webrtc panics: {} {}", target.name, hex(&input));
                    };
                    let port = (target.port)(&input);
                    assert!(
                        real == port,
                        "{} {}\nmoq-webrtc {}\nport       {}",
                        target.name,
                        hex(&input),
                        hex(&real),
                        hex(&port)
                    );
                    if seen.len() < 100_000 {
                        seen.insert(mix(&real));
                    }
                }
                answers.fetch_add(seen.len() as u64, Ordering::Relaxed);
            }
        };
        let parts: Vec<_> = (0..threads).map(|it| scope.spawn(part(it))).collect();
        for it in parts {
            if it.join().is_err() {
                std::process::exit(1);
            }
        }
    });
    let answers = answers.into_inner();
    println!(
        "{}: {} inputs agree, with {answers} answers or more",
        target.name,
        count * target.ease
    );
}

/// Prints inputs and moq-webrtc's answers.
fn record(target: &Target) {
    let mut random = Pcg64Mcg::seed_from_u64(9);
    let mut inputs = BTreeSet::new();
    let mut answers = BTreeSet::new();
    for _ in 0..20_000 {
        let input = (target.input)(&mut random);
        // The interpreter is slow.
        if input.len() > 1500 {
            continue;
        }
        if answers.insert((target.real)(&input)) {
            inputs.insert(input);
        }
        if inputs.len() == 120 {
            break;
        }
    }
    for it in inputs {
        println!("{} {} {}", target.name, hex(&it), mix(&(target.real)(&it)));
    }
}

/// With a number, compares that many random scripts of each kind, and more of what is cheap. With `record`, writes
/// `rattle/moq_webrtc/moq.txt`: inputs, and what moq-webrtc answers, for the tests that can't download it.
fn main() {
    let argument = std::env::args().nth(1);
    if argument.as_deref() == Some("record") {
        return TARGETS.iter().for_each(record);
    }
    let count = argument.map_or(100_000, |it| it.parse().expect("a count, or `record`"));
    let only = std::env::args().nth(2);
    for target in TARGETS
        .iter()
        .filter(|it| only.as_deref().is_none_or(|only| only == it.name))
    {
        fuzz(target, count);
    }
}
