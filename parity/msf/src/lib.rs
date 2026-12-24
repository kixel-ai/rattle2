//! Compares `rattle/moq_msf` with moq's own crates, by its translation.

mod catalogs;
mod inputs;

use std::collections::BTreeSet;
use std::io::Write;
use std::sync::atomic::{AtomicU64, Ordering};

use rand::SeedableRng;
use rand_pcg::Pcg64Mcg;
use serde_json::json;

use moq_mux::msf_open::{cases, read, rewrites, segment};

pub type Run = fn(&[u8]) -> String;

/// moq's answers, and those of the port's translation, with texts that show how often each thing was decided.
pub const TARGETS: [(&str, Run, Run, &[&str]); 3] = [
    (
        "tracks",
        cases::tracks,
        port::run_tracks,
        &[
            "video ",
            "audio ",
            "text ",
            "=broadcast ",
            "container unknown",
            "container cmaf",
            "interval 2000",
            "interval none",
            "fit no",
            "refused namespace",
            "refused missing init",
            "refused missing codec",
            "refused missing audio",
            "refused invalid number",
        ],
    ),
    (
        "inits",
        cases::inits,
        port::run_inits,
        &["refused", "=has AAAA", "init1"],
    ),
    (
        "values",
        cases::values,
        port::run_values,
        &[
            "reserved yes",
            "=place ",
            "nowhere",
            "version yes",
            "group none",
            "writes none",
        ],
    ),
];

/// With a number, compares that many random inputs of each kind. With `record`, writes `rattle/moq_msf/moq.txt`: inputs, and
/// what moq's own crates answer, for the tests that can't download them. With `catalogs` and a number, writes what moq reads
/// in that many random catalogs, for `compare.ts`.
pub fn main() {
    let arguments: Vec<_> = std::env::args().skip(1).collect();
    let count = |at: usize| -> usize {
        arguments
            .get(at)
            .map_or(100_000, |it| it.parse().expect("a count"))
    };
    match arguments.first().map(String::as_str) {
        Some("record") => record(),
        Some("catalogs") => write_catalogs(count(1)),
        _ => {
            limits();
            fuzz(count(0));
        }
    }
}

fn compare(index: usize, input: &str) -> String {
    let (name, real, port, _) = TARGETS[index];
    let answer = real(input.as_bytes());
    assert_eq!(
        answer,
        port(input.as_bytes()),
        "{name} of {input:?}: moq's answer, and ours"
    );
    answer
}

/// Around the most init data that a catalog may have, as one entry that many tracks share.
fn limits() {
    const SIZE: usize = 1 << 19;
    for (more, is_read) in [(0, true), (1, false)] {
        let mut lines = vec![format!("e\tshared\tinline\t{}", "A".repeat(SIZE))];
        lines.extend((0..64).map(|_| "t\t\t=shared".to_string()));
        lines.push(format!("t\t={}\t", "B".repeat(more)));
        let answer = compare(1, &lines.join("\n"));
        assert_eq!(!answer.starts_with("refused"), is_read);
    }
    println!("inits: the same answers at 32 MiB and a byte over");
}

const THREADS: usize = 8;

fn fuzz(count: usize) {
    for (index, (name, .., words)) in TARGETS.iter().enumerate() {
        let seen: Vec<AtomicU64> = words.iter().map(|_| AtomicU64::new(0)).collect();
        std::thread::scope(|scope| {
            for thread in 0..THREADS {
                let seen = &seen;
                scope.spawn(move || {
                    for it in (thread..count).step_by(THREADS) {
                        let mut random =
                            Pcg64Mcg::seed_from_u64((it * TARGETS.len() + index) as u64);
                        let answer = compare(index, &inputs::random(name, &mut random));
                        for (word, seen) in words.iter().zip(seen) {
                            seen.fetch_add(u64::from(answer.contains(word)), Ordering::Relaxed);
                        }
                    }
                });
            }
        });
        let seen: Vec<_> = words.iter().zip(&seen).collect();
        println!("{name}: the same answers to {count} random inputs, of them {seen:?}");
    }
}

fn record() {
    let mut random = Pcg64Mcg::seed_from_u64(30);
    let mut inputs = BTreeSet::new();
    for (index, (name, ..)) in TARGETS.iter().enumerate() {
        for _ in 0..500 {
            let input = inputs::random(name, &mut random);
            // The interpreter is slow.
            if input.len() < 400 {
                inputs.insert((index, input));
            }
        }
    }
    for (index, input) in inputs {
        let hex: String = input.bytes().map(|it| format!("{it:02x}")).collect();
        let hash = TARGETS[index].1(input.as_bytes())
            .bytes()
            .fold(1_u64, |hash, it| {
                hash.wrapping_mul(31).wrapping_add(u64::from(it))
            });
        println!("{} {hex} {hash}", TARGETS[index].0);
    }
}

fn write_catalogs(count: usize) {
    let mut random = Pcg64Mcg::seed_from_u64(7);
    // With the shared fixture `catalog-names.json`.
    let seeds = moq_msf::fuzz::seeds()
        .into_iter()
        .map(|it| String::from_utf8(it.data).expect("a text"));
    let segment = segment();
    let random = (0..count).map(|_| catalogs::catalog(&mut random, &segment));
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    for text in seeds.chain(random) {
        let rust = match read(&text, "a/b") {
            Ok(it) => json!({"read": it}),
            Err((stage, error)) => json!({"stage": stage, "error": error}),
        };
        let line = json!({"text": text, "base": "a/b", "rust": rust, "rewrites": rewrites(&text)});
        writeln!(out, "{line}").expect("a reader");
    }
}
