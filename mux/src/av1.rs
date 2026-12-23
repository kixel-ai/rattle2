//! AV1's open bitstream units.

pub use moq_mux_core::{Lead, ObuError, Splitter, TemporalUnit, is_av1c, lead};

/// The last sequence header of a temporal unit, which is the one that counts.
pub fn sequence_header(data: &[u8]) -> Option<&[u8]> {
    moq_mux_core::find_sequence_header(data).map(|span| crate::split(data, span).0)
}

/// The complete units that the bytes begin with, up to the first error.
pub fn units(data: &[u8]) -> impl Iterator<Item = Result<&[u8], ObuError>> {
    let mut rest = Some(data);
    std::iter::from_fn(move || match moq_mux_core::next_obu(rest?) {
        Ok(len) => {
            let (unit, behind) = rest?.split_at_checked(len?)?;
            rest = Some(behind);
            Some(Ok(unit))
        }
        Err(error) => {
            rest = None;
            Some(Err(error))
        }
    })
}
