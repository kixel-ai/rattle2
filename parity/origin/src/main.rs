//! Compares moq-net's origin, its front by which a broadcast is served, and its resume by which a reader goes from one route to the next,
//! with our translation of the port, on random scripts and in moq's own tests, or records what moq's do. `parity/words.rs` has what it is
//! told. `moq-net/real.rs`, `origin.rs` and `resume.rs` make up scripts and do their steps with moq's own code, and the other files there
//! run the port beside that.

use std::any::Any;
use std::collections::BTreeMap;
use std::process::{Command, Stdio};

use moq_net::parity::{front, origin, resume};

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

/// What moq does by a script. If asked, the port runs beside it, and stops the program at the first answer that differs.
type Real = fn(&[u8], bool) -> String;

/// How to make up a script from random numbers below a given one.
type Script = fn(&mut dyn FnMut(u64) -> u64) -> Vec<u8>;

/// What a panic says, if that is text.
fn said(panic: &(dyn Any + Send)) -> String {
    let text = panic.downcast_ref::<String>().map(String::as_str);
    let text = text.or_else(|| panic.downcast_ref::<&str>().copied());
    text.unwrap_or("a panic").to_string()
}

/// What moq answers, or where the two differ. Any panic of the port beside moq counts as one, whatever it says.
fn agreed(script: &[u8], real: Real) -> Result<String, String> {
    let beside = std::panic::catch_unwind(|| real(script, true));
    let (answer, why) = match beside {
        Ok(answer) => (answer, None),
        // By itself, moq still answers.
        Err(it) => (real(script, false), Some(said(&*it))),
    };
    let ours = port::answer(script);
    let ours = std::str::from_utf8(ours.bytes()).expect("text");
    if answer == ours && why.is_none() {
        return Ok(answer);
    }
    let why = why.unwrap_or_default();
    let lines = answer.lines().zip(ours.lines());
    let same = lines.take_while(|(one, two)| one == two).count();
    let step = |text: &str| text.lines().nth(same).unwrap_or("nothing").to_string();
    let before: Vec<_> = answer.lines().take(same).collect();
    let before = before.join("\n");
    let (theirs, ours) = (step(&answer), step(ours));
    Err(format!("{why}\n{before}\nmoq:  {theirs}\nours: {ours}"))
}

/// The shortest script that we find by leaving out bytes on which they still differ.
fn shrunk(mut script: Vec<u8>, real: Real) -> Vec<u8> {
    std::panic::set_hook(Box::new(|_| {}));
    let mut size = script.len() / 2;
    while size > 0 {
        let mut at = 1;
        while at + size <= script.len() {
            let mut less = script.clone();
            less.drain(at..at + size);
            // What is left may be no script at all, which moq by itself panics on.
            match std::panic::catch_unwind(|| agreed(&less, real)) {
                Ok(Err(_)) => script = less,
                Ok(Ok(_)) | Err(_) => at += size,
            }
        }
        size /= 2;
    }
    let _ = std::panic::take_hook();
    script
}

fn compare(name: &str, count: u64, random: &mut Random, (script, real): (Script, Real)) {
    // What it did, to see that the scripts lead somewhere.
    let mut words = BTreeMap::<String, u64>::new();
    for _ in 0..count {
        let script = script(&mut |end| random.below(end));
        let Ok(answer) = agreed(&script, real) else {
            let script = shrunk(script, real);
            let why = agreed(&script, real).expect_err("they differ");
            panic!("{}\n{why}", hexadecimal(&script));
        };
        for word in answer
            .split_whitespace()
            .filter(|it| it.parse::<u64>().is_err())
        {
            *words.entry(word.to_string()).or_default() += 1;
        }
    }
    println!("{count} scripts of {name} agree: {words:?}");
}

fn hexadecimal(script: &[u8]) -> String {
    script.iter().map(|it| format!("{it:02x}")).collect()
}

fn main() {
    let front: (Script, Real) = (front::script, front::real);
    let origin: (Script, Real) = (origin::script, origin::real);
    let resume: (Script, Real) = (resume::script, resume::real);
    let (_, work) = words::asked();
    match work {
        Work::Compare(count) => {
            std::thread::scope(|scope| {
                scope.spawn(|| compare("fronts", count, &mut Random(count), front));
                scope.spawn(|| compare("origins", count, &mut Random(count + 1), origin));
                scope.spawn(|| compare("resumes", count, &mut Random(count + 2), resume));
            });
            tests();
        }
        Work::Record => {
            for (script, real) in [front, origin, resume] {
                let mut random = Random(1500);
                for _ in 0..1500 {
                    let script = script(&mut |end| random.below(end));
                    println!(
                        "script_cases {} {}",
                        hexadecimal(&script),
                        hash(&real(&script, false))
                    );
                }
            }
        }
    }
}
