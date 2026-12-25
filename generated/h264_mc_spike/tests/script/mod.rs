//! What a few bytes ask of motion compensation. `parity/h264_decoder` asks kodecs-h264 the same.

use h264_mc_spike::{Block, Write};

/// How far apart the rows of the source start: a picture of 16 by 16, and 32 more samples on each side.
pub const STRIDE: usize = 80;

pub struct Case {
    pub is_chroma: bool,
    /// The block's place in the picture.
    pub x: usize,
    pub y: usize,
    pub width: usize,
    pub height: usize,
    pub across: u8,
    pub down: u8,
    pub average: bool,
    pub dst_stride: usize,
    pub src: Vec<u8>,
    /// What is there before.
    pub dst: Vec<u8>,
}

impl Case {
    /// The first nine bytes choose the block and the kind of its samples, and the rest are a seed.
    pub fn new(bytes: &[u8]) -> Self {
        let at = |it: usize| usize::from(bytes.get(it).copied().unwrap_or(0));
        let is_chroma = at(0) % 2 == 1;
        let size = |it: usize| (if is_chroma { 2 } else { 4 }) << (it % 3);
        let (width, height) = (size(at(1)), size(at(2)));
        let fractions = if is_chroma { 8 } else { 4 };
        let mut state = bytes
            .iter()
            .skip(9)
            .fold(0x9e37_79b9_7f4a_7c15, |it, byte| {
                (it ^ u64::from(*byte)).wrapping_mul(0x5851_f42d_4c95_7f2d)
            });
        let kind = at(8) % 3;
        let mut sample = || {
            state = state
                .wrapping_mul(0x5851_f42d_4c95_7f2d)
                .wrapping_add(0x1405_7b7e_f767_814f);
            let it = (state >> 40) as u8;
            match kind {
                0 => it,
                // The least and the most, for which the filters overshoot the most.
                1 => 255 * (it & 1),
                _ => 120 + it % 16,
            }
        };
        let dst_stride = width + at(6) % 5;
        Self {
            is_chroma,
            x: at(6) % 16,
            y: at(7) % 16,
            width,
            height,
            across: (at(3) % fractions) as u8,
            down: (at(4) % fractions) as u8,
            average: at(5) % 2 == 1,
            dst_stride,
            src: (0..STRIDE * STRIDE).map(|_| sample()).collect(),
            dst: (0..(height - 1) * dst_stride + width)
                .map(|_| sample())
                .collect(),
        }
    }

    /// The block's first integer sample in the source.
    pub fn first(&self) -> usize {
        (self.y + 32) * STRIDE + self.x + 32
    }

    /// What ours writes, with vectors and without.
    pub fn ours(&self) -> Vec<u8> {
        let block = Block {
            dst_stride: self.dst_stride,
            src_stride: STRIDE,
            at: if self.is_chroma {
                self.first()
            } else {
                self.first() - 2 * STRIDE - 2
            },
            width: self.width,
            height: self.height,
        };
        let kernels = if self.is_chroma {
            [h264_mc_spike::chroma, h264_mc_spike::scalar_chroma]
        } else {
            [h264_mc_spike::luma, h264_mc_spike::scalar_luma]
        };
        let [ours, scalar] = kernels.map(|kernel| {
            let mut dst = self.dst.clone();
            let write = if self.average {
                Write::Average
            } else {
                Write::Put
            };
            assert!(kernel(
                &mut dst,
                &self.src,
                block,
                self.across,
                self.down,
                write
            ));
            dst
        });
        assert_eq!(ours, scalar);
        ours
    }
}
