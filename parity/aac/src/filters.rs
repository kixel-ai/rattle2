//! The filterbanks beside those of oxideav-aac, which are in `f64`, so exact beside `f32`.

use aac_dsp_spike::{QmfScratch, Scratch, allow_avx2, analyze, join, split, synthesize};
use oxideav_aac::filterbank::Filterbank;
use oxideav_aac::ics_info::{IcsInfo, WindowSequence, WindowShape};
use oxideav_aac::sbr_qmf::{AnalysisQmf, Complex, SynthesisQmf};
use oxideav_core::bits::BitReader;
use rand::rngs::StdRng;
use rand::{Rng, RngExt, SeedableRng};

use crate::errors::Errors;
use crate::ffmpeg::{Aligned, Mdct};
use crate::hooks::{narrow, sequence, shape};

/// The side info of a frame with these windows, and no lines.
pub fn info(window: WindowSequence, shape: WindowShape) -> IcsInfo {
    let bits = (window as u32) << 29 | (shape as u32) << 28;
    IcsInfo::parse(&mut BitReader::new(&bits.to_be_bytes()), 2, 4, false).expect("side info")
}

pub fn numbers(rng: &mut impl Rng, count: usize) -> Vec<f64> {
    // From quiet to loud, by the frame. Each is a number that `f32` has.
    let scale = 10f32.powf(rng.random_range(-1.0..4.5));
    (0..count)
        .map(|_| f64::from(scale * rng.random_range(-1.0f32..1.0)))
        .collect()
}

/// Runs both on random frames in a row, with each set of vector registers.
pub fn compare(count: u64) {
    let frames = (count / 4).max(16);
    for (name, is_allowed) in [
        ("AVX2 if the CPU has it", true),
        ("the registers of every CPU", false),
    ] {
        allow_avx2(is_allowed);
        println!("{name}: {frames} frames each");
        filterbank(frames);
        qmf(frames / 8);
    }
    allow_avx2(true);
    if let Some(long) = Mdct::new(1024, 1.0 / 1024.0) {
        ffmpeg(long, frames);
    }
}

fn filterbank(frames: u64) {
    let mut rng = StdRng::seed_from_u64(1);
    let mut theirs = Filterbank::new();
    let (mut overlap, mut scratch) = ([0.0; 1024], Scratch::new());
    let (mut before, mut window) = (WindowShape::Sine, WindowSequence::OnlyLong);
    let mut past = [0.0; 1024];
    let (mut errors, mut forward) = (Errors::default(), Errors::default());
    theirs.set_sine_before_first_block(true);
    for _ in 0..frames {
        let now = if rng.random() {
            WindowShape::Sine
        } else {
            WindowShape::Kbd
        };
        let lines = numbers(&mut rng, 1024);
        let mut samples = [0.0; 1024];
        let (from, to) = (shape(before), shape(now));
        synthesize(
            &narrow(&lines),
            sequence(window),
            from,
            to,
            &mut overlap,
            &mut samples,
            &mut scratch,
        )
        .unwrap();
        let exact = theirs.synthesize(&lines, &info(window, now)).unwrap();
        for (ours, exact) in samples.iter().zip(&exact) {
            errors.add(f64::from(*ours), *exact);
        }
        let next = narrow(&numbers(&mut rng, 1024));
        let mut spectrum = [0.0; 1024];
        analyze(
            &past,
            &next,
            sequence(window),
            from,
            to,
            &mut spectrum,
            &mut scratch,
        )
        .unwrap();
        transposed(&past, &next, window, before, now, &spectrum, &mut forward);
        past.copy_from_slice(&next);
        before = now;
        window = match window {
            WindowSequence::OnlyLong | WindowSequence::LongStop if rng.random_bool(0.6) => {
                WindowSequence::OnlyLong
            }
            WindowSequence::OnlyLong | WindowSequence::LongStop => WindowSequence::LongStart,
            WindowSequence::LongStart => WindowSequence::EightShort,
            WindowSequence::EightShort if rng.random() => WindowSequence::EightShort,
            WindowSequence::EightShort => WindowSequence::LongStop,
        };
    }
    errors.check("IMDCT, windows and overlap");
    forward.check("windows and MDCT, by the transpose");
}

