//! Compares the translations of `rattle/kodecs_h265` and `rattle/kodecs_rtmp_wire` with the real crates.

use std::collections::BTreeMap;
use std::path::Path;
use std::time::{Duration, Instant};

use rand::SeedableRng;
use rand::rngs::StdRng;

pub mod h265;
pub mod rtmp;

/// A function of both, and inputs for it.
pub struct Target {
    pub name: &'static str,
    /// `None` if it refuses the input.
    pub real: fn(&[u8]) -> Option<Vec<u8>>,
    pub ours: fn(&[u8]) -> Option<Vec<u8>>,
    input: fn(&mut StdRng) -> Vec<u8>,
    /// What kind of an answer it is, to see that the inputs reach each.
    label: fn(&[u8]) -> String,
    /// How many inputs of each kind to record.
    pub recorded: usize,
}

/// With a number, compares random inputs of each target for that many seconds. With `record` and a crate, prints inputs
/// and what the real one answers, for the tests that can't download it.
pub fn run() {
    let arguments: Vec<_> = std::env::args().skip(1).collect();
    if let [command, name] = &arguments[..]
        && command == "record"
    {
        let root = Path::new(".tmp/kodecs");
        return match name.as_str() {
            "kodecs_h265" => record(h265::TARGETS, h265::captures(root)),
            "kodecs_rtmp_wire" => record(rtmp::TARGETS, rtmp::captures(root)),
            _ => panic!("{name} has nothing to record"),
        };
    }
    let seconds = arguments
        .first()
        .map_or(5, |it| it.parse().expect("seconds, or `record`"));
    std::thread::scope(|scope| {
        for target in h265::TARGETS.iter().chain(rtmp::TARGETS) {
            scope.spawn(move || fuzz(target, Duration::from_secs(seconds)));
        }
    });
}

/// Compares one input, and gives the kind of its answer.
fn compare(target: &Target, input: &[u8]) -> String {
    let real = (target.real)(input);
    let ours = (target.ours)(input);
    assert!(
        real == ours,
        "{} of {input:02x?}\nreal {real:02x?}\nours {ours:02x?}",
        target.name
    );
    real.map_or("refused".into(), |it| (target.label)(&it))
}

fn fuzz(target: &Target, time: Duration) {
    let mut rng = StdRng::seed_from_u64(1);
    let start = Instant::now();
    let mut kinds = BTreeMap::<_, u64>::new();
    while start.elapsed() < time {
        *kinds
            .entry(compare(target, &(target.input)(&mut rng)))
            .or_default() += 1;
    }
    let count: u64 = kinds.values().sum();
    println!("{}: {count} inputs agree: {kinds:#?}", target.name);
}

fn record(targets: &[Target], more: Vec<(&'static str, Vec<u8>)>) {
    let print = |target: &Target, input: &[u8]| {
        compare(target, input);
        let answer = (target.real)(input).map_or(0, |it| hash(&it));
        let hex: String = input.iter().map(|it| format!("{it:02x}")).collect();
        println!("{} {hex} {answer}", target.name);
    };
    for (name, input) in more {
        let target = targets.iter().find(|it| it.name == name).expect("a target");
        print(target, &input);
    }
    for target in targets.iter().filter(|it| it.recorded > 0) {
        let mut rng = StdRng::seed_from_u64(2);
        let mut kinds = BTreeMap::<_, usize>::new();
        for _ in 0..200_000 {
            let input = (target.input)(&mut rng);
            // The interpreter reads each of them.
            if input.len() > 6000 || (input.len() > 1500 && target.name != "handshake") {
                continue;
            }
            let count = kinds.entry(compare(target, &input)).or_default();
            if *count < target.recorded {
                *count += 1;
                print(target, &input);
            }
        }
    }
}

/// FNV-1a, as in `cases.rt`.
fn hash(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, it| {
        (hash ^ u64::from(*it)).wrapping_mul(0x100_0000_01b3)
    })
}
