//! What the translated CABAC engine costs beside that of kodecs-h264, for `just rs-bench h264_cabac_spike`: 4096 steps a call, over
//! random data, from which an arithmetic decoder makes bins as likely as their contexts say.

use h264_cabac_spike::{Context, Engine, Terminated};
use kodecs_h264::spike::Bins;
use std::fmt;
use swole::bench;

const STEPS: usize = 4096;

#[derive(Clone, Copy)]
enum Kind {
    /// Bins of 64 contexts in turn, each of which stays about where it starts.
    Decision,
    Bypass,
    /// As in a slice of a high bitrate: of 16 steps, one is for `end_of_slice_flag` and three are bypass bins.
    Slice,
}

#[derive(Clone, Copy)]
struct Case {
    kind: Kind,
    is_port: bool,
}

impl fmt::Display for Case {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let kind = match self.kind {
            Kind::Decision => "decision",
            Kind::Bypass => "bypass",
            Kind::Slice => "slice",
        };
        let by = if self.is_port { "port" } else { "kodecs" };
        write!(f, "{kind}/{by}")
    }
}

fn cases() -> Vec<Case> {
    let kinds = [Kind::Decision, Kind::Bypass, Kind::Slice];
    [true, false]
        .into_iter()
        .flat_map(|is_port| kinds.map(|kind| Case { kind, is_port }))
        .collect()
}

struct Work {
    case: Case,
    data: Vec<u8>,
    contexts: [u8; 64],
}

fn work(case: Case) -> Work {
    let mut state = 0x9e37_79b9_7f4a_7c15_u64;
    let data = (0..8192)
        .map(|index| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            // So that an engine starts here.
            if index == 0 { 0x51 } else { state as u8 }
        })
        .collect();
    Work {
        case,
        data,
        contexts: std::array::from_fn(|it| 2 * it as u8 | it as u8 & 1),
    }
}

/// The same loop for both, which differ in what is left of an engine at the end.
macro_rules! steps {
    ($work:ident, $engine:ident, $terminate:expr $(, $context:expr)?) => {{
        let mut contexts = $work.contexts$(.map($context))?;
        let mut sum = 0u64;
        match $work.case.kind {
            Kind::Decision => {
                for it in 0..STEPS {
                    sum = sum << 1 ^ u64::from($engine.decision(&mut contexts[it % 64]));
                }
            }
            Kind::Bypass => {
                for _ in 0..STEPS {
                    sum = sum << 1 ^ u64::from($engine.bypass());
                }
            }
            Kind::Slice => {
                for it in 0..STEPS {
                    match it % 16 {
                        15 => $terminate,
                        3 | 7 | 11 => sum = sum << 1 ^ u64::from($engine.bypass()),
                        _ => sum = sum << 1 ^ u64::from($engine.decision(&mut contexts[it % 64])),
                    }
                }
            }
        }
        sum ^ $engine.offset() ^ $engine.range()
    }};
}

#[bench(args = cases(), setup = work)]
fn bins(work: &mut Work) -> u64 {
    if work.case.is_port {
        let mut engine = Engine::start(&work.data, 0).expect("an engine");
        steps!(
            work,
            engine,
            {
                engine = match engine.terminate() {
                    Terminated::Next(next) => next,
                    Terminated::End(at) => {
                        Engine::start(&work.data, at.div_ceil(8) as usize).expect("an engine")
                    }
                }
            },
            Context::new
        )
    } else {
        let mut engine = Bins::start(&work.data, 0).expect("an engine");
        steps!(work, engine, {
            if engine.terminate() {
                let at = engine.consumed().div_ceil(8);
                engine = Bins::start(&work.data, at).expect("an engine");
            }
        })
    }
}

fn main() {
    swole::main();
}
