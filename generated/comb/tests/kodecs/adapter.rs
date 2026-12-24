//! What `generated/comb/kodecs.sh` puts in place of `kodecs-opus/src/safe/celt/comb.rs`, so that its callers stay as they
//! are, and pay for every check that makes a `Comb`.

use super::OVERLAP;
use comb::{Tapset, Window};

/// The pitch filter's parameters for one frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Filter {
    pub period: usize,
    pub gain: f32,
    pub tapset: usize,
}

pub(super) fn comb_filter(
    buf: &mut [f32],
    at: usize,
    out: Option<&mut [f32]>,
    n: usize,
    old: Filter,
    new: Filter,
    window: Option<&[f32; OVERLAP]>,
) {
    let filter = |it: Filter| {
        let tapset = Tapset::try_from(it.tapset as u8).expect("a tapset is below 3");
        comb::filter(it.period, it.gain, tapset)
    };
    let window = window.map(|it| Window::try_from(it.as_slice()).expect("it has 120 weights"));
    let comb = comb::comb(comb::fade(filter(old), filter(new), window), at, n)
        .expect("the past holds both periods");
    match out {
        Some(out) => comb::filter_into(buf, comb, out),
        None => comb::filter_in_place(buf, comb),
    }
    .expect("the slices hold the frame");
}
