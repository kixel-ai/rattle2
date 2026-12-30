//! That safe Rust can't make a value which Rattle's proof doesn't cover, and what the filter gives.

use fir::{Weights, filter_in_place, filter_into, fir};

const WEIGHTS: [f32; 5] = [0.5, -0.25, 2.0, 1.0, -1.5];

#[test]
fn there_are_five_weights() {
    for len in 0..=8 {
        assert_eq!(Weights::try_from(&[0.5; 8][..len]).is_ok(), len == 5);
    }
}

#[test]
fn a_short_slice_is_refused_and_kept() {
    let weights = Weights::try_from(&WEIGHTS[..]).expect("five weights");
    let it = fir(Some(weights), 0.5, 10);
    let huge = fir(Some(weights), 0.5, usize::MAX);
    for len in 0..20 {
        // In blocks of their own, so that a sanitizer sees a read past the end.
        let mut buf = vec![1.0; len].into_boxed_slice();
        let mut out = vec![7.0; 10].into_boxed_slice();
        assert_eq!(filter_into(&buf, it, &mut out).is_ok(), len >= 14);
        assert_eq!(out[..] == [7.0; 10], len < 14);
        assert!(filter_in_place(&mut buf, huge).is_err());
        assert_eq!(filter_in_place(&mut buf, it).is_ok(), len >= 14);
        assert_eq!(buf.iter().all(|it| *it == 1.0), len < 14);
    }
    let mut out = [7.0; 9];
    assert!(filter_into(&[1.0; 14], it, &mut out).is_err());
    assert_eq!(out, [7.0; 9]);
}

/// Both ways give the sum that its documentation says.
#[test]
fn each_sample_is_the_sum_of_five() {
    let samples: [f32; 40] = std::array::from_fn(|it| (it as f32).sin());
    let weights = Weights::try_from(&WEIGHTS[..]).expect("five weights");
    for (weights, taps) in [(Some(weights), WEIGHTS), (None, [1.0, 0.0, 0.0, 0.0, 0.0])] {
        let sums: [f32; 36] = std::array::from_fn(|at| {
            let [a, b, c, d, e] = std::array::from_fn(|it| 0.75 * taps[it] * samples[at + it]);
            a + b + c + d + e
        });
        let (mut buf, mut out) = (samples, [0.0; 36]);
        filter_into(&samples, fir(weights, 0.75, 36), &mut out).expect("enough room");
        filter_in_place(&mut buf, fir(weights, 0.75, 36)).expect("enough samples");
        assert_eq!(out, sums);
        assert_eq!(buf[..36], sums);
        assert_eq!(buf[36..], samples[36..]);
    }
}
