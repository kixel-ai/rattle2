//! Compares the translation with the safe Rust that it was ported from, `tests/kodecs/comb.rs`. That is a copy of
//! `kodecs-opus/src/safe/celt/comb.rs` at https://github.com/moq-dev/kodecs/tree/6fd4959, whose license is
//! `rattle/comb/LICENSE`.

use comb::{Tapset, Window};
use std::f64::consts::FRAC_PI_2;

/// Whether to take few inputs, as Miri does and a build without optimizations. `snek test` sets the variable.
const IS_SMOKE: bool = cfg!(miri) || option_env!("SNEK_SMOKE").is_some();

/// What that file finds in its own crate.
#[path = "kodecs"]
mod celt {
    const COMBFILTER_MINPERIOD: usize = 15;
    const OVERLAP: usize = 120;

    #[rustfmt::skip]
    mod comb;

    pub struct Case {
        pub at: usize,
        pub n: usize,
        /// The period, gain and tapset of each filter.
        pub old: (usize, f32, usize),
        pub new: (usize, f32, usize),
    }

    pub fn original(
        buf: &mut [f32],
        out: Option<&mut [f32]>,
        case: &Case,
        window: Option<&[f32; 120]>,
    ) {
        let filter = |(period, gain, tapset)| comb::Filter {
            period,
            gain,
            tapset,
        };
        let (old, new) = (filter(case.old), filter(case.new));
        comb::comb_filter(buf, case.at, out, case.n, old, new, window);
    }
}
use celt::{Case, original};

fn checked<'a>(case: &Case, window: Option<&'a [f32; 120]>) -> comb::Comb<'a> {
    let filter = |(period, gain, tapset): (usize, f32, usize)| {
        let tapset = u8::try_from(tapset).expect("a tapset");
        comb::filter(period, gain, Tapset::try_from(tapset).expect("a tapset"))
    };
    let window = window.map(|it| Window::try_from(&it[..]).expect("120 weights"));
    comb::comb(
        comb::fade(filter(case.old), filter(case.new), window),
        case.at,
        case.n,
    )
    .expect("enough samples")
}

/// Bit for bit, except for which NaN it is, which Rust leaves open.
#[track_caller]
fn assert_same(ours: &[f32], theirs: &[f32]) {
    assert_eq!(ours.len(), theirs.len());
    for (index, (a, b)) in ours.iter().zip(theirs).enumerate() {
        assert!(
            a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan()),
            "{a} isn't {b} at {index}"
        );
    }
}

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

    fn below(&mut self, end: usize) -> usize {
        (self.next() % end as u64) as usize
    }

    fn gain(&mut self) -> f32 {
        match self.below(6) {
            0 => 0.0,
            1 => -0.0,
            _ => self.below(2001) as f32 / 1000.0 - 1.0,
        }
    }

    fn filter(&mut self) -> (usize, f32, usize) {
        (self.below(1023), self.gain(), self.below(3))
    }
}

/// Compares both ways to filter on many random cases, with samples that `sample` gives by their index.
fn compare(seed: u64, mut sample: impl FnMut(&mut Random, usize) -> f32) {
    // Opus's own window.
    let window: [f32; 120] = std::array::from_fn(|it| {
        let sine = (FRAC_PI_2 * (it as f64 + 0.5) / 120.0).sin();
        (FRAC_PI_2 * sine * sine).sin() as f32
    });
    let mut random = Random(seed);
    for _ in 0..if IS_SMOKE { 6 } else { 3000 } {
        let old = random.filter();
        // Half the time some of it is the same, and then there may be nothing to fade.
        let mut new = random.filter();
        if random.below(2) == 0 {
            new.0 = old.0;
            new.2 = old.2;
            if random.below(2) == 0 {
                new.1 = old.1;
            }
        }
        let window = (random.below(3) > 0).then_some(&window);
        let least = if window.is_some() { 120 } else { 0 };
        let case = Case {
            at: old.0.max(new.0).max(15) + 2 + random.below(3) * random.below(100),
            n: least + random.below(3) * random.below(420),
            old,
            new,
        };
        let start = random.below(1000);
        let len = case.at + case.n;
        let mut ours: Vec<f32> = (start..start + len)
            .map(|it| sample(&mut random, it))
            .collect();
        let mut theirs = ours.clone();
        let comb = checked(&case, window);

        let mut our_out = vec![7.0; case.n];
        let mut their_out = our_out.clone();
        comb::filter_into(&ours, comb, &mut our_out).expect("both are long enough");
        original(&mut theirs, Some(&mut their_out), &case, window);
        assert_same(&our_out, &their_out);
        assert_same(&ours, &theirs);

        comb::filter_in_place(&mut ours, comb).expect("it is long enough");
        original(&mut theirs, None, &case, window);
        assert_same(&ours, &theirs);
    }
}

#[test]
fn matches_kodecs_on_audio() {
    let (clip, _) = include_bytes!("../../../rattle/comb/clip.s16le").as_chunks();
    compare(1, |_, index| {
        f32::from(i16::from_le_bytes(clip[index % clip.len()])) / 32768.0
    });
}

#[test]
fn matches_kodecs_on_noise() {
    compare(2, |random, _| random.below(65536) as f32 / 32768.0 - 1.0);
}

/// Infinities and NaNs too.
#[test]
fn matches_kodecs_on_any_floats() {
    compare(3, |random, _| f32::from_bits(random.next() as u32));
}
