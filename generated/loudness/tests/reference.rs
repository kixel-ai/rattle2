//! Compares the translation with the maths of `f64`.

use loudness::{amplitudes, decibels};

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

    fn below(&mut self, end: u64) -> u64 {
        self.next() % end
    }
}

/// How far apart two results may be: the logarithm or power is one of two floats, and one or two roundings come around it.
fn close(ours: f32, exact: f64, relative: f64) -> bool {
    (f64::from(ours) - exact).abs() <= exact.abs() * relative + f64::from(f32::MIN_POSITIVE)
}

#[test]
fn levels_of_every_size() {
    let mut random = Random(2);
    for length in 0..if cfg!(miri) { 20 } else { 2000 } {
        let peaks: Box<[f32]> = (0..length)
            .map(|_| f32::from_bits(random.below(0x4000_0000) as u32))
            .collect();
        let mut levels = peaks.clone();
        decibels(&mut levels);
        for (peak, level) in peaks.iter().zip(&levels) {
            let exact = 20.0 * f64::from(peak.max(1e-9)).log10();
            assert!(close(*level, exact, 2e-7), "{peak} {level} {exact}");
        }
        let mut factors = levels.clone();
        amplitudes(&mut factors);
        for (level, factor) in levels.iter().zip(&factors) {
            // Rounding the exponent, at most 30, moves the power by about 2^-20 of itself.
            let exact = 10f64.powf(f64::from(*level) / 20.0);
            assert!(close(*factor, exact, 2e-6), "{level} {factor} {exact}");
        }
    }
}
