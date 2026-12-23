//! Compares `rattle/kuic_base` and `rattle/kuic_buffer` with the files of `kuic` that they port.

mod api;
#[allow(unused_labels, reason = "Rattle names goals by them")]
#[path = "../../../rattle/kuic_buffer/src/script.rt"]
mod buffer_script;
mod buffers;
#[allow(dead_code, reason = "kuic uses all of it")]
#[path = "../../../.tmp/kuic/coding.rs"]
mod coding;
#[allow(dead_code, reason = "the same")]
#[path = "../../../.tmp/kuic/range_set/mod.rs"]
mod range_set;
#[allow(unused_labels, reason = "Rattle names goals by them")]
#[path = "../../../rattle/kuic_base/src/script.rt"]
mod script;
#[path = "../../../.tmp/kuic/varint.rs"]
mod varint;

use rand::{Rng, RngExt, SeedableRng};
use rand_pcg::Pcg64Mcg;

// kuic's files name it so.
pub(crate) use varint::VarInt;

type Run = fn(&[u8]) -> u64;

/// What kuic's own code answers, and what the translation of the port does.
const BASE: &[(&str, Run, Run)] = &[
    ("sets", script::sets_cases, kuic_base::sets_cases),
    ("varint", script::varint_cases, kuic_base::varint_cases),
    ("codec", script::codec_cases, kuic_base::codec_cases),
];
const BUFFER: &[(&str, Run, Run)] = &[
    (
        "assembler",
        buffer_script::assembler_cases,
        kuic_buffer::assembler_cases,
    ),
    (
        "send_buffer",
        buffer_script::send_buffer_cases,
        kuic_buffer::send_buffer_cases,
    ),
];

fn input(random: &mut Pcg64Mcg, most: usize) -> Vec<u8> {
    let mut bytes = vec![0; random.random_range(0..most)];
    random.fill_bytes(&mut bytes);
    bytes
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|it| format!("{it:02x}")).collect()
}

/// Inputs with kuic's answers, for the tests that can't download it.
fn record(scripts: &[(&str, Run, Run)]) {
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
            .map(|(_, real, _)| real(&bytes).to_string())
            .collect();
        println!("{} {}", hex(&bytes), answers.join(" "));
    }
}

fn fuzz(scripts: &[(&'static str, Run, Run)], count: u64) {
    let threads = 8;
    std::thread::scope(|scope| {
        for (index, (name, real, port)) in scripts.iter().copied().enumerate() {
            for part in 0..threads {
                scope.spawn(move || {
                    let mut random = Pcg64Mcg::seed_from_u64(index as u64 * 100 + part);
                    let mut answers = std::collections::HashSet::new();
                    for round in 0..count / threads {
                        let bytes = input(&mut random, 300);
                        let (real, port) = (real(&bytes), port(&bytes));
                        assert_eq!(real, port, "{name} {}", hex(&bytes));
                        if round < 1000 {
                            answers.insert(real);
                        }
                    }
                    assert!(answers.len() as u64 * 10 > count.min(1000 * threads) / threads * 9);
                });
            }
        }
    });
    println!("{count} inputs of each kind: kuic and the port agree");
}

/// `base` or `buffer`, and then a number to compare that many random inputs of each kind, or `record` to print its `moq.txt`.
fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let [name, work] = &arguments[..] else {
        panic!("two arguments: `base` or `buffer`, and a count or `record`");
    };
    let scripts = match name.as_str() {
        "base" => BASE,
        "buffer" => BUFFER,
        _ => panic!("no scripts for {name}"),
    };
    match work.as_str() {
        "record" => record(scripts),
        count => fuzz(scripts, count.parse().expect("a count, or `record`")),
    }
}
