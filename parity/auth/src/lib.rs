mod inputs;
#[path = "../../words.rs"]
mod words;

use std::collections::BTreeSet;
use std::sync::atomic::{AtomicU64, Ordering};

use rand::{RngExt, SeedableRng};
use rand_pcg::Pcg64Mcg;
use words::Work;

pub type Real = fn(&[u8]) -> String;
pub type Port = fn(&[u8]) -> port::Answer;

/// moq-auth's answers, and those of the port's translation.
pub const TARGETS: [(&str, Real, Port); 5] = [
    ("claims", moq_auth::cases::claims, port::claims),
    ("text", moq_auth::cases::text, port::text),
    ("grant", moq_auth::cases::grant, port::grant),
    ("wire", moq_auth::cases::wire, port::wire),
    ("lease", moq_auth::leases::lease, port::lease),
];

/// Compares that many random inputs of each kind, after all short ones and moq-auth's own. Or records inputs, and what the real
/// crate answers, for the tests that can't download it.
pub fn run() {
    match words::asked().1 {
        Work::Record => record(),
        Work::Compare(count) => {
            exhaustive();
            fuzz(count as usize);
        }
    }
}

fn target(name: &str) -> (Real, Port) {
    let (_, real, port) = TARGETS.iter().find(|it| it.0 == name).expect("a target");
    (*real, *port)
}

fn compare(name: &str, input: &str) -> String {
    let (real, port) = target(name);
    let answer = real(input.as_bytes());
    let ours = port(input.as_bytes());
    let ours = String::from_utf8_lossy(ours.bytes());
    assert_eq!(
        answer, ours,
        "{name} of {input:?}: moq-auth's answer, and ours"
    );
    answer
}

const THREADS: usize = 8;

/// Compares what each index gives, and prints how many answers had each of these texts, or a corpus could be all errors.
fn all(
    name: &str,
    what: &str,
    count: usize,
    words: &[&str],
    input: impl Fn(usize) -> String + Sync,
) {
    let seen: Vec<AtomicU64> = words.iter().map(|_| AtomicU64::new(0)).collect();
    std::thread::scope(|scope| {
        for thread in 0..THREADS {
            let (seen, input) = (&seen, &input);
            scope.spawn(move || {
                for index in (thread..count).step_by(THREADS) {
                    let answer = compare(name, &input(index));
                    for (word, seen) in words.iter().zip(seen) {
                        seen.fetch_add(u64::from(answer.contains(word)), Ordering::Relaxed);
                    }
                }
            });
        }
    });
    let seen: Vec<_> = words.iter().zip(&seen).collect();
    println!("{name}: the same answers to {count} {what}, of them {seen:?}");
}

const DECIDED: [&str; 3] = ["allows yes", "publish [", "does not overlap"];

