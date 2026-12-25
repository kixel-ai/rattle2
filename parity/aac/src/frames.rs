//! What a frame costs in each filterbank, beside those of oxideav-aac, which are in `f64`. If `LIBAVUTIL` names FFmpeg's library, it
//! is beside the transform of that too, with a window and overlap in plain Rust, as FFmpeg's own for that aren't public.

use std::fmt;

use crate::ffmpeg::{Aligned, Mdct};
use crate::filters::{info, numbers};
use crate::hooks::narrow;
use aac_dsp_spike::{
    QmfScratch, Scratch, Sequence, Shape, allow_avx2, analyze, interleave, join, split, synthesize,
};
use oxideav_aac::filterbank::Filterbank;
use oxideav_aac::hooks::forward;
use oxideav_aac::ics_info::{IcsInfo, WindowSequence, WindowShape};
use oxideav_aac::sbr_qmf::{AnalysisQmf, Complex, SynthesisQmf};
use rand::SeedableRng;
use rand::rngs::StdRng;

#[derive(Clone, Copy, PartialEq)]
pub enum By {
    /// The translation, with the registers that it picks.
    Port,
    /// The same with those that every CPU of this kind has.
    Plain,
    Oxideav,
    Ffmpeg,
}

#[derive(Clone, Copy, PartialEq)]
pub enum What {
    /// 1024 lines to samples.
    Synthesize,
    /// Eight times 128.
    SynthesizeShort,
    Analyze,
    /// 32 slots.
    Split,
    Join,
    Interleave,
    /// The transform of FFmpeg without a window and overlap, so less than it needs for a frame.
    Transform,
}

#[derive(Clone, Copy)]
pub struct Case {
    pub what: What,
    pub by: By,
}

impl fmt::Display for Case {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let what = match self.what {
            What::Synthesize => "synthesize",
            What::SynthesizeShort => "synthesize_short",
            What::Analyze => "analyze",
            What::Split => "split",
            What::Join => "join",
            What::Interleave => "interleave",
            What::Transform => "transform",
        };
        let by = match self.by {
            By::Port => "port",
            By::Plain => "plain",
            By::Oxideav => "oxideav",
            By::Ffmpeg => "ffmpeg",
        };
        write!(f, "{what}/{by}")
    }
}

pub fn cases() -> Vec<Case> {
    let whats = [
        What::Synthesize,
        What::SynthesizeShort,
        What::Analyze,
        What::Split,
        What::Join,
        What::Interleave,
        What::Transform,
    ];
    let mut all = vec![];
    for what in whats {
        for by in [By::Port, By::Plain, By::Oxideav, By::Ffmpeg] {
            let is_there = match by {
                By::Oxideav => !matches!(what, What::Interleave | What::Transform),
                By::Ffmpeg => {
                    matches!(what, What::Synthesize | What::Transform)
                        && std::env::var_os("LIBAVUTIL").is_some()
                }
                _ if what == What::Transform => false,
                _ => true,
            };
            if is_there {
                all.push(Case { what, by });
            }
        }
    }
    all
}

pub struct Work {
    case: Case,
    info: IcsInfo,
    exact: Vec<f64>,
    bands: Vec<Complex>,
    bands_re: Vec<f32>,
    bands_im: Vec<f32>,
    first: Aligned<1024>,
    second: Vec<f32>,
    window: Vec<f32>,
    overlap: Vec<f32>,
    out: Vec<f32>,
    out_im: Vec<f32>,
    out_ffmpeg: Aligned<1024>,
    scratch: Scratch,
    qmf: QmfScratch,
    past: Vec<f32>,
    filterbank: Filterbank,
    analysis: AnalysisQmf,
    synthesis: SynthesisQmf,
    transform: Option<Mdct>,
}

