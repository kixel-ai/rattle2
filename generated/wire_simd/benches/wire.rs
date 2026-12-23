//! The loops of `wire_simd` beside hand-written Rust, for `just simd-bench`.

mod tungstenite;

use std::fmt;
use std::hint::black_box;
use swole::bench;
use wire_simd::{Read, mask, read_varints, scalar_mask, scalar_read_varints};

// ---- Runs of varints

/// How many in 100 take one byte. The rest take 2, 4 or 8.
const SHORT: [u64; 4] = [100, 95, 50, 0];
const COUNT: usize = 1000;

struct Run {
    bytes: Vec<u8>,
    values: Vec<u64>,
}

fn run(short: u64) -> Run {
    let mut state = short + 1;
    let mut next = move || {
        state = state
            .wrapping_mul(0x5851f42d4c957f2d)
            .wrapping_add(0x14057b7ef767814f);
        state >> 33
    };
    let mut bytes = Vec::new();
    for _ in 0..COUNT {
        let form = if next() % 100 < short {
            0
        } else {
            1 + next() % 3
        };
        bytes.push(((form << 6) | (next() % 64)) as u8);
        bytes.extend((1..1 << form).map(|_| next() as u8));
    }
    Run {
        bytes,
        values: vec![0; COUNT],
    }
}

/// As QUIC stacks read one, with a slice for each size.
fn by_hand(mut bytes: &[u8], values: &mut [u64]) -> usize {
    let mut count = 0;
    for value in values {
        let Some(first) = bytes.first() else { break };
        let (read, size) = match first >> 6 {
            0 => (u64::from(*first), 1),
            1 => match bytes.first_chunk() {
                Some(it) => (u64::from(u16::from_be_bytes(*it) & 0x3fff), 2),
                None => break,
            },
            2 => match bytes.first_chunk() {
                Some(it) => (u64::from(u32::from_be_bytes(*it) & 0x3fff_ffff), 4),
                None => break,
            },
            _ => match bytes.first_chunk() {
                Some(it) => (u64::from_be_bytes(*it) & (u64::MAX >> 2), 8),
                None => break,
            },
        };
        *value = read;
        bytes = &bytes[size..];
        count += 1;
    }
    count
}

#[bench(args = SHORT, setup = run)]
fn varints_port(it: &mut Run) -> Read {
    read_varints(&it.bytes, &mut it.values)
}

#[bench(args = SHORT, setup = run)]
fn varints_scalar_port(it: &mut Run) -> Read {
    scalar_read_varints(&it.bytes, &mut it.values)
}

#[bench(args = SHORT, setup = run)]
fn varints_by_hand(it: &mut Run) -> usize {
    by_hand(&it.bytes, &mut it.values)
}

// ---- Masks

/// A packet number, a small message and a full packet.
#[derive(Clone, Copy)]
struct Length(usize);

impl fmt::Display for Length {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}B", self.0)
    }
}

const LENGTHS: [Length; 3] = [Length(4), Length(100), Length(1200)];
const KEY: u32 = 0x37fa213d;

fn payload(length: Length) -> Box<[u8]> {
    (0..length.0).map(|it| it as u8).collect()
}

#[bench(args = LENGTHS, setup = payload)]
fn mask_port(it: &mut Box<[u8]>) {
    mask(it, black_box(KEY));
}

#[bench(args = LENGTHS, setup = payload)]
fn mask_scalar_port(it: &mut Box<[u8]>) {
    scalar_mask(it, black_box(KEY));
}

#[bench(args = LENGTHS, setup = payload)]
fn mask_tungstenite(it: &mut Box<[u8]>) {
    tungstenite::apply_mask_fast32(it, black_box(KEY).to_be_bytes());
}

/// Runs a benchmark this often. swole can't measure a wasm module, so `simd_bench.sh wasm` counts what more runs add.
fn repeat(name: &str, count: u32) {
    fn runs<T, R>(count: u32, mut it: T, run: fn(&mut T) -> R) {
        for _ in 0..count {
            black_box(run(black_box(&mut it)));
        }
    }
    match name {
        "varints_port[100]" => runs(count, run(100), varints_port),
        "varints_port[95]" => runs(count, run(95), varints_port),
        "varints_port[50]" => runs(count, run(50), varints_port),
        "varints_by_hand[100]" => runs(count, run(100), varints_by_hand),
        "varints_by_hand[95]" => runs(count, run(95), varints_by_hand),
        "varints_by_hand[50]" => runs(count, run(50), varints_by_hand),
        "mask_port[1200B]" => runs(count, payload(Length(1200)), mask_port),
        "mask_tungstenite[1200B]" => runs(count, payload(Length(1200)), mask_tungstenite),
        _ => panic!("no such benchmark: {name}"),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match &args[..] {
        [_, name, count] if cfg!(target_family = "wasm") => {
            repeat(name, count.parse().expect("a count"));
        }
        _ => swole::main(),
    }
}
