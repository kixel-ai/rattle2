//! `core`'s low-level helpers through mir2rs beside hand-written Rust, for `just simd-bench`.

use kernels::{amplitudes, decibels, find, find_by_byte};
use std::fmt;
use std::hint::black_box;
use swole::bench;

#[derive(Clone, Copy)]
struct Length(usize);

impl fmt::Display for Length {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}B", self.0)
    }
}

// ---- Start codes

/// A parameter set, a small frame and a large one.
const UNITS: [Length; 3] = [Length(24), Length(1200), Length(30_000)];

/// A unit of H.264 as an encoder writes it, so any bytes but `0 0 0` to `0 0 3`, up to the next start code.
fn unit(length: Length) -> Box<[u8]> {
    let mut state = 1u64;
    let mut bytes: Vec<u8> = (0..length.0 - 3)
        .map(|_| {
            state = state
                .wrapping_mul(0x5851f42d4c957f2d)
                .wrapping_add(0x14057b7ef767814f);
            (state >> 33) as u8
        })
        .collect();
    for at in 2..bytes.len() {
        if bytes[at - 2..at] == [0, 0] && bytes[at] <= 3 {
            bytes[at] = 4;
        }
    }
    // Or the code would begin a place early.
    *bytes.last_mut().expect("a byte") = 0x80;
    bytes.extend([0, 0, 1]);
    bytes.into()
}

#[bench(args = UNITS, setup = unit)]
fn code_simd(it: &mut Box<[u8]>) -> Option<usize> {
    find(it)
}

#[bench(args = UNITS, setup = unit)]
fn code_find_byte(it: &mut Box<[u8]>) -> Option<usize> {
    find_by_byte(it)
}

/// What `moq_mux_core` does.
#[bench(args = UNITS, setup = unit)]
fn code_loop(it: &mut Box<[u8]>) -> Option<usize> {
    moq_mux_core::find_start_code(it).map(|it| it.at())
}

/// What moq does. It picks AVX2 as it runs.
#[bench(args = UNITS, setup = unit)]
fn code_memchr(it: &mut Box<[u8]>) -> Option<usize> {
    memchr::memmem::find(it, &[0, 0, 1])
}

/// Bytes that an attacker would pick against a search for each 1.
fn ones(length: Length) -> Box<[u8]> {
    vec![1; length.0].into()
}

#[bench(args = UNITS, setup = ones)]
fn ones_simd(it: &mut Box<[u8]>) -> Option<usize> {
    find(it)
}

#[bench(args = UNITS, setup = ones)]
fn ones_find_byte(it: &mut Box<[u8]>) -> Option<usize> {
    find_by_byte(it)
}

#[bench(args = UNITS, setup = ones)]
fn ones_loop(it: &mut Box<[u8]>) -> Option<usize> {
    moq_mux_core::find_start_code(it).map(|it| it.at())
}

#[bench(args = UNITS, setup = ones)]
fn ones_memchr(it: &mut Box<[u8]>) -> Option<usize> {
    memchr::memmem::find(it, &[0, 0, 1])
}

// ---- Levels

/// 10 ms of sound at 48 kHz.
const FRAMES: usize = 480;

fn peaks() -> Vec<f32> {
    (0..FRAMES).map(|it| (it as f32 * 0.1).sin().abs()).collect()
}

fn levels() -> Vec<f32> {
    (0..FRAMES).map(|it| it as f32 * -0.1).collect()
}

#[bench(setup = peaks)]
fn decibels_faithful(it: &mut Vec<f32>) {
    decibels(it);
}

/// As moq-audio's compressor does.
#[bench(setup = peaks)]
fn decibels_std(it: &mut Vec<f32>) {
    for it in black_box(it) {
        *it = 20.0 * it.max(1e-9).log10();
    }
}

#[bench(setup = levels)]
fn amplitudes_faithful(it: &mut Vec<f32>) {
    amplitudes(it);
}

#[bench(setup = levels)]
fn amplitudes_std(it: &mut Vec<f32>) {
    for it in black_box(it) {
        *it = 10f32.powf(*it / 20.0);
    }
}

fn main() {
    swole::main();
}
