//! Compares the filterbank with the sums of ISO/IEC 14496-3, worked out in `f64` as they are written there, and both ways with
//! what went in. `parity/aac` compares the banks of spectral band replication with those of oxideav-aac.

use aac_dsp_spike::{
    QmfScratch, Scratch, Sequence, Shape, analyze, interleave, join, split, synthesize,
};
use std::f64::consts::PI;

/// Whether to take few inputs, as a build without optimizations does. `snek test` sets the variable.
const IS_SMOKE: bool = option_env!("SNEK_SMOKE").is_some();

/// SplitMix64.
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut it = self.0;
        it = (it ^ (it >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        it = (it ^ (it >> 27)).wrapping_mul(0x94d049bb133111eb);
        it ^ (it >> 31)
    }

    /// From -1 to 1.
    fn number(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1 << 23) as f32 - 1.0
    }

    fn numbers(&mut self, count: usize) -> Vec<f32> {
        (0..count).map(|_| self.number()).collect()
    }
}

/// Errors beside the root of the mean square of the exact numbers.
#[derive(Default)]
struct Errors {
    largest: f64,
    squares: f64,
    exact_squares: f64,
    count: usize,
}

impl Errors {
    fn add(&mut self, ours: f32, exact: f64) {
        let error = (f64::from(ours) - exact).abs();
        self.largest = self.largest.max(error);
        self.squares += error * error;
        self.exact_squares += exact * exact;
        self.count += 1;
    }

    fn rms(&self) -> f64 {
        (self.squares / self.exact_squares).sqrt()
    }

    fn check(&self, name: &str, rms: f64, largest: f64) {
        let size = (self.exact_squares / self.count as f64).sqrt();
        let found = self.largest / size;
        println!(
            "{name}: rms {:.3e}, largest {found:.3e}, of numbers of rms {size:.3}",
            self.rms()
        );
        assert!(self.rms() < rms, "{name}: rms {:.3e}", self.rms());
        assert!(found < largest, "{name}: largest {found:.3e}");
    }
}

fn bessel(x: f64) -> f64 {
    let (mut sum, mut term) = (1.0, 1.0);
    for k in 1..60 {
        term *= (x / 2.0 / f64::from(k)).powi(2);
        sum += term;
    }
    sum
}

/// The rising half of a window (4.6.11.3.2).
fn window(shape: Shape, half: usize) -> Vec<f64> {
    match shape {
        Shape::Sine => (0..half)
            .map(|n| (PI / (2 * half) as f64 * (n as f64 + 0.5)).sin())
            .collect(),
        Shape::Kaiser => {
            let alpha = if half == 1024 { 4.0 } else { 6.0 };
            let weights: Vec<f64> = (0..=half)
                .map(|p| {
                    bessel(PI * alpha * (1.0 - (2.0 * p as f64 / half as f64 - 1.0).powi(2)).sqrt())
                })
                .collect();
            let total: f64 = weights.iter().sum();
            let mut sum = 0.0;
            weights[..half]
                .iter()
                .map(|it| {
                    sum += it;
                    (sum / total).sqrt()
                })
                .collect()
        }
    }
}

const SEQUENCES: [Sequence; 4] = [
    Sequence::OnlyLong,
    Sequence::LongStart,
    Sequence::EightShort,
    Sequence::LongStop,
];

/// The windows of a frame, each with where it starts.
fn windows(sequence: Sequence, before: Shape, shape: Shape) -> Vec<(usize, Vec<f64>)> {
    let falling = |shape, half| window(shape, half).into_iter().rev();
    match sequence {
        Sequence::EightShort => (0..8)
            .map(|it| {
                let first = if it == 0 { before } else { shape };
                (
                    448 + 128 * it,
                    window(first, 128)
                        .into_iter()
                        .chain(falling(shape, 128))
                        .collect(),
                )
            })
            .collect(),
        _ => {
            let mut whole: Vec<f64> = Vec::new();
            if let Sequence::LongStop = sequence {
                whole.extend([0.0; 448]);
                whole.extend(window(before, 128));
                whole.extend([1.0; 448]);
            } else {
                whole.extend(window(before, 1024));
            }
            if let Sequence::LongStart = sequence {
                whole.extend([1.0; 448]);
                whole.extend(falling(shape, 128));
                whole.extend([0.0; 448]);
            } else {
                whole.extend(falling(shape, 1024));
            }
            vec![(0, whole)]
        }
    }
}

