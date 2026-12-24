//! Runs kuic's own code and the translation of a port on the same random inputs.

use rand::{Rng, RngExt, SeedableRng};
use rand_pcg::Pcg64Mcg;
use words::Work;

#[path = "../../words.rs"]
mod words;

pub type Run = fn(&[u8]) -> u64;

/// Steps that an input picks, which both run.
#[derive(Clone, Copy)]
pub struct Script {
    pub name: &'static str,
    /// What kuic's own code answers.
    pub kuic: Run,
    /// What the translation of the port answers.
    pub port: Run,
    /// How many percent of random inputs have to have an answer of their own. If fewer do, they don't reach enough.
    pub distinct: u64,
}

fn input(random: &mut Pcg64Mcg, most: usize) -> Vec<u8> {
    let mut bytes = vec![0; random.random_range(0..most)];
    random.fill_bytes(&mut bytes);
    bytes
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|it| format!("{it:02x}")).collect()
}

/// Inputs with kuic's answers, for the tests that can't download it.
fn record(scripts: &[Script]) {
    let mut random = Pcg64Mcg::seed_from_u64(9);
    let mut inputs: Vec<Vec<u8>> = vec![vec![], vec![0], vec![0xff]];
    // Each length at first, so that every read ends early somewhere.
    inputs.extend((1..40).map(|length| {
        let mut bytes = vec![0; length];
        random.fill_bytes(&mut bytes);
        bytes
    }));
    inputs.extend((0..400).map(|_| input(&mut random, 120)));
    inputs.extend((0..20).map(|_| input(&mut random, 900)));
    for bytes in inputs {
        let answers: Vec<String> = scripts
            .iter()
            .map(|it| (it.kuic)(&bytes).to_string())
            .collect();
        println!("{} {}", hex(&bytes), answers.join(" "));
    }
}

/// A shorter input that they answer differently.
fn shrink(script: Script, mut bytes: Vec<u8>) -> Vec<u8> {
    let differ = |bytes: &[u8]| (script.kuic)(bytes) != (script.port)(bytes);
    let mut size = bytes.len();
    while size > 0 {
        let mut at = 0;
        while at < bytes.len() {
            let mut less = bytes.clone();
            less.drain(at..bytes.len().min(at + size));
            if differ(&less) {
                bytes = less;
            } else {
                at += size;
            }
        }
        size /= 2;
    }
    bytes
}

fn fuzz(scripts: &[Script], count: u64) {
    let threads = 8;
    std::thread::scope(|scope| {
        for (index, &script) in scripts.iter().enumerate() {
            for part in 0..threads {
                scope.spawn(move || {
                    let mut random = Pcg64Mcg::seed_from_u64(index as u64 * 100 + part);
                    let mut answers = std::collections::HashSet::new();
                    for round in 0..count / threads {
                        let bytes = input(&mut random, 300);
                        let (real, port) = ((script.kuic)(&bytes), (script.port)(&bytes));
                        if real != port {
                            let bytes = shrink(script, bytes);
                            panic!(
                                "{}: kuic and the port differ for {}",
                                script.name,
                                hex(&bytes)
                            );
                        }
                        if round < 1000 {
                            answers.insert(real);
                        }
                    }
                    let rounds = count.min(1000 * threads) / threads;
                    assert!(
                        answers.len() as u64 * 100 > rounds * script.distinct,
                        "{}: {} answers",
                        script.name,
                        answers.len()
                    );
                });
            }
        }
    });
    println!("{count} inputs of each kind: kuic and the port agree");
}

/// Does what `snek parity` or `snek record` asks for, with the scripts of the crate that it names.
pub fn run(crates: &[(&str, &[Script])]) {
    let (name, work) = words::asked();
    let found = crates.iter().find(|it| it.0 == name);
    let (_, scripts) = found.unwrap_or_else(|| panic!("this has no scripts of {name}"));
    match work {
        Work::Compare(count) => fuzz(scripts, count),
        Work::Record => record(scripts),
    }
}