/// The forward transform is 2048 times the transpose of theirs, but for its windows. So the lines times any others are the samples
/// times what theirs makes of those.
fn transposed(
    first: &[f32],
    second: &[f32],
    window: WindowSequence,
    before: WindowShape,
    now: WindowShape,
    ours: &[f32],
    errors: &mut Errors,
) {
    let mut rng = StdRng::seed_from_u64(errors.largest.to_bits());
    let others: Vec<f64> = (0..1024).map(|_| rng.random_range(-1.0..1.0)).collect();
    let mut theirs = Filterbank::new();
    // Only the shape before is of use from this frame, which is silent.
    theirs
        .synthesize(&[0.0; 1024], &info(WindowSequence::OnlyLong, before))
        .unwrap();
    let front = theirs.synthesize(&others, &info(window, now)).unwrap();
    let samples = front.iter().chain(theirs.aliased_tail());
    let sizes = if window as u8 == 2 { 256.0 } else { 2048.0 };
    let exact: f64 = samples
        .zip(first.iter().chain(second))
        .map(|(a, b)| a * f64::from(*b))
        .sum();
    let found: f64 = others
        .iter()
        .zip(ours)
        .map(|(a, b)| a * f64::from(*b))
        .sum();
    let size: f64 = ours
        .iter()
        .map(|it| f64::from(*it).powi(2))
        .sum::<f64>()
        .sqrt();
    if size > 0.0 {
        errors.add(found / size, exact * sizes / size);
    }
}

fn qmf(frames: u64) {
    let mut rng = StdRng::seed_from_u64(2);
    let (mut analysis, mut synthesis) = (AnalysisQmf::new(), SynthesisQmf::new());
    let (mut past, mut joined_past, mut scratch) = ([0.0; 288], [0.0; 1152], QmfScratch::new());
    let (mut split_errors, mut join_errors) = (Errors::default(), Errors::default());
    for _ in 0..frames {
        let slots = rng.random_range(1..=32);
        let samples = numbers(&mut rng, 32 * slots);
        let (mut re, mut im) = (vec![0.0; 32 * slots], vec![0.0; 32 * slots]);
        split(&narrow(&samples), &mut past, &mut re, &mut im, &mut scratch).unwrap();
        for (slot, samples) in samples.chunks(32).enumerate() {
            for (band, exact) in analysis.push_slot(samples).unwrap().iter().enumerate() {
                split_errors.add(f64::from(re[32 * slot + band]), exact.re);
                split_errors.add(f64::from(im[32 * slot + band]), exact.im);
            }
        }
        let (re, im) = (numbers(&mut rng, 64 * slots), numbers(&mut rng, 64 * slots));
        let mut samples = vec![0.0; 64 * slots];
        join(
            &narrow(&re),
            &narrow(&im),
            &mut joined_past,
            &mut samples,
            &mut scratch,
        )
        .unwrap();
        for slot in 0..slots {
            let bands: Vec<_> = (64 * slot..64 * slot + 64)
                .map(|it| Complex::new(re[it], im[it]))
                .collect();
            for (at, exact) in synthesis.push_slot(&bands).unwrap().iter().enumerate() {
                join_errors.add(f64::from(samples[64 * slot + at]), *exact);
            }
        }
    }
    split_errors.check("32-band analysis");
    join_errors.check("64-band synthesis");
}

/// The long IMDCT of FFmpeg beside the same sums in `f64`, with the window and overlap in `f64` too.
fn ffmpeg(mut long: Mdct, frames: u64) {
    let mut rng = StdRng::seed_from_u64(3);
    let mut errors = Errors::default();
    let window: Vec<f64> = (0..1024)
        .map(|it| (std::f64::consts::PI / 2048.0 * (it as f64 + 0.5)).sin())
        .collect();
    for _ in 0..frames {
        let lines = numbers(&mut rng, 1024);
        let mut given = Aligned([0.0; 1024]);
        given.0.copy_from_slice(&narrow(&lines));
        let mut out = Aligned([0.0; 1024]);
        long.inverse(&mut given, &mut out);
        let exact = Filterbank::new()
            .synthesize(&lines, &info(WindowSequence::OnlyLong, WindowShape::Sine))
            .unwrap();
        // The first half of the whole output is odd around its middle, and its second quarter is where FFmpeg's starts, with the sign changed.
        for at in 0..512 {
            errors.add(-f64::from(out.0[at]) * window[512 + at], exact[512 + at]);
            errors.add(f64::from(out.0[511 - at]) * window[at], exact[at]);
        }
    }
    errors.check("the IMDCT of FFmpeg's libavutil, with windows in f64");
}
