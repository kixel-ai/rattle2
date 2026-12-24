//! One pass over a track with either codec, for the benchmarks.

use crate::tracks::{Frame, LEVEL};
use flate2::{Compress, Compression, Decompress, FlushCompress, FlushDecompress, Status};
use std::hint::black_box;

#[derive(Clone, Copy, Debug)]
pub enum By {
    Ours,
    /// With a new codec for each group, as moq-net does.
    OursNew,
    ZlibRs,
    ZlibRsNew,
    /// What safe Rust calls.
    Model,
    ModelNew,
}

/// Writes each frame, and gives how many bytes that is.
pub fn deflate(by: By, frames: &[Frame], times: usize) -> usize {
    let mut total = 0;
    match by {
        By::Model | By::ModelNew => {
            let mut codec = rattle_model::Encoder::new();
            for it in (0..times).flat_map(|_| frames) {
                if it.is_first {
                    if matches!(by, By::ModelNew) {
                        codec = rattle_model::Encoder::new();
                    }
                    codec.reset();
                }
                let sent = codec.frame(&it.plain).expect("it compresses");
                total += black_box(sent).len();
            }
        }
        By::Ours | By::OursNew => {
            let mut codec = flate::Encoder::new();
            for it in (0..times).flat_map(|_| frames) {
                if it.is_first {
                    if matches!(by, By::OursNew) {
                        codec = flate::Encoder::new();
                    }
                    codec.reset();
                }
                total += black_box(codec.frame(&it.plain)).len();
            }
        }
        By::ZlibRs | By::ZlibRsNew => {
            let mut codec = Compress::new(Compression::new(LEVEL), false);
            for it in (0..times).flat_map(|_| frames) {
                if it.is_first {
                    if matches!(by, By::ZlibRsNew) {
                        codec = Compress::new(Compression::new(LEVEL), false);
                    }
                    codec.reset();
                }
                // As much as moq allows for any frame of this size.
                let len = it.plain.len();
                let mut out =
                    Vec::with_capacity(len + (len >> 3) + (len >> 8) + (len >> 9) + 13 + 4);
                let status = codec.compress_vec(&it.plain, &mut out, FlushCompress::Sync);
                assert!(matches!(status, Ok(Status::Ok)) && out.len() < out.capacity());
                out.truncate(out.len() - 4);
                total += black_box(out).len();
            }
        }
    }
    total
}

/// Reads what zlib-rs sent, and gives how many bytes that is.
pub fn inflate(by: By, frames: &[Frame], times: usize) -> usize {
    let mut total = 0;
    match by {
        By::Model | By::ModelNew => {
            let mut codec = rattle_model::Decoder::new();
            for it in (0..times).flat_map(|_| frames) {
                if it.is_first {
                    if matches!(by, By::ModelNew) {
                        codec = rattle_model::Decoder::new();
                    }
                    codec.reset();
                }
                let frame = codec.frame(&it.sent, it.plain.len()).expect("a frame");
                total += black_box(frame).iter().map(|it| it.len()).sum::<usize>();
            }
        }
        By::Ours | By::OursNew => {
            let mut codec = flate::Decoder::new();
            for it in (0..times).flat_map(|_| frames) {
                if it.is_first {
                    if matches!(by, By::OursNew) {
                        codec = flate::Decoder::new();
                    }
                    codec.reset();
                }
                let mut segments = codec.frame(&it.sent, it.plain.len()).expect("a frame");
                let segments = std::iter::from_fn(|| segments.next());
                total += segments.map(|it| black_box(it).len()).sum::<usize>();
            }
        }
        By::ZlibRs | By::ZlibRsNew => {
            let mut codec = Decompress::new(false);
            for it in (0..times).flat_map(|_| frames) {
                if it.is_first {
                    if matches!(by, By::ZlibRsNew) {
                        codec = Decompress::new(false);
                    }
                    codec.reset(false);
                }
                let mut out = Vec::with_capacity(it.plain.len());
                for input in [&it.sent[..], &[0, 0, 255, 255]] {
                    let status = codec.decompress_vec(input, &mut out, FlushDecompress::Sync);
                    assert!(matches!(status, Ok(Status::Ok)));
                }
                assert_eq!(out.len(), it.plain.len());
                total += black_box(out).len();
            }
        }
    }
    total
}