fn exhaustive() {
    let texts = inputs::every(r"a./\*", 7);
    all(
        "text",
        "texts of `a./\\*`",
        texts.len(),
        &["=root", "=signable", "=pattern"],
        |it| texts[it].clone(),
    );

    // Each root, prefix and path.
    let short = inputs::every(r"ab/\", 3);
    let size = short.len();
    all(
        "claims",
        "tokens and paths of `ab/\\`",
        size.pow(3),
        &DECIDED,
        |it| {
            inputs::authorize(
                &short[it / size / size],
                &short[it / size % size],
                &short[it % size],
            )
        },
    );

    // Each two roots with each two prefixes, whose roles take turns.
    let short = inputs::every(r"a/\", 2);
    let size = short.len();
    all(
        "claims",
        "scopes and tokens of `a/\\`",
        2 * size.pow(4),
        &DECIDED,
        |it| {
            let (role, it) = (it % 2, it / 2);
            let part = |place: u32| &*short[it / size.pow(place) % size];
            let (granted, asked) = (format!("{},", part(0)), format!("{},", part(1)));
            let roles = |list: &str, role: usize| {
                if role == 0 {
                    [list.to_string(), String::new()]
                } else {
                    [String::new(), list.to_string()]
                }
            };
            let (granted, asked) = (roles(&granted, 0), roles(&asked, role));
            inputs::delegate(
                [part(2), &granted[0], &granted[1]],
                [part(3), &asked[0], &asked[1]],
                part(3),
            )
        },
    );

    // Each two sets of up to two prefixes.
    let sets = inputs::sets(&inputs::every("ab/", 3));
    let sets: Vec<_> = sets
        .into_iter()
        .filter(|it| {
            !it.contains("//") && !it.contains("/,") && !it.contains(",/") && !it.starts_with('/')
        })
        .collect();
    let size = sets.len();
    all("claims", "pairs of sets", size * size, &DECIDED, |it| {
        let (one, other) = (&sets[it / size], &sets[it % size]);
        inputs::delegate(["", one, other], ["", other, one], "a")
    });

    let tree = inputs::tree();
    all(
        "claims",
        "of moq-auth's own tree",
        tree.len(),
        &DECIDED,
        |it| tree[it].clone(),
    );
    let corpus = inputs::corpus();
    for (name, input) in &corpus {
        compare(name, input);
    }
    println!("the same answers to {} of moq-auth's corpus", corpus.len());
    let limits = inputs::limits();
    let refused = limits.iter().map(|(name, input)| compare(name, input));
    let refused = refused.filter(|it| it.contains("more than 1024 prefixes"));
    println!(
        "the same answers to {} lists about the limit, of them {} refused",
        limits.len(),
        refused.count()
    );
}

fn fuzz(count: usize) {
    for (index, (name, ..)) in TARGETS.iter().enumerate() {
        let words: &[&str] = match *name {
            "claims" => &DECIDED,
            "text" => &["=root", "=tier", "=token", "=detail", "=link", "=pattern"],
            "grant" => &[
                "=valid",
                "metadata",
                "mount",
                "expired",
                "never expires",
                "once a second",
            ],
            "wire" => &[
                "publish",
                "legacy prefix",
                "mixes",
                "peer` is false",
                "bps",
                "wall none",
            ],
            _ => &[
                "due expired",
                "due revalidate",
                "due nothing",
                "delay",
                "closed forbidden 0 plan",
                "epoch 2",
            ],
        };
        all(name, "random inputs", count, words, |it| {
            let mut random = Pcg64Mcg::seed_from_u64((it * TARGETS.len() + index) as u64);
            inputs::random(name, &mut random)
        });
    }
}

fn record() {
    let mut random = Pcg64Mcg::seed_from_u64(30);
    let mut inputs: BTreeSet<(&str, String)> = inputs::corpus().into_iter().collect();
    inputs.extend(
        inputs::every(r"a/\*", 3)
            .into_iter()
            .filter(|it| !it.is_empty())
            .map(|it| ("text", it)),
    );
    let tree = inputs::tree();
    inputs.extend((0..300).map(|_| ("claims", tree[random.random_range(0..tree.len())].clone())));
    let short = inputs::every(r"a/\", 3);
    for _ in 0..300 {
        let mut one = || &*short[random.random_range(0..short.len())];
        inputs.insert(("claims", inputs::authorize(one(), one(), one())));
    }
    for (name, ..) in TARGETS {
        for _ in 0..300 {
            let input = inputs::random(name, &mut random);
            // The interpreter is slow.
            if input.len() < 400 {
                inputs.insert((name, input));
            }
        }
    }
    let limits = inputs::limits();
    inputs.extend(limits.iter().cloned());
    // A line of the cases can't be empty.
    inputs.retain(|it| !it.1.is_empty());
    for (name, input) in inputs {
        // `record/choose.py` leaves out none of these.
        let is_limit = limits.contains(&(name, input.clone()));
        let keep = if is_limit { " keep" } else { "" };
        let hex: String = input.bytes().map(|it| format!("{it:02x}")).collect();
        let hash = target(name).0(input.as_bytes())
            .bytes()
            .fold(1_u64, |hash, it| {
                hash.wrapping_mul(31).wrapping_add(u64::from(it))
            });
        println!("{name}_cases {hex} {hash}{keep}");
    }
}
