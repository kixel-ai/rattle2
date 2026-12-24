//! Finds the shortest input on which the two differ, and what they first answer differently.

use crate::{edge, script};

type Run = fn(&[u8]) -> u64;

fn answers(
    run: Run,
    log: &'static std::thread::LocalKey<std::cell::RefCell<Option<Vec<u64>>>>,
    bytes: &[u8],
) -> Vec<u64> {
    log.replace(Some(Vec::new()));
    run(bytes);
    log.take().unwrap()
}

fn both(name: &str, bytes: &[u8]) -> (Vec<u64>, Vec<u64>) {
    let (kuic, port): (Run, Run) = match name {
        "pair" => (kuic::script::pair_cases, script::pair_cases),
        "wire" => (kuic::script::wire_cases, script::wire_cases),
        _ => panic!("`pair` or `wire`, not {name}"),
    };
    (
        answers(kuic, &kuic::edge::LOG, bytes),
        answers(port, &edge::LOG, bytes),
    )
}

fn differ(name: &str, bytes: &[u8]) -> bool {
    let (kuic, port) = both(name, bytes);
    kuic != port
}

pub(crate) fn explain(name: &str, hex: &str) {
    let mut bytes: Vec<u8> = (0..hex.len() / 2)
        .map(|it| u8::from_str_radix(&hex[2 * it..2 * it + 2], 16).expect("hexadecimal"))
        .collect();
    let step = if name == "pair" { 3 } else { 4 };
    assert!(differ(name, &bytes), "the two agree");
    loop {
        let before = bytes.clone();
        // Without some of the steps, and then with lower numbers.
        for count in [32, 8, 2, 1] {
            let mut at = 8;
            while at + step * count <= bytes.len() {
                let mut fewer = bytes.clone();
                fewer.drain(at..at + step * count);
                if differ(name, &fewer) {
                    bytes = fewer;
                } else {
                    at += step;
                }
            }
        }
        for at in 0..bytes.len() {
            for lower in [0, bytes[at] / 2, bytes[at].saturating_sub(1)] {
                let mut simpler = bytes.clone();
                simpler[at] = lower;
                if lower < bytes[at] && differ(name, &simpler) {
                    bytes = simpler;
                    break;
                }
            }
        }
        if bytes == before {
            break;
        }
    }
    println!("setup {:?}", &bytes[..8]);
    for step in bytes[8..].chunks(step) {
        println!("step {step:?}");
    }
    let (kuic, port) = both(name, &bytes);
    let at = kuic.iter().zip(&port).position(|(a, b)| a != b);
    let at = at.unwrap_or(kuic.len().min(port.len()));
    let from = at.saturating_sub(24);
    println!("the same {:?}", &kuic[from..at]);
    println!("kuic {:?}", &kuic[at..kuic.len().min(at + 24)]);
    println!("port {:?}", &port[at..port.len().min(at + 24)]);
}
