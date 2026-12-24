//! Whole Annex B streams through both readers, beside the same with the loop over bytes that each had, for `just rs-bench`.

use std::fmt;
use swole::bench;

#[derive(Clone, Copy)]
enum Stream {
    /// The delimiter, parameter sets, SEI and slice of a keyframe.
    Keyframe,
    /// 1,000 frames of a delimiter and a slice of 20 to 275 bytes.
    LowRate,
    /// 1,000 units of 1 to 4 bytes.
    Tiny,
    /// 30,000 bytes of only start codes, the worst for the search.
    Codes,
    /// 30,000 bytes of `0 0 2`, which all but start one.
    FalseStarts,
}
use Stream::*;

const STREAMS: [Stream; 5] = [Keyframe, LowRate, Tiny, Codes, FalseStarts];

impl fmt::Display for Stream {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(match self {
            Keyframe => "keyframe",
            LowRate => "low_rate",
            Tiny => "tiny",
            Codes => "codes",
            FalseStarts => "false_starts",
        })
    }
}

struct Writer {
    bytes: Vec<u8>,
    state: u64,
}

impl Writer {
    fn random(&mut self) -> usize {
        self.state = self
            .state
            .wrapping_mul(0x5851f42d4c957f2d)
            .wrapping_add(0x14057b7ef767814f);
        (self.state >> 33) as u8 as usize
    }

    /// A unit as an encoder writes it, so without `0 0 0` to `0 0 3` in it.
    fn unit(&mut self, length: usize) {
        self.bytes.extend([0, 0, 1]);
        for _ in 1..length {
            let byte = self.random() as u8;
            let escaped = self.bytes.ends_with(&[0, 0]) && byte <= 3;
            self.bytes.push(if escaped { 4 } else { byte });
        }
        self.bytes.push(0x80);
    }
}

fn stream(kind: Stream) -> Box<[u8]> {
    let mut out = Writer {
        bytes: Vec::new(),
        state: 1,
    };
    match kind {
        Keyframe => [2, 24, 4, 30, 60_000]
            .into_iter()
            .for_each(|it| out.unit(it)),
        LowRate => {
            for _ in 0..1000 {
                out.unit(2);
                let length = 20 + out.random();
                out.unit(length);
            }
        }
        Tiny => {
            for _ in 0..1000 {
                let length = 1 + out.random() % 4;
                out.unit(length);
            }
        }
        Codes => out.bytes = [0, 0, 1].repeat(10_000),
        FalseStarts => {
            out.unit(1);
            out.bytes.extend([0, 0, 2].repeat(10_000));
        }
    }
    out.bytes.into()
}

#[bench(args = STREAMS, setup = stream)]
fn next_unit(it: &mut Box<[u8]>) -> usize {
    let (mut rest, mut sum) = (&it[..], 0);
    while let Ok(Some(unit)) = moq_mux_core::next_unit(rest, true) {
        sum += unit.start();
        rest = &rest[unit.end()..];
    }
    sum
}

#[bench(args = STREAMS, setup = stream)]
fn split(it: &mut Box<[u8]>) -> usize {
    let (mut rest, mut sum) = (&it[..], 0);
    while let Ok(Some((unit, next))) = kodecs_h264::split_annex_b(rest, 1 << 24) {
        sum += unit.len();
        rest = next;
    }
    sum
}

/// What `split` did, and `next_unit` nearly. It takes three bytes at a time unless the third is zero.
fn find(bytes: &[u8]) -> Option<usize> {
    let mut at = 0;
    while bytes.len() - at > 2 {
        // SAFETY: the loop's condition says that three bytes are left, and `at` is at most the length.
        let [first, second, third] = unsafe { *bytes.as_ptr().add(at).cast::<[u8; 3]>() };
        if third > 1 {
            at += 3;
        } else if third == 1 && first == 0 && second == 0 {
            return Some(at);
        } else {
            at += if third == 1 { 3 } else { 1 };
        }
    }
    None
}

#[bench(args = STREAMS, setup = stream)]
fn next_unit_loop(it: &mut Box<[u8]>) -> usize {
    let (mut rest, mut sum) = (&it[..], 0);
    loop {
        let start = match rest {
            [0, 0, 1, ..] => 3,
            [0, 0, 0, 1, ..] => 4,
            _ => return sum,
        };
        let body = &rest[start..];
        let end = find(body).map_or(body.len(), |at| {
            at - usize::from(at > 0 && body[at - 1] == 0)
        });
        sum += start;
        rest = &body[end..];
    }
}

#[bench(args = STREAMS, setup = stream)]
fn split_loop(it: &mut Box<[u8]>) -> usize {
    let (mut rest, mut sum) = (&it[..], 0);
    while let Some(start) = find(rest) {
        let body = &rest[start + 3..];
        let (unit, next) = body.split_at(find(body).unwrap_or(body.len()));
        sum += unit.iter().rposition(|it| *it != 0).map_or(0, |it| it + 1);
        rest = next;
    }
    sum
}

fn main() {
    swole::main();
}
