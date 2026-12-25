//! Compares `rattle/kuic_connection` with the `kuic::connection` that `rattle/kuic_conn` ports.
//!
//! Both sides run the same script, with the same calls, datagrams and times, and every answer has to be the same: what they send and to
//! whom, when they want to be called again, what they tell, and their counters. Where the port differs on purpose, `kuic` notes the cause
//! by name, and a run may differ from there on, but nowhere else.
//!
//! The scripts have a network of their own, which the interpreter runs too. Half of the runs here go over `kuic::sim::Link` instead.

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
use kuic::links;

use std::collections::{BTreeMap, HashSet, btree_map::Entry};

use rand::{Rng, RngExt, SeedableRng};
use rand_pcg::Pcg64Mcg;
use words::Work;

fn bytes(random: &mut Pcg64Mcg, most: usize) -> Vec<u8> {
    let mut bytes = vec![0; random.random_range(0..most)];
    random.fill_bytes(&mut bytes);
    bytes
}

/// What a script runs with.
struct Input {
    /// The seed of `kuic`'s simulated links, or none for the network of the scripts.
    links: Option<u64>,
    bytes: Vec<u8>,
}

impl Input {
    fn draw(random: &mut Pcg64Mcg, most: usize) -> Input {
        let links = random.random_bool(0.5).then(|| random.random());
        Input {
            links,
            bytes: bytes(random, most),
        }
    }

    /// As it's printed.
    fn parse(text: &str) -> Input {
        let (links, hex) = match text.split_once(':') {
            Some((seed, hex)) => (Some(seed.parse().expect("a seed")), hex),
            None => (None, text),
        };
        let byte = |at| u8::from_str_radix(&hex[2 * at..2 * at + 2], 16).expect("hexadecimal");
        Input {
            links,
            bytes: (0..hex.len() / 2).map(byte).collect(),
        }
    }

    fn run(&self, script: impl Fn(&[u8]) -> u64) -> u64 {
        links::set(self.links);
        let answer = script(&self.bytes);
        links::set(None);
        answer
    }
}

impl std::fmt::Display for Input {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if let Some(seed) = self.links {
            write!(f, "{seed}:")?;
        }
        self.bytes.iter().try_for_each(|it| write!(f, "{it:02x}"))
    }
}

/// How a run went.
enum Verdict {
    /// Every answer was the same, of which this is the sum.
    Same(u64),
    /// They were the same until `kuic` came to this.
    Stops(&'static str),
    Differs,
}

fn judge(input: &Input) -> Verdict {
    let answer = input.run(kuic::script::pair_cases);
    let ours = match input.links {
        Some(_) => input.run(script::pair_cases),
        // The scripts as the port has them too.
        None => port::pair_cases(&input.bytes),
    };
    if answer == ours {
        return Verdict::Same(answer);
    }
    let run = explain::Both::run(input);
    match run.cause() {
        Some(cause) => Verdict::Stops(cause),
        None => Verdict::Differs,
    }
}

/// How the inputs start that take Rattle's interpreter more steps than it allows. It reads PADDING a byte at a time, of which this one
/// has much, in the probes of two paths.
const TOO_LONG: [&str; 1] = ["ee6bec1b5e16ec493684e7b7614459668cc0f4641fcc1075"];

/// Inputs with kuic's answers, for the tests that can't download it. Those that stop have no answer to compare.
fn record() {
    let mut random = Pcg64Mcg::seed_from_u64(9);
    let mut inputs: Vec<Vec<u8>> = vec![vec![]];
    inputs.extend((0..160).map(|_| bytes(&mut random, 120)));
    for bytes in inputs {
        let input = Input { links: None, bytes };
        let text = input.to_string();
        if TOO_LONG.iter().any(|it| text.starts_with(it)) {
            continue;
        }
        match judge(&input) {
            Verdict::Same(answer) => println!("pair_cases {input} {answer}"),
            Verdict::Stops(_) => {}
            Verdict::Differs => panic!("kuic and the port differ for {input}"),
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
                        let input = Input::draw(&mut random, 300);
                        match judge(&input) {
                            Verdict::Same(answer) => {
                                answers.insert(answer);
                            }
                            Verdict::Stops(cause) => *stops.entry(cause).or_default() += 1,
                            Verdict::Differs => {
                                panic!("kuic and the port differ for {input}")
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
        let kinds = explain::Both::run(&Input::draw(&mut random, 300)).kinds();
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
    let found = std::sync::Mutex::new(BTreeMap::<String, (u64, Input)>::new());
    let same = std::sync::atomic::AtomicU64::new(0);
    // Other inputs than last time.
    let seed: u64 = std::env::var("SEED").map_or(0, |it| it.parse().expect("a number"));
    std::thread::scope(|scope| {
        for part in 0..8 {
            let (found, same) = (&found, &same);
            scope.spawn(move || {
                let mut random = Pcg64Mcg::seed_from_u64(1000 + 8 * seed + part);
                for _ in 0..count / 8 {
                    let input = Input::draw(&mut random, 150);
                    let run = std::panic::catch_unwind(|| judge(&input));
                    let place = match run {
                        Ok(Verdict::Same(_)) => {
                            same.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                            continue;
                        }
                        Ok(Verdict::Stops(cause)) => format!("stops: {cause}"),
                        Ok(Verdict::Differs) => explain::Both::run(&input).place(),
                        Err(_) => "panics".into(),
                    };
                    let mut found = found.lock().unwrap();
                    match found.entry(place) {
                        Entry::Vacant(place) => {
                            place.insert((1, input));
                        }
                        Entry::Occupied(mut place) => {
                            let (times, shortest) = place.get_mut();
                            *times += 1;
                            if input.bytes.len() < shortest.bytes.len() {
                                *shortest = input;
                            }
                        }
                    }
                }
            });
        }
    });
    let mut found: Vec<_> = found.into_inner().unwrap().into_iter().collect();
    found.sort_by_key(|(_, (times, _))| std::cmp::Reverse(*times));
    println!("{} the same", same.into_inner());
    for (place, (times, input)) in found {
        println!("{times} {place}: {input}");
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
