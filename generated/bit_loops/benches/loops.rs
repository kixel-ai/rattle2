//! One permutation of all byte values, with both short and cross-byte codes.
use bit_loops::{prefixes, residuals};
use std::hint::black_box;
use swole::bench;

fn input() -> [u8; 256] {
    let bytes = std::array::from_fn(|i| (i * 73 + 19) as u8);
    for f in [prefixes, decode] {
        assert_eq!(f(&bytes), 0xff88_b603_28c2_909a);
    }
    for f in [residuals, predict] {
        assert_eq!(f(&bytes), 0x3861_8610_430c_3086);
    }
    bytes
}

fn decode(bytes: &[u8]) -> u64 {
    let mut bits = bytes
        .iter()
        .flat_map(|byte| (0..8).rev().map(move |i| (byte >> i) & 1));
    let mut sum = 0u64;
    loop {
        let mut zeros = 0;
        loop {
            match bits.next() {
                None => return sum,
                Some(1) => break,
                Some(_) => {}
            }
            zeros += 1;
            if zeros == 64 {
                return sum;
            }
        }
        let mut word = 1;
        for _ in 0..zeros {
            let Some(bit) = bits.next() else { return sum };
            word = (word << 1) | u64::from(bit);
        }
        sum = sum.rotate_left(5) ^ word;
    }
}

fn predict(bytes: &[u8]) -> u64 {
    bytes.windows(3).fold(0u64, |sum, w| {
        let mean = (u64::from(w[0]) + u64::from(w[2])) / 2;
        sum.rotate_left(5) ^ mean.abs_diff(u64::from(w[1]))
    })
}

#[bench(setup = input)]
fn prefixes_port(bytes: &mut [u8; 256]) -> u64 {
    prefixes(black_box(bytes))
}

#[bench(setup = input)]
fn prefixes_rust(bytes: &mut [u8; 256]) -> u64 {
    decode(black_box(bytes))
}

#[bench(setup = input)]
fn residuals_port(bytes: &mut [u8; 256]) -> u64 {
    residuals(black_box(bytes))
}

#[bench(setup = input)]
fn residuals_rust(bytes: &mut [u8; 256]) -> u64 {
    predict(black_box(bytes))
}

fn main() {
    swole::main();
}
