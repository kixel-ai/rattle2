//! The kernels over the 16 blocks of a macroblock, beside kodecs-h264's, for `just simd-bench`.

mod kodecs;
/// The Rust that both of ours were ported from, which kodecs-h264 has since replaced.
#[path = "../tests/kodecs/mod.rs"]
#[rustfmt::skip]
mod scalar;

/// Where `kernels.rs` looks for its tables.
mod decode {
    pub mod tables {
        pub use crate::scalar::{NORM_CLASS, ZIGZAG};
    }
}

use h264_transform::{Coefficients, Qp};
use kodecs::kernels::{Block, Kernels, Quant};
use std::hint::black_box;
use swole::bench;

const STRIDE: usize = 64;
const QP: u8 = 28;

/// Where each strip of four blocks starts.
fn strips() -> impl Iterator<Item = usize> {
    (0..16).step_by(4).map(|it| it * STRIDE)
}

struct Planes {
    src: Vec<u8>,
    pred: Vec<u8>,
}

/// Where each block starts.
fn blocks() -> impl Iterator<Item = usize> {
    (0..16).map(|it| it / 4 * 4 * STRIDE + it % 4 * 4)
}

/// A ramp with noise, and a prediction that is a few off.
fn planes() -> Planes {
    let mut state = 1u64;
    let mut noise = move |end: u64| {
        state = state
            .wrapping_mul(0x5851f42d4c957f2d)
            .wrapping_add(0x14057b7ef767814f);
        ((state >> 33) % end) as usize
    };
    let mut plane = |spread: u64| -> Vec<u8> {
        (0..16 * STRIDE)
            .map(|it| (40 + it % STRIDE * 2 + it / STRIDE * 3 + noise(spread)) as u8)
            .collect()
    };
    Planes {
        src: plane(24),
        pred: plane(12),
    }
}

fn residual(it: &Planes, at: usize) -> [i32; 16] {
    let (src, pred) = (&it.src[at..], &it.pred[at..]);
    std::array::from_fn(|it| {
        let at = it / 4 * STRIDE + it % 4;
        i32::from(src[at]) - i32::from(pred[at])
    })
}

// ---- SATD

#[bench(setup = planes)]
fn satd_port(it: &mut Planes) -> u32 {
    blocks()
        .filter_map(|at| h264_transform::satd4x4(&it.src[at..], STRIDE, &it.pred[at..], STRIDE))
        .sum()
}

/// The costs of four blocks at a time.
#[bench(setup = planes)]
fn satd_strip_port(it: &mut Planes) -> u32 {
    strips()
        .filter_map(|at| h264_transform::satd16x4(&it.src[at..], STRIDE, &it.pred[at..], STRIDE))
        .flatten()
        .sum()
}

/// The cost of all 16, which is what kodecs-h264's gives.
#[bench(setup = planes)]
fn satd_macroblock_port(it: &mut Planes) -> Option<u32> {
    h264_transform::satd16x16(&it.src, STRIDE, &it.pred, STRIDE)
}

#[bench(setup = planes)]
fn satd_scalar_port(it: &mut Planes) -> u32 {
    blocks()
        .filter_map(|at| {
            h264_transform::scalar_satd4x4(&it.src[at..], STRIDE, &it.pred[at..], STRIDE)
        })
        .sum()
}

#[bench(setup = planes)]
fn satd_kodecs_scalar(it: &mut Planes) -> u32 {
    blocks()
        .map(|at| scalar::satd4x4(&it.src[at..], STRIDE, &it.pred[at..], STRIDE))
        .sum()
}

#[bench(setup = planes)]
fn satd_kodecs(it: &mut Planes) -> u32 {
    let block = |data| Block {
        data,
        stride: STRIDE,
    };
    Kernels::detect().satd16(block(&it.src), block(&it.pred))
}

// ---- The forward transform

#[bench(setup = planes)]
fn forward_port(it: &mut Planes) {
    for at in blocks() {
        black_box(h264_transform::forward4x4(
            &it.src[at..],
            STRIDE,
            &it.pred[at..],
            STRIDE,
        ));
    }
}

#[bench(setup = planes)]
fn forward_strip_port(it: &mut Planes) {
    for at in strips() {
        black_box(h264_transform::forward16x4(
            &it.src[at..],
            STRIDE,
            &it.pred[at..],
            STRIDE,
        ));
    }
}

#[bench(setup = planes)]
fn forward_scalar_port(it: &mut Planes) {
    for at in blocks() {
        black_box(h264_transform::scalar_forward4x4(
            &it.src[at..],
            STRIDE,
            &it.pred[at..],
            STRIDE,
        ));
    }
}

#[bench(setup = planes)]
fn forward_kodecs_scalar(it: &mut Planes) {
    for at in blocks() {
        black_box(scalar::forward4x4(&residual(it, at)));
    }
}

