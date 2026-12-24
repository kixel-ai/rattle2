//! What moq-mux keeps to itself about a sequence header.

use scuffle_av1::seq::SequenceHeaderObu;

/// Why there is no header.
#[derive(Debug, PartialEq, Eq)]
pub enum Unread {
    /// moq-mux fails.
    Unit,
    /// It goes on without one.
    Fields,
}

pub fn parse(unit: &[u8]) -> Result<SequenceHeaderObu, Unread> {
    match crate::codec::av1::import::parse_sequence_header(unit) {
        Ok(Some(it)) => Ok(it),
        Ok(None) => Err(Unread::Fields),
        Err(_) => Err(Unread::Unit),
    }
}

/// How many bits the width and the height have, in the header and in each frame's own size.
pub fn size_bits(unit: &[u8]) -> Option<(u32, u32)> {
    crate::codec::av1::import::frame_size_bits(unit)
}
