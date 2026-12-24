//! Compares a function of kodecs with ours on random inputs, and records what kodecs answers. `parity/kodecs_syntax` has this
//! module too.

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use rand::SeedableRng;
use rand::rngs::StdRng;

/// A function of both, and inputs for it.
pub struct Target {
    pub name: &'static str,
    /// `None` if it refuses the input.
    pub real: fn(&[u8]) -> Option<Vec<u8>>,
    pub ours: fn(&[u8]) -> Option<Vec<u8>>,
    pub input: fn(&mut StdRng) -> Vec<u8>,
    /// What kind of an answer it is, to see that the inputs reach each.
    pub label: fn(&[u8]) -> String,
    /// How many inputs of each kind to record.
    pub recorded: usize,
}

/// Compares random inputs of each target for that many seconds.
pub fn fuzz_all<'a>(targets: impl Iterator<Item = &'a Target>, seconds: u64) {
    std::thread::scope(|scope| {
        for target in targets {
            scope.spawn(move || fuzz(target, Duration::from_secs(seconds)));
        }
    });
}

/// Compares one input, and gives the kind of its answer.
pub fn compare(target: &Target, input: &[u8]) -> String {
    let real = (target.real)(input);
    let ours = (target.ours)(input);
    if real != ours {
        // Both from shortly before the first difference on.
        let [real, ours] = [&real, &ours].map(|it| it.as_deref().unwrap_or(b"refused"));
        let same = real.iter().zip(ours).take_while(|(a, b)| a == b).count();
        let [real, ours] = [real, ours].map(|it| {
            let (from, to) = (same.saturating_sub(200), (same + 200).min(it.len()));
            it[from..to].escape_ascii().to_string()
        });
        panic!(
            "{} of {input:02x?}, at {same}\nreal {real}\nours {ours}",
            target.name
        );
    }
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

pub fn record(targets: &[Target], more: Vec<(&'static str, Vec<u8>)>) {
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
