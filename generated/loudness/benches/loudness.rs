//! The loops of `loudness` beside hand-written Rust, for `just simd-bench`.

use loudness::{amplitudes, decibels};
use std::hint::black_box;
use swole::bench;

/// 10 ms of sound at 48 kHz.
const FRAMES: usize = 480;

fn peaks() -> Box<[f32]> {
    (0..FRAMES)
        .map(|it| (it as f32 * 0.1).sin().abs())
        .collect()
}

fn levels() -> Box<[f32]> {
    (0..FRAMES).map(|it| it as f32 * -0.1).collect()
}

#[bench(setup = peaks)]
fn decibels_faithful(it: &mut Box<[f32]>) {
    decibels(it);
}

/// As moq-audio's compressor does.
#[bench(setup = peaks)]
fn decibels_std(it: &mut Box<[f32]>) {
    for it in black_box(it) {
        *it = 20.0 * it.max(1e-9).log10();
    }
}

#[bench(setup = levels)]
fn amplitudes_faithful(it: &mut Box<[f32]>) {
    amplitudes(it);
}

#[bench(setup = levels)]
fn amplitudes_std(it: &mut Box<[f32]>) {
    for it in black_box(it) {
        *it = 10f32.powf(*it / 20.0);
    }
}

fn main() {
    swole::main();
}