pub fn work(case: Case) -> Work {
    let mut rng = StdRng::seed_from_u64(1);
    let exact = numbers(&mut rng, 2048);
    let single = narrow(&exact);
    allow_avx2(case.by != By::Plain);
    let window = if case.what == What::SynthesizeShort {
        WindowSequence::EightShort
    } else {
        WindowSequence::OnlyLong
    };
    let mut first = Aligned([0.0; 1024]);
    first.0.copy_from_slice(&single[..1024]);
    Work {
        case,
        info: info(window, WindowShape::Sine),
        bands: exact.iter().map(|it| Complex::new(*it, -it)).collect(),
        bands_im: single.iter().map(|it| -it).collect(),
        second: single[1024..].to_vec(),
        bands_re: single,
        exact,
        first,
        window: (0..1024)
            .map(|it| (std::f32::consts::PI / 2048.0 * (it as f32 + 0.5)).sin())
            .collect(),
        overlap: vec![0.0; 1024],
        out: vec![
            0.0;
            if matches!(case.what, What::Join | What::Interleave) {
                2048
            } else {
                1024
            }
        ],
        out_im: vec![0.0; 1024],
        out_ffmpeg: Aligned([0.0; 1024]),
        scratch: Scratch::new(),
        qmf: QmfScratch::new(),
        past: vec![0.0; if case.what == What::Join { 1152 } else { 288 }],
        filterbank: Filterbank::new(),
        analysis: AnalysisQmf::new(),
        synthesis: SynthesisQmf::new(),
        transform: if case.by == By::Ffmpeg {
            Mdct::new(1024, 1.0 / 1024.0)
        } else {
            None
        },
    }
}

/// Does the work of one frame, and gives a number that depends on it.
pub fn run(it: &mut Work) -> f32 {
    let shape = Shape::Sine;
    match (it.case.what, it.case.by) {
        (What::Synthesize | What::SynthesizeShort, By::Oxideav) => it
            .filterbank
            .synthesize(&it.exact[..1024], &it.info)
            .unwrap()[5] as f32,
        (What::Synthesize | What::SynthesizeShort, By::Ffmpeg) => {
            it.transform
                .as_mut()
                .expect("a transform")
                .inverse(&mut it.first, &mut it.out_ffmpeg);
            // Its output is the middle half: the end of the rise, and the start of the fall.
            let (rise, fall) = it.out_ffmpeg.0.split_at(512);
            let (rising, falling) = it.out.split_at_mut(512);
            let (near, far) = it.window.split_at(512);
            let (early, late) = it.overlap.split_at_mut(512);
            for at in 0..512 {
                falling[at] = late[at] - rise[at] * far[at];
                rising[511 - at] = early[511 - at] + rise[at] * near[511 - at];
                early[at] = -fall[at] * far[511 - at];
                late[511 - at] = -fall[at] * near[at];
            }
            it.out[5]
        }
        (What::Synthesize | What::SynthesizeShort, _) => {
            let window = if it.case.what == What::Synthesize {
                Sequence::OnlyLong
            } else {
                Sequence::EightShort
            };
            synthesize(
                &it.first.0,
                window,
                shape,
                shape,
                &mut it.overlap,
                &mut it.out,
                &mut it.scratch,
            )
            .unwrap();
            it.out[5]
        }
        (What::Analyze, By::Oxideav) => {
            // The window is a table there too.
            let windowed: Vec<f64> = (0..2048)
                .map(|at| it.exact[at] * f64::from(it.window[at.min(2047 - at)]))
                .collect();
            forward(&windowed)[5] as f32
        }
        (What::Analyze, _) => {
            analyze(
                &it.first.0,
                &it.second,
                Sequence::OnlyLong,
                shape,
                shape,
                &mut it.out,
                &mut it.scratch,
            )
            .unwrap();
            it.out[5]
        }
        (What::Split, By::Oxideav) => it.exact[..1024]
            .chunks(32)
            .map(|slot| it.analysis.push_slot(slot).unwrap()[5].re as f32)
            .sum(),
        (What::Split, _) => {
            split(
                &it.first.0,
                &mut it.past,
                &mut it.out,
                &mut it.out_im,
                &mut it.qmf,
            )
            .unwrap();
            it.out[5] + it.out_im[5]
        }
        (What::Join, By::Oxideav) => it
            .bands
            .chunks(64)
            .map(|slot| it.synthesis.push_slot(slot).unwrap()[5] as f32)
            .sum(),
        (What::Join, _) => {
            join(
                &it.bands_re,
                &it.bands_im,
                &mut it.past,
                &mut it.out,
                &mut it.qmf,
            )
            .unwrap();
            it.out[5]
        }
        (What::Transform, _) => {
            it.transform
                .as_mut()
                .expect("a transform")
                .inverse(&mut it.first, &mut it.out_ffmpeg);
            it.out_ffmpeg.0[5]
        }
        (What::Interleave, _) => {
            interleave(&it.first.0, &it.second, &mut it.out).unwrap();
            it.out[5]
        }
    }
}