// ---- Quantization

fn coefficients() -> Vec<Coefficients> {
    let it = planes();
    blocks()
        .filter_map(|at| h264_transform::forward4x4(&it.src[at..], STRIDE, &it.pred[at..], STRIDE))
        .collect()
}

fn strip_coefficients() -> Vec<[Coefficients; 4]> {
    let it = planes();
    strips()
        .filter_map(|at| h264_transform::forward16x4(&it.src[at..], STRIDE, &it.pred[at..], STRIDE))
        .collect()
}

fn wide_coefficients() -> Vec<[i32; 16]> {
    let it = planes();
    blocks()
        .map(|at| scalar::forward4x4(&residual(&it, at)))
        .collect()
}

fn qp() -> Qp {
    Qp::try_from(black_box(QP)).expect("a QP")
}

#[bench(setup = coefficients)]
fn quant_port(it: &mut Vec<Coefficients>) {
    for block in it {
        black_box(h264_transform::quant4x4(block, qp(), false));
    }
}

#[bench(setup = strip_coefficients)]
fn quant_strip_port(it: &mut Vec<[Coefficients; 4]>) {
    for strip in it {
        black_box(h264_transform::quant16x4(*strip, qp(), false));
    }
}

#[bench(setup = coefficients)]
fn quant_scalar_port(it: &mut Vec<Coefficients>) {
    for block in it {
        black_box(h264_transform::scalar_quant4x4(block, qp(), false));
    }
}

#[bench(setup = wide_coefficients)]
fn quant_kodecs_scalar(it: &mut Vec<[i32; 16]>) {
    for block in it {
        let mut levels = [0; 16];
        black_box(scalar::quant4x4(
            block,
            black_box(QP.into()),
            0,
            &mut levels,
        ));
        black_box(levels);
    }
}

// ---- Both, from samples to levels in scan order, which is the one way that kodecs-h264 has today

#[bench(setup = planes)]
fn transform_port(it: &mut Planes) {
    for at in blocks() {
        let block = h264_transform::forward4x4(&it.src[at..], STRIDE, &it.pred[at..], STRIDE);
        black_box(block.map(|it| h264_transform::quant4x4(&it, qp(), false)));
    }
}

#[bench(setup = planes)]
fn transform_strip_port(it: &mut Planes) {
    for at in strips() {
        let strip = h264_transform::forward16x4(&it.src[at..], STRIDE, &it.pred[at..], STRIDE);
        black_box(strip.map(|it| h264_transform::quant16x4(it, qp(), false)));
    }
}

#[bench(setup = planes)]
fn transform_kodecs(it: &mut Planes) {
    let kernels = Kernels::detect();
    let quant = Quant::new(black_box(QP.into()), true);
    for at in strips() {
        let [src, pred] = [&it.src, &it.pred].map(|plane| {
            let block = Block {
                data: &plane[at..],
                stride: STRIDE,
            };
            block.strip(0)
        });
        let levels = kernels.quantize(&src, &pred, &quant);
        for block in 0..4 {
            let mut scan = [0; 16];
            black_box(levels.scan(block, 0, &mut scan));
            black_box(scan);
        }
    }
}

/// Runs a benchmark this often, for `simd_bench.sh wasm` and `perf` to count what more runs add.
fn repeat(name: &str, count: u32) {
    fn runs<T, R>(count: u32, mut it: T, run: fn(&mut T) -> R) {
        for _ in 0..count {
            black_box(run(black_box(&mut it)));
        }
    }
    match name {
        "satd_port" => runs(count, planes(), satd_port),
        "satd_strip_port" => runs(count, planes(), satd_strip_port),
        "satd_macroblock_port" => runs(count, planes(), satd_macroblock_port),
        "satd_scalar_port" => runs(count, planes(), satd_scalar_port),
        "satd_kodecs" => runs(count, planes(), satd_kodecs),
        "satd_kodecs_scalar" => runs(count, planes(), satd_kodecs_scalar),
        "forward_port" => runs(count, planes(), forward_port),
        "forward_strip_port" => runs(count, planes(), forward_strip_port),
        "forward_kodecs_scalar" => runs(count, planes(), forward_kodecs_scalar),
        "quant_port" => runs(count, coefficients(), quant_port),
        "quant_strip_port" => runs(count, strip_coefficients(), quant_strip_port),
        "quant_kodecs_scalar" => runs(count, wide_coefficients(), quant_kodecs_scalar),
        "transform_port" => runs(count, planes(), transform_port),
        "transform_strip_port" => runs(count, planes(), transform_strip_port),
        "transform_kodecs" => runs(count, planes(), transform_kodecs),
        _ => panic!("no such benchmark: {name}"),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match &args[..] {
        [_, name, count] if !name.starts_with('-') => {
            repeat(name, count.parse().expect("a count"));
        }
        _ => swole::main(),
    }
}
