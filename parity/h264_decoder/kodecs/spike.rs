//! What `parity/h264_decoder` calls of kodecs-h264's decoder, which keeps it private. `patch.sh` adds this to its crate.

pub use crate::decode::cabac::bins::Bins;
use crate::decode::mc::{Block, Filter, Kernels, PAD, Plane, Set, Write, interpolate};

/// The sets of kernels that this CPU runs.
#[derive(Debug)]
pub struct Motion(Kernels);

/// A picture with its edges repeated around it.
#[derive(Debug, Clone)]
pub struct Picture(Plane);

impl Picture {
    /// Takes these samples, which are `width + 64` a row.
    pub fn new(width: usize, height: usize, samples: &[u8]) -> Self {
        let mut plane = Plane::new(width, height);
        plane.data.copy_from_slice(samples);
        Self(plane)
    }
}

fn write(average: bool) -> Write {
    if average { Write::Average } else { Write::Put }
}

impl Motion {
    /// The kernels of this set, if the CPU has them.
    pub fn new(set: Set) -> Option<Self> {
        Kernels::new(set).map(Self)
    }

    /// A block at a place in the picture, displaced by quarters of a sample.
    #[inline]
    #[expect(clippy::too_many_arguments, reason = "a block's geometry")]
    pub fn luma(
        &self,
        dst: &mut [u8],
        stride: usize,
        picture: &Picture,
        x: usize,
        y: usize,
        [w, h]: [usize; 2],
        mv: [i32; 2],
        average: bool,
    ) {
        interpolate(
            &self.0,
            write(average),
            dst,
            stride,
            &picture.0,
            Block { x, y, w, h },
            mv,
        );
    }

    /// One filter, whose footprint starts at `origin`.
    #[inline]
    #[expect(clippy::too_many_arguments, reason = "a block's geometry")]
    pub fn filter(
        &self,
        filter: Filter,
        dst: &mut [u8],
        stride: usize,
        src: &[u8],
        origin: usize,
        src_stride: usize,
        size: [usize; 2],
        average: bool,
    ) {
        self.0.filter(
            filter,
            write(average),
            dst,
            stride,
            src,
            origin,
            src_stride,
            size,
        );
    }

    /// Both planes of chroma.
    #[inline]
    #[expect(clippy::too_many_arguments, reason = "a block's geometry")]
    pub fn chroma(
        &self,
        dst: [&mut [u8]; 2],
        stride: usize,
        src: [&[u8]; 2],
        at: usize,
        src_stride: usize,
        size: [usize; 2],
        fraction: [u8; 2],
        average: bool,
    ) {
        self.0.chroma(
            write(average),
            dst,
            stride,
            src,
            at,
            src_stride,
            size,
            fraction,
        );
    }
}

/// How far the padding goes.
pub const PADDING: usize = PAD;
