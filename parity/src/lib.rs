//! What the real `kio::clock::Instant` and `rand_pcg` give, for the stand-ins in the pinned external `kio` and `rattle/rand_pcg`.

#[cfg(test)]
#[path = "../scripts.rs"]
pub mod scripts;
#[cfg(test)]
mod test;

use std::fmt::Write;
use std::time::Duration;

use kio::clock::Instant;
use rand::{Rng, RngExt, SeedableRng};
use rand_pcg::Pcg32;

/// The calls to compare: every pair of edge cases, and random values of every size.
pub fn calls() -> Vec<String> {
    let mut random = Pcg32::seed_from_u64(1);
    let mut calls = Vec::new();

    let times = [
        0,
        1,
        999_999_999,
        1_000_000_000,
        1 << 63,
        u64::MAX - 1,
        u64::MAX,
    ];
    let steps = [
        (0, 0),
        (0, 1),
        (1, 0),
        (18_446_744_073, 709_551_615),
        (18_446_744_073, 709_551_616),
        (u64::MAX, 999_999_999),
    ];
    for a in times {
        for b in times {
            for (seconds, nanos) in steps {
                calls.push(format!("instant {a} {b} {seconds} {nanos}"));
            }
        }
    }
    for _ in 0..200 {
        let (a, b, step) = (sized(&mut random), sized(&mut random), sized(&mut random));
        calls.push(format!(
            "instant {a} {b} {} {}",
            step / 1_000_000_000,
            step % 1_000_000_000
        ));
    }

    let highs = [
        0,
        1,
        2,
        999,
        1000,
        (1 << 32) - 1,
        1 << 32,
        (1 << 63) - 1,
        1 << 63,
        u64::MAX - 1,
        u64::MAX,
    ];
    let mut seeds = vec![0, 1, u64::MAX];
    seeds.extend((0..60).map(|_| random.next_u64()));
    for seed in seeds {
        let mut call = format!("pcg {seed}");
        for _ in 0..16 {
            let draw = match random.random_range(0..5) {
                0 => "word".to_string(),
                1 => "long".to_string(),
                2 => "half".to_string(),
                3 => highs[random.random_range(0..highs.len())].to_string(),
                _ => sized(&mut random).to_string(),
            };
            write!(call, " {draw}").unwrap();
        }
        calls.push(call);
    }
    calls
}

/// A number with any count of bits.
fn sized(random: &mut Pcg32) -> u64 {
    random.next_u64() >> random.random_range(0..64)
}

/// What the real crate gives for a call, as `rattle/parity` prints it.
pub fn answer(call: &str) -> String {
    let words: Vec<&str> = call.split(' ').collect();
    match words[0] {
        "instant" => times(&words),
        "pcg" => randoms(&words),
        other => panic!("no such call: {other}"),
    }
}

fn number(word: &str) -> u64 {
    word.parse().unwrap()
}

fn times(words: &[&str]) -> String {
    let instant = |word| {
        Instant::ZERO
            .checked_add(Duration::from_nanos(number(word)))
            .unwrap()
    };
    let (a, b) = (instant(words[1]), instant(words[2]));
    let step = Duration::new(number(words[3]), number(words[4]) as u32);
    let since = |time: Duration| format!("{} {}", time.as_secs(), time.subsec_nanos());
    let at = |time: Option<Instant>| match time {
        Some(time) => time.duration_since(Instant::ZERO).as_nanos().to_string(),
        None => "-".to_string(),
    };
    [
        u8::from(a < b).to_string(),
        u8::from(a == b).to_string(),
        since(a.duration_since(b)),
        since(a.saturating_duration_since(b)),
        a.checked_duration_since(b).map_or("-".to_string(), since),
        at(a.checked_add(step)),
        at(a.checked_sub(step)),
        at(Some(a.saturating_add(step))),
        at(Some(a.saturating_sub(step))),
    ]
    .join(" ")
}

fn randoms(words: &[&str]) -> String {
    let mut random = Pcg32::seed_from_u64(number(words[1]));
    let draws: Vec<String> = words[2..]
        .iter()
        .map(|word| match *word {
            "word" => random.next_u32().to_string(),
            "long" => random.next_u64().to_string(),
            "half" => u8::from(random.random_bool(0.5)).to_string(),
            high => random.random_range(0..=number(high)).to_string(),
        })
        .collect();
    draws.join(" ")
}