/// `cos(2π/N (n + n0)(k + ½))`, whose angle is a multiple of `2π / 4N`.
struct Cosines(Vec<f64>);

impl Cosines {
    fn new(size: usize) -> Cosines {
        Cosines(
            (0..4 * size)
                .map(|it| (2.0 * PI * it as f64 / (4 * size) as f64).cos())
                .collect(),
        )
    }

    fn at(&self, n: usize, k: usize) -> f64 {
        let size = self.0.len() / 4;
        self.0[(2 * n + size / 2 + 1) * (2 * k + 1) % (4 * size)]
    }
}

fn shapes(it: usize) -> (Shape, Shape) {
    let shape = |it: usize| {
        if it & 1 == 0 {
            Shape::Sine
        } else {
            Shape::Kaiser
        }
    };
    (shape(it), shape(it >> 1))
}

#[test]
#[cfg_attr(miri, ignore = "the recorded cases reach the same code")]
fn synthesis_and_analysis_are_the_standards_sums() {
    record::each_set(aac_dsp_spike::allow_avx2, || {
        let mut random = Random(1);
        let mut scratch = Scratch::new();
        let (mut out, mut lines) = (Errors::default(), Errors::default());
        let mut overlap = [0.0; 1024];
        let mut exact_overlap = vec![0.0; 1024];
        for case in 0..if IS_SMOKE { 4 } else { 16 } {
            let sequence = SEQUENCES[case % 4];
            let (before, shape) = shapes(case / 4 + case);
            // Of a size that gives samples of about 1 after the scale of 2/N.
            let spectrum: Vec<f32> = random.numbers(1024).iter().map(|it| it * 32.0).collect();
            let mut samples = [0.0; 1024];
            synthesize(
                &spectrum,
                sequence,
                before,
                shape,
                &mut overlap,
                &mut samples,
                &mut scratch,
            )
            .unwrap();

            let mut exact = exact_overlap;
            exact.resize(2048, 0.0);
            let windows = windows(sequence, before, shape);
            let cosines = Cosines::new(windows[0].1.len());
            for (index, (start, window)) in windows.iter().enumerate() {
                let count = window.len() / 2;
                let lines = &spectrum[count * index..][..count];
                for (n, weight) in window.iter().enumerate() {
                    let sum: f64 = lines
                        .iter()
                        .enumerate()
                        .map(|(k, it)| f64::from(*it) * cosines.at(n, k))
                        .sum();
                    exact[start + n] += weight * sum / count as f64;
                }
            }
            exact_overlap = exact.split_off(1024);
            for (ours, exact) in samples.iter().zip(&exact) {
                out.add(*ours, *exact);
            }

            let all = random.numbers(2048);
            let mut ours = [0.0; 1024];
            analyze(
                &all[..1024],
                &all[1024..],
                sequence,
                before,
                shape,
                &mut ours,
                &mut scratch,
            )
            .unwrap();
            for (index, (start, window)) in windows.iter().enumerate() {
                let count = window.len() / 2;
                for k in 0..count {
                    let sum: f64 = window
                        .iter()
                        .enumerate()
                        .map(|(n, weight)| weight * f64::from(all[start + n]) * cosines.at(n, k))
                        .sum();
                    // Its lines are as much larger than the samples as the other way makes them smaller.
                    lines.add(ours[count * index + k] / 32.0, 2.0 * sum / 32.0);
                }
            }
        }
        out.check("synthesis", 2.5e-7, 2.5e-6);
        lines.check("analysis", 2.5e-7, 2.5e-6);
    });
}

