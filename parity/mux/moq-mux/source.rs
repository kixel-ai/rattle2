//! Below `container/source.rs`, so that a source can have what moq-mux learns from a keyframe, without one.

use super::ExportSource;

/// Leaves the frames as they are.
pub(crate) fn plain(source: &mut ExportSource) {
    source.transform = None;
}

/// As a keyframe says how large the pictures are.
pub(crate) fn resolve(source: &mut ExportSource) {
    source.video_dimensions = Some((640, 360));
}
