//! Motion compensation, by each set of kernels that kodecs-h264 has for this CPU.

use kodecs_h264::internals::SETS;
use kodecs_h264::spike::{Motion, Picture};
use rand::RngExt;
use rand::rngs::StdRng;
use std::sync::LazyLock;

use crate::run::Target;

#[path = "../../../generated/h264_mc_spike/tests/script/mod.rs"]
mod script;

use script::{Case, STRIDE};

pub const TARGETS: &[Target] = &[Target {
    name: "motion",
    real: |bytes| Some(real(&Case::new(bytes))),
    ours: |bytes| Some(Case::new(bytes).ours()),
    input,
    label: |it| format!("{} bytes", it.len().next_power_of_two()),
    recorded: 60,
}];

static KERNELS: LazyLock<Vec<Motion>> =
    LazyLock::new(|| SETS.into_iter().filter_map(Motion::new).collect());

fn input(rng: &mut StdRng) -> Vec<u8> {
    (0..17).map(|_| rng.random()).collect()
}

fn real(case: &Case) -> Vec<u8> {
    let size = [case.width, case.height];
    let mut answers = KERNELS.iter().map(|kernels| {
        let mut dst = case.dst.clone();
        if case.is_chroma {
            // Another plane beside it, which gets the samples one to the right.
            let mut other = case.dst.clone();
            kernels.chroma(
                [&mut dst, &mut other],
                case.dst_stride,
                [&case.src, &case.src[1..]],
                case.first(),
                STRIDE,
                size,
                [case.across, case.down],
                case.average,
            );
        } else {
            let picture = Picture::new(16, 16, &case.src);
            let mv = [i32::from(case.across), i32::from(case.down)];
            kernels.luma(
                &mut dst,
                case.dst_stride,
                &picture,
                case.x,
                case.y,
                size,
                mv,
                case.average,
            );
        }
        dst
    });
    let first = answers.next().expect("the scalar set runs anywhere");
    assert!(answers.all(|it| it == first), "kodecs' own sets differ");
    first
}
