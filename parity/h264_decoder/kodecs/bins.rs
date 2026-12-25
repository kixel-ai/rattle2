//! The arithmetic decoding engine of kodecs-h264's decoder, which keeps it private. `patch.sh` puts this module into the one that
//! has the engine.

use super::{ALIGN, Arith};

/// The engine.
#[derive(Clone, Copy)]
pub struct Bins<'a>(Arith<'a>);

impl std::fmt::Debug for Bins<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Bins")
            .field("offset", &self.offset())
            .field("range", &self.range())
            .finish()
    }
}

impl<'a> Bins<'a> {
    /// At a byte.
    pub fn start(data: &'a [u8], at: usize) -> Option<Self> {
        Arith::start(data, at).ok().map(Self)
    }

    /// From its registers.
    pub fn resume(data: &'a [u8], consumed: usize, offset: u64, range: u64) -> Self {
        Self(Arith::at(data, consumed, offset, range))
    }

    /// How many bits it has taken.
    pub fn consumed(&self) -> usize {
        self.0.consumed()
    }

    /// `codIOffset`.
    pub fn offset(&self) -> u64 {
        self.0.value >> ALIGN
    }

    /// `codIRange`.
    pub fn range(&self) -> u64 {
        self.0.range >> ALIGN
    }

    /// `DecodeDecision`.
    #[inline(always)]
    pub fn decision(&mut self, ctx: &mut u8) -> bool {
        self.0.decision(ctx)
    }

    /// `DecodeBypass`.
    #[inline(always)]
    pub fn bypass(&mut self) -> bool {
        self.0.bypass()
    }

    /// `DecodeTerminate`.
    #[inline]
    pub fn terminate(&mut self) -> bool {
        self.0.terminate()
    }

    /// The suffix of a UEGk code.
    #[inline]
    pub fn exp_golomb(&mut self, k: u32) -> Option<u32> {
        self.0.exp_golomb(k).ok()
    }
}
