//! What the translated kernels cost beside those of kodecs-h264, for `just rs-bench h264_mc_spike`: 64 blocks a call, as its own
//! `kernels` bench has them.

use h264_mc_spike::{Block, Write};
use kodecs_h264::internals::Set;
use kodecs_h264::spike::{Motion, PADDING, Picture};
use std::fmt;
use swole::bench;

const SIZE: usize = 144;
const STRIDE: usize = SIZE + 2 * PADDING;

#[derive(Clone, Copy)]
enum By {
    /// The translation, with the registers that it picks.
    Port,
    /// The same with those that every CPU of this kind has.
    Plain,
    Kodecs(Set),
    /// The set that kodecs picks here.
    Picked(Set),
}

/// As its decoder picks: the first of these that the CPU runs.
const BY_CHOICE: [Set; 4] = [Set::Asm, Set::Intrinsics, Set::Baseline, Set::Portable];

#[derive(Clone, Copy)]
struct Case {
    name: &'static str,
    /// Quarters of a sample for luma. Chroma goes through all of its fractions.
    fraction: Option<[u8; 2]>,
    width: usize,
    average: bool,
    by: By,
}

impl fmt::Display for Case {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let by = match self.by {
            By::Port => "port",
            By::Plain => "plain",
            By::Kodecs(Set::Scalar) => "scalar",
            By::Kodecs(Set::Portable) => "portable",
            By::Kodecs(Set::Baseline) => "baseline",
            By::Kodecs(Set::Intrinsics) => "intrinsics",
            By::Kodecs(Set::Asm) => "asm",
            By::Picked(_) => "picked",
        };
        write!(f, "{}/{}/{by}", self.name, self.width)
    }
}

fn cases() -> Vec<Case> {
    let mut sides = vec![By::Port, By::Plain];
    let has = |it: &Set| Motion::new(*it).is_some();
    sides.extend(BY_CHOICE.into_iter().filter(has).map(By::Kodecs));
    sides.extend(BY_CHOICE.into_iter().find(has).map(By::Picked));
    let luma = [
        ("copy", [0, 0], false),
        ("across", [2, 0], false),
        ("down", [0, 2], false),
        ("center", [2, 2], false),
        ("diagonal", [1, 1], false),
        ("beside_center", [2, 1], false),
        ("center_average", [2, 2], true),
        ("diagonal_average", [1, 1], true),
    ];
    let mut all = Vec::new();
    for by in sides {
        for width in [16, 8, 4] {
            all.extend(luma.map(|(name, fraction, average)| Case {
                name,
                fraction: Some(fraction),
                width,
                average,
                by,
            }));
        }
        for width in [8, 4, 2] {
            all.push(Case {
                name: "chroma",
                fraction: None,
                width,
                average: false,
                by,
            });
        }
    }
    all
}

struct Work {
    case: Case,
    motion: Option<Motion>,
    samples: Vec<u8>,
    picture: Picture,
    dst: [u8; 256],
}

fn work(case: Case) -> Work {
    let mut state = 0x9e37_79b9_7f4a_7c15_u64;
    let samples: Vec<u8> = (0..STRIDE * STRIDE)
        .map(|_| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state as u8
        })
        .collect();
    #[cfg(target_arch = "x86_64")]
    h264_mc_spike::allow_avx2(!matches!(case.by, By::Plain));
    Work {
        case,
        motion: match case.by {
            By::Port | By::Plain => None,
            By::Kodecs(set) | By::Picked(set) => Motion::new(set),
        },
        picture: Picture::new(SIZE, SIZE, &samples),
        samples,
        dst: [0; 256],
    }
}

#[bench(args = cases(), setup = work)]
fn motion(work: &mut Work) -> u64 {
    let Case {
        fraction,
        width,
        average,
        ..
    } = work.case;
    let mut sum = 0;
    let write = if average { Write::Average } else { Write::Put };
    for it in 0..64 {
        let step = if fraction.is_some() { 16 } else { 8 };
        // Every other place, so that loads cross cache lines as they do in a decoder.
        let (x, y) = (16 + step * (it % 8) - it % 5, 16 + step * (it / 8));
        let first = (y + PADDING) * STRIDE + x + PADDING;
        let mut block = Block {
            dst_stride: 16,
            src_stride: STRIDE,
            at: first,
            width,
            height: width,
        };
        match (fraction, &work.motion) {
            (Some([across, down]), None) => {
                block.at -= 2 * STRIDE + 2;
                let done =
                    h264_mc_spike::luma(&mut work.dst, &work.samples, block, across, down, write);
                assert!(done);
            }
            (Some(fraction), Some(motion)) => {
                let mv = fraction.map(i32::from);
                motion.luma(
                    &mut work.dst,
                    16,
                    &work.picture,
                    x,
                    y,
                    [width, width],
                    mv,
                    average,
                );
            }
            (None, motion) => {
                let fraction = [(it % 8) as u8, (it / 8) as u8];
                let (cb, cr) = work.dst.split_at_mut(128);
                let src = [&work.samples[..], &work.samples[32 * STRIDE..]];
                match motion {
                    None => {
                        let [across, down] = fraction;
                        assert!(h264_mc_spike::chroma(
                            cb, src[0], block, across, down, write
                        ));
                        assert!(h264_mc_spike::chroma(
                            cr, src[1], block, across, down, write
                        ));
                    }
                    Some(motion) => motion.chroma(
                        [cb, cr],
                        16,
                        src,
                        first,
                        STRIDE,
                        [width, width],
                        fraction,
                        average,
                    ),
                }
            }
        }
        sum += u64::from(work.dst[0]) + u64::from(work.dst[128]);
    }
    sum
}

fn main() {
    swole::main();
}