/// Two frames whose windows fit each other give back the samples that both have.
#[test]
#[cfg_attr(miri, ignore = "the recorded cases reach the same code")]
fn the_filterbank_gives_back_a_signal() {
    let mut random = Random(2);
    let mut scratch = Scratch::new();
    let mut errors = Errors::default();
    let mut overlap = [0.0; 1024];
    let mut past = random.numbers(1024);
    let mut before = Shape::Sine;
    for frame in 0..if IS_SMOKE { 9 } else { 400 } {
        let sequence = [
            Sequence::OnlyLong,
            Sequence::LongStart,
            Sequence::EightShort,
            Sequence::EightShort,
            Sequence::LongStop,
        ][frame % 5];
        let shape = shapes(random.next() as usize).0;
        let now = random.numbers(1024);
        let (mut lines, mut samples) = ([0.0; 1024], [0.0; 1024]);
        analyze(
            &past,
            &now,
            sequence,
            before,
            shape,
            &mut lines,
            &mut scratch,
        )
        .unwrap();
        synthesize(
            &lines,
            sequence,
            before,
            shape,
            &mut overlap,
            &mut samples,
            &mut scratch,
        )
        .unwrap();
        if frame > 0 {
            for (ours, exact) in samples.iter().zip(&past) {
                errors.add(*ours, f64::from(*exact));
            }
        }
        past = now;
        before = shape;
    }
    errors.check("both ways", 2.5e-7, 2.5e-6);
}

/// With nothing in the upper bands, the two banks double the rate of a signal, so every other sample comes back. This also checks
/// the filter's table, by what it is for.
#[test]
#[cfg_attr(miri, ignore = "the recorded cases reach the same code")]
fn the_qmf_banks_give_back_a_signal() {
    let mut scratch = QmfScratch::new();
    let (mut past, mut joined_past) = ([0.0; 288], [0.0; 1152]);
    let signal = |at: f64| 0.4 * (at * 0.05).sin() + 0.3 * (at * 1.1).cos();
    let mut all = Vec::new();
    for frame in 0..4 {
        let samples: Vec<f32> = (0..1024)
            .map(|it| signal(f64::from(1024 * frame + it)) as f32)
            .collect();
        let (mut re, mut im) = ([0.0; 1024], [0.0; 1024]);
        split(&samples, &mut past, &mut re, &mut im, &mut scratch).unwrap();
        let (mut all_re, mut all_im) = ([0.0; 2048], [0.0; 2048]);
        for slot in 0..32 {
            all_re[64 * slot..][..32].copy_from_slice(&re[32 * slot..][..32]);
            all_im[64 * slot..][..32].copy_from_slice(&im[32 * slot..][..32]);
        }
        let mut out = [0.0; 2048];
        join(&all_re, &all_im, &mut joined_past, &mut out, &mut scratch).unwrap();
        all.extend(out);
    }
    // The delay of both filters together, in samples of the doubled rate.
    let error = |delay: f64| {
        let mut errors = Errors::default();
        for (at, it) in all.iter().enumerate().skip(2048) {
            errors.add(*it, signal((at as f64 - delay) / 2.0));
        }
        errors
    };
    let best = (2300..2320)
        .map(|it| f64::from(it) / 4.0)
        .min_by(|a, b| error(*a).rms().total_cmp(&error(*b).rms()))
        .unwrap();
    println!("a delay of {best}");
    // The filter gives a signal back only nearly, also in `f64`.
    error(best).check("both banks", 1.5e-3, 3e-3);
}

#[test]
fn pairs_take_turns() {
    let mut random = Random(4);
    let (left, right) = (random.numbers(1024), random.numbers(1024));
    let mut pairs = [0.0; 2048];
    interleave(&left, &right, &mut pairs).unwrap();
    for (at, pair) in pairs.chunks(2).enumerate() {
        assert_eq!(pair, [left[at], right[at]]);
    }
}
