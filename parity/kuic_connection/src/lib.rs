//! Compares `rattle/kuic_connection` with the `kuic::connection` that `rattle/kuic_conn` ports.
//!
//! Both sides run the same script, with the same calls, datagrams and times, and every answer has to be the same: what they send and to
//! whom, when they want to be called again, what they tell, and their counters. Where the port differs on purpose, `kuic` notes the cause
//! by name, and a run may differ from there on, but nowhere else.

mod edge;
mod explain;
#[path = "../../../.tmp/kuic_connection/scripts/hash.rs"]
mod hash;
#[path = "../../../.tmp/kuic_connection/scripts/net.rs"]
mod net;
#[path = "../../../.tmp/kuic_connection/scripts/script.rs"]
#[allow(unused_labels, reason = "Rattle names goals by them")]
mod script;
#[path = "../../../.tmp/kuic_connection/scripts/toy.rs"]
#[allow(dead_code, reason = "the port has its own")]
mod toy;
#[path = "../../words.rs"]
mod words;
mod types {
    pub(crate) use port::*;
}

use std::collections::{BTreeMap, HashSet};

use rand::{Rng, RngExt, SeedableRng};
use rand_pcg::Pcg64Mcg;
use words::Work;

fn input(random: &mut Pcg64Mcg, most: usize) -> Vec<u8> {
    let mut bytes = vec![0; random.random_range(0..most)];
    random.fill_bytes(&mut bytes);
    bytes
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|it| format!("{it:02x}")).collect()
}

/// How a run went.
enum Verdict {
    /// Every answer was the same, of which this is the sum.
    Same(u64),
    /// They were the same until `kuic` came to this.
    Stops(&'static str),
    Differs,
}

fn judge(bytes: &[u8]) -> Verdict {
    let answer = kuic::script::pair_cases(bytes);
    if answer == port::pair_cases(bytes) {
        return Verdict::Same(answer);
    }
    let run = explain::Both::run(bytes);
    match run.cause() {
        Some(cause) => Verdict::Stops(cause),
        None => Verdict::Differs,
    }
}

/// Inputs with kuic's answers, for the tests that can't download it. Those that stop have no answer to compare.
fn record() {
    let mut random = Pcg64Mcg::seed_from_u64(9);
    let mut inputs: Vec<Vec<u8>> = vec![vec![]];
    inputs.extend((0..150).map(|_| input(&mut random, 120)));
    inputs.extend((0..10).map(|_| input(&mut random, 600)));
    for bytes in inputs {
        match judge(&bytes) {
            Verdict::Same(answer) => println!("{} {answer}", hex(&bytes)),
            Verdict::Stops(_) => {}
            Verdict::Differs => panic!("kuic and the port differ for {}", hex(&bytes)),
        }
    }
}

fn fuzz(count: u64) {
    let threads = 8;
    let parts: Vec<_> = std::thread::scope(|scope| {
        let parts: Vec<_> = (0..threads)
            .map(|part| {
                scope.spawn(move || {
                    let mut random = Pcg64Mcg::seed_from_u64(part);
                    let mut answers = HashSet::new();
                    let mut stops = BTreeMap::<_, u64>::new();
                    for _ in 0..count / threads {
                        let bytes = input(&mut random, 300);
                        match judge(&bytes) {
                            Verdict::Same(answer) => {
                                answers.insert(answer);
                            }
                            Verdict::Stops(cause) => *stops.entry(cause).or_default() += 1,
                            Verdict::Differs => {
                                panic!("kuic and the port differ for {}", hex(&bytes))
                            }
                        }
                    }
                    (answers, stops)
                })
            })
            .collect();
        parts.into_iter().map(|part| part.join().unwrap()).collect()
    });
    let mut answers = HashSet::new();
    let mut stops = BTreeMap::<_, u64>::new();
    for (own, causes) in parts {
        answers.extend(own);
        for (cause, count) in causes {
            *stops.entry(cause).or_default() += count;
        }
    }
    for (cause, count) in &stops {
        println!("{count} stop: {cause}");
    }
    let stopped: u64 = stops.values().sum();
    println!(
        "{count} inputs: kuic and the port agree, on {} ways for a connection to go, or until those {stopped} stop",
        answers.len()
    );
}

/// Prints how many of the first random inputs of `fuzz` come to each kind of answer, to see what they test.
fn reach(count: u64) {
    let mut random = Pcg64Mcg::seed_from_u64(0);
    let mut runs = BTreeMap::<String, u64>::new();
    for _ in 0..count {
        let kinds = explain::Both::run(&input(&mut random, 300)).kinds();
        for kind in kinds {
            *runs.entry(kind).or_default() += 1;
        }
    }
    for (kind, runs) in runs {
        println!("{runs} of {count}: {kind}");
    }
}

/// Prints the shortest of these inputs for each place where the two first differ, to look for the causes.
fn find(count: u64) {
    let found = std::sync::Mutex::new(BTreeMap::<String, (u64, Vec<u8>)>::new());
    let same = std::sync::atomic::AtomicU64::new(0);
    // Other inputs than last time.
    let seed: u64 = std::env::var("SEED").map_or(0, |it| it.parse().expect("a number"));
    std::thread::scope(|scope| {
        for part in 0..8 {
            let (found, same) = (&found, &same);
            scope.spawn(move || {
                let mut random = Pcg64Mcg::seed_from_u64(1000 + 8 * seed + part);
                for _ in 0..count / 8 {
                    let bytes = input(&mut random, 150);
                    let run = std::panic::catch_unwind(|| judge(&bytes));
                    let place = match run {
                        Ok(Verdict::Same(_)) => {
                            same.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                            continue;
                        }
                        Ok(Verdict::Stops(cause)) => format!("stops: {cause}"),
                        Ok(Verdict::Differs) => explain::Both::run(&bytes).place(),
                        Err(_) => "panics".into(),
                    };
                    let mut found = found.lock().unwrap();
                    let (times, shortest) = found.entry(place).or_insert((0, bytes.clone()));
                    *times += 1;
                    if bytes.len() < shortest.len() {
                        *shortest = bytes;
                    }
                }
            });
        }
    });
    let mut found: Vec<_> = found.into_inner().unwrap().into_iter().collect();
    found.sort_by_key(|(_, (times, _))| std::cmp::Reverse(*times));
    println!("{} the same", same.into_inner());
    for (place, (times, bytes)) in found {
        println!("{times} {place}: {}", hex(&bytes));
    }
}

/// `find` with how many random inputs to try says where the two differ, `explain` with an input says how, and `reach` says what they come to.
/// Otherwise it does what `snek parity` or `snek record` asks for.
pub fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    if let [mode, input] = &arguments[..]
        && mode == "explain"
    {
        return explain::explain(input);
    }
    if let [mode, count] = &arguments[..]
        && mode == "find"
    {
        return find(count.parse().expect("a count"));
    }
    if let [mode, count] = &arguments[..]
        && mode == "reach"
    {
        return reach(count.parse().expect("a count"));
    }
    match words::asked().1 {
        Work::Compare(count) => fuzz(count),
        Work::Record => record(),
    }
}
