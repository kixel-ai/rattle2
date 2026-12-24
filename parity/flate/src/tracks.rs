//! moq's tracks with what zlib-rs sends for them, for the benchmarks.

use crate::compare::deflated;
use crate::frames;

pub struct Frame {
    /// The first of its group.
    pub is_first: bool,
    pub plain: Vec<u8>,
    /// As zlib-rs sends it, at moq's level.
    pub sent: Vec<u8>,
}

pub struct Track {
    pub name: &'static str,
    pub frames: Vec<Frame>,
}

/// moq-net's level.
pub const LEVEL: u32 = 6;

pub fn tracks() -> Vec<Track> {
    frames::tracks().into_iter().map(track).collect()
}

/// Groups of tiny frames, and frames that are far larger than a window.
pub fn extremes() -> Vec<Track> {
    frames::extremes().into_iter().map(track).collect()
}

fn track((name, groups): (&'static str, Vec<frames::Group>)) -> Track {
    Track {
        name,
        frames: groups
            .into_iter()
            .flat_map(|group| {
                let sent = deflated(LEVEL, &group);
                let pairs = group.into_iter().zip(sent).enumerate();
                pairs.map(|(at, (plain, sent))| Frame {
                    is_first: at == 0,
                    plain,
                    sent,
                })
            })
            .collect(),
    }
}

impl Track {
    /// As `rattle/flate/flate_bench` reads it.
    pub fn bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        let number = |out: &mut Vec<u8>, it: usize| {
            out.extend(u32::try_from(it).expect("a small number").to_le_bytes());
        };
        for it in &self.frames {
            number(&mut out, it.is_first.into());
            for part in [&it.plain, &it.sent] {
                number(&mut out, part.len());
                out.extend(part);
            }
        }
        out
    }
}
