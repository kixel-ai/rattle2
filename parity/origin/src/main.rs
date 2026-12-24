//! Compares moq-net's front, by which a broadcast is served, with our translation of the port, on random scripts and in moq's own tests,
//! or records what moq's does. `parity/words.rs` has what it is told, `moq-net/real.rs` makes up scripts and does their steps with moq's
//! own front, and `moq-net/lockstep.rs` runs the port beside that.

use std::collections::BTreeMap;
use std::process::{Command, Stdio};

use moq_net::parity::{real, script};

#[path = "../../words.rs"]
mod words;

use words::Work;

/// SplitMix64.
struct Random(u64);

impl Random {
    fn below(&mut self, end: u64) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut it = self.0;
        it = (it ^ (it >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        it = (it ^ (it >> 27)).wrapping_mul(0x94d049bb133111eb);
        (it ^ (it >> 31)) % end
    }
}

/// `moq_origin`'s hash of an answer.
fn hash(text: &str) -> u64 {
    text.bytes().fold(1, |hash: u64, it| {
        hash.wrapping_mul(31).wrapping_add(it.into())
    })
}

/// moq's own tests of its front and of what runs on it, each with the port beside.
fn tests() {
    let mut command = Command::new("cargo");
    command.current_dir(".tmp/origin/moq");
    command.args([
        "test",
        "--lib",
        "--package",
        "moq-net",
        "--features",
        "async",
        "--",
        "model::",
    ]);
    let ran = command.stderr(Stdio::inherit()).output().expect("cargo");
    let text = String::from_utf8_lossy(&ran.stdout);
    let passed = text
        .split(" passed")
        .next()
        .and_then(|it| it.rsplit(' ').next());
    let passed: Option<u64> = passed.and_then(|it| it.parse().ok());
    let is_good = ran.status.success() && passed.is_some_and(|it| it > 0);
    assert!(is_good, "{text}\nmoq-net fails, or has no such test");
    println!("{} of moq-net's own tests pass", passed.unwrap_or_default());
}

fn main() {
    let (_, work) = words::asked();
    let (count, is_record) = match work {
        Work::Compare(count) => (count, false),
        Work::Record => (1500, true),
    };
    let mut random = Random(count);
    // What the front did, to see that the scripts lead somewhere.
    let mut words = BTreeMap::<String, u64>::new();
    for _ in 0..count {
        let script = script(&mut |end| random.below(end));
        let hexadecimal: String = script.iter().map(|it| format!("{it:02x}")).collect();
        if is_record {
            println!("{hexadecimal} {}", hash(&real(&script, false)));
            continue;
        }
        let answer = std::panic::catch_unwind(|| real(&script, true));
        let Ok(answer) = answer else {
            panic!("{hexadecimal}")
        };
        for word in answer
            .split_whitespace()
            .filter(|it| it.parse::<u64>().is_err())
        {
            *words.entry(word.to_string()).or_default() += 1;
        }
        let ours = port::front(&script);
        let ours = std::str::from_utf8(ours.bytes()).expect("text");
        if answer != ours {
            let same = answer
                .lines()
                .zip(ours.lines())
                .take_while(|(one, two)| one == two)
                .count();
            let step = |text: &str| text.lines().nth(same).unwrap_or("nothing").to_string();
            let before: Vec<_> = answer.lines().take(same).collect();
            panic!(
                "{hexadecimal}\n{}\nmoq:  {}\nours: {}",
                before.join("\n"),
                step(&answer),
                step(ours)
            );
        }
    }
    if !is_record {
        println!("{count} scripts agree: {words:?}");
        tests();
    }
}
