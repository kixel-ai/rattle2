//! Our kernels as oxideav-aac's decoder calls them. It has its numbers in `f64`, so each call converts them, which loses nothing of
//! the state that it keeps for us.

use aac_dsp_spike::{QmfScratch, Scratch, Sequence, Shape};
use oxideav_aac::hooks::Hooks;
use oxideav_aac::ics_info::{WindowSequence, WindowShape};
use oxideav_aac::sbr_qmf::Complex;

pub const OURS: Hooks = Hooks {
    synthesize,
    split,
    join,
    spectral,
};

pub fn sequence(it: WindowSequence) -> Sequence {
    match it {
        WindowSequence::OnlyLong => Sequence::OnlyLong,
        WindowSequence::LongStart => Sequence::LongStart,
        WindowSequence::EightShort => Sequence::EightShort,
        WindowSequence::LongStop => Sequence::LongStop,
    }
}

pub fn shape(it: WindowShape) -> Shape {
    match it {
        WindowShape::Sine => Shape::Sine,
        WindowShape::Kbd => Shape::Kaiser,
    }
}

pub fn narrow(numbers: &[f64]) -> Vec<f32> {
    numbers.iter().map(|it| *it as f32).collect()
}

fn widen(numbers: &[f32], to: &mut [f64]) {
    for (to, it) in to.iter_mut().zip(numbers) {
        *to = f64::from(*it);
    }
}

fn synthesize(
    lines: &[f64],
    window: WindowSequence,
    shapes: [WindowShape; 2],
    overlap: &mut [f64],
    out: &mut [f64],
) {
    let (mut ours, mut samples) = (narrow(overlap), [0.0; 1024]);
    let [before, now] = shapes.map(shape);
    let window = sequence(window);
    aac_dsp_spike::synthesize(
        &narrow(lines),
        window,
        before,
        now,
        &mut ours,
        &mut samples,
        &mut Scratch::new(),
    )
    .expect("1024 each");
    widen(&ours, overlap);
    widen(&samples, out);
}

fn split(samples: &[f64], newest_first: &mut [f64]) -> [Complex; 32] {
    let mut past: Vec<f32> = narrow(&newest_first[..288]);
    past.reverse();
    let (mut re, mut im) = ([0.0; 32], [0.0; 32]);
    aac_dsp_spike::split(
        &narrow(samples),
        &mut past,
        &mut re,
        &mut im,
        &mut QmfScratch::new(),
    )
    .expect("a slot");
    newest_first.copy_within(0..288, 32);
    for (to, it) in newest_first.iter_mut().zip(samples.iter().rev()) {
        *to = *it;
    }
    std::array::from_fn(|it| Complex::new(f64::from(re[it]), f64::from(im[it])))
}

fn join(bands: &[Complex], slots: &mut [f64]) -> [f64; 64] {
    let mut past = narrow(&slots[..1152]);
    let re: Vec<f32> = bands.iter().map(|it| it.re as f32).collect();
    let im: Vec<f32> = bands.iter().map(|it| it.im as f32).collect();
    let mut samples = [0.0; 64];
    aac_dsp_spike::join(&re, &im, &mut past, &mut samples, &mut QmfScratch::new()).expect("a slot");
    slots.copy_within(0..1152, 128);
    widen(&past[..128], &mut slots[..128]);
    samples.map(f64::from)
}

fn spectral(data: &[u8], book: u8, lines: &mut [i32]) -> Option<u32> {
    let mut ours = vec![0; lines.len()];
    let used = aac_bits_spike::spectral(data, 0, book, &mut ours).ok()?;
    for (to, it) in lines.iter_mut().zip(ours) {
        *to = i32::from(it);
    }
    Some(used)
}
