//! Compares `rattle/kuic_endpoint` with the endpoint and the token cache of the `kuic` that it ports, and with `kuic-sock`'s `demux` and
//! `admission`.
//!
//! Both sides run the same scripts, and every answer has to be the same: whom each datagram goes to, what the endpoint sends, what each
//! connection starts with, and how much is kept.

mod edge;
use kuic::hash;
#[path = "../../../.tmp/kuic_endpoint/scripts/sockets.rs"]
#[allow(unused_labels, reason = "Rattle names goals by them")]
mod sockets;
#[path = "../../words.rs"]
mod words;

use std::collections::HashSet;

use rand::{Rng, RngExt, SeedableRng};
use rand_pcg::Pcg64Mcg;
use words::Work;

type Script = fn(&[u8]) -> u64;

/// What the originals answer, and the port.
const SCRIPTS: [(&str, Script, Script); 4] = [
    (
        "admission_cases",
        sockets::admission_cases,
        port::admission_cases,
    ),
    ("cache_cases", kuic::script::cache_cases, port::cache_cases),
    ("demux_cases", sockets::demux_cases, port::demux_cases),
    (
        "endpoint_cases",
        kuic::script::endpoint_cases,
        port::endpoint_cases,
    ),
];

fn bytes(random: &mut Pcg64Mcg, most: usize) -> Vec<u8> {
    let mut bytes = vec![0; random.random_range(0..most)];
    random.fill_bytes(&mut bytes);
    bytes
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|it| format!("{it:02x}")).collect()
}

/// None if it panics.
fn answer(script: Script, bytes: &[u8]) -> Option<u64> {
    std::panic::catch_unwind(|| script(bytes)).ok()
}

fn differs(real: Script, port: Script, bytes: &[u8]) -> bool {
    let real = answer(real, bytes);
    real.is_none() || real != answer(port, bytes)
}

/// A shorter and plainer input for which the two still differ.
fn shrink(real: Script, port: Script, mut bytes: Vec<u8>) -> Vec<u8> {
    for size in [64, 32, 16, 8, 4, 2, 1] {
        let mut at = 0;
        while at < bytes.len() {
            let end = bytes.len().min(at + size);
            let mut cut = bytes.clone();
            cut.drain(at..end);
            let mut plain = bytes.clone();
            plain[at..end].fill(0);
            if differs(real, port, &cut) {
                bytes = cut;
                continue;
            }
            if plain != bytes && differs(real, port, &plain) {
                bytes = plain;
            }
            at = end;
        }
    }
    bytes
}

/// Prints inputs with the originals' answers, for the tests that can't download those.
fn record() {
    let mut random = Pcg64Mcg::seed_from_u64(9);
    let mut inputs = vec![vec![]];
    inputs.extend((0..200).map(|_| bytes(&mut random, 240)));
    for input in inputs {
        print!("{}", hex(&input));
        for (name, real, port) in SCRIPTS {
            let answer = real(&input);
            assert_eq!(answer, port(&input), "{name} {}", hex(&input));
            print!(" {answer}");
        }
        println!();
    }
}

fn fuzz(count: u64) {
    let threads = 8;
    for (name, real, port) in SCRIPTS {
        let part = |part| {
            let mut random = Pcg64Mcg::seed_from_u64(part);
            let mut answers = HashSet::new();
            for _ in 0..count / threads {
                let input = bytes(&mut random, 400);
                if differs(real, port, &input) {
                    let input = shrink(real, port, input);
                    panic!("{name} differs for {}", hex(&input));
                }
                answers.insert(real(&input));
            }
            answers
        };
        let answers = std::thread::scope(|scope| {
            let parts: Vec<_> = (0..threads)
                .map(|it| scope.spawn(move || part(it)))
                .collect();
            let mut answers = HashSet::new();
            for it in parts {
                answers.extend(it.join().expect("the same answers"));
            }
            answers
        });
        println!(
            "{name}: the same answers to {count} inputs, of which {} differ",
            answers.len()
        );
    }
}

/// `again SCRIPT INPUT` runs one input once more. Otherwise it does what `snek parity` or `snek record` asks for.
pub fn main() {
    let words: Vec<String> = std::env::args().skip(1).collect();
    if let [what, script, input] = &words[..]
        && what == "again"
    {
        let byte = |at| u8::from_str_radix(&input[2 * at..2 * at + 2], 16).expect("hexadecimal");
        let input: Vec<u8> = (0..input.len() / 2).map(byte).collect();
        let (_, real, port) = SCRIPTS
            .into_iter()
            .find(|it| it.0 == script)
            .expect("a script");
        println!("{} {}", real(&input), port(&input));
        return;
    }
    match words::asked().1 {
        Work::Compare(count) => fuzz(count),
        Work::Record => record(),
    }
}
