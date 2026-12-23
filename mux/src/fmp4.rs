//! Fragmented MP4.

use moq_mux_core::Fragment;
pub use moq_mux_core::{
    BoxHeader, Defaults, Edit, EditEntry, EditOverflow, EditProblem, FragmentError, Track,
};

use crate::time::Timestamp;

/// A sample of a fragment.
#[derive(Clone, Copy)]
pub struct Frame<'a> {
    pub payload: &'a [u8],
    /// When it is shown.
    pub at: Timestamp,
    /// How long it is shown, if known.
    pub duration: Option<Timestamp>,
    /// Always false for audio.
    pub is_keyframe: bool,
}

/// The samples of a fragment, in the order that they decode. No two share a byte.
///
/// If `shown` is there, the sample that is shown first is shown then. Without it, the fragment's own times count.
pub fn frames(
    data: &[u8],
    shown: Option<Timestamp>,
    track: Track,
) -> Result<impl ExactSizeIterator<Item = Frame<'_>>, FragmentError> {
    let fragment = Fragment::read(data, shown, track)?;
    Ok((0..fragment.len()).map(move |index| {
        #[expect(
            clippy::expect_used,
            reason = "Rattle proved that each index below `len` has one"
        )]
        let sample = fragment.sample(index).expect("a sample");
        Frame {
            payload: crate::split(data, sample.payload()).0,
            at: sample.at(),
            duration: sample.duration(),
            is_keyframe: sample.is_keyframe(),
        }
    }))
}
