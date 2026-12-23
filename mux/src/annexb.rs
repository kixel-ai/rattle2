//! H.264 and H.265 units, with start codes or with lengths.

pub use moq_mux_core::{
    Codec, NalError, StartCode, after_start_code, find_start_code, from_length_prefixed,
    is_config_record, rbsp, rbsp_prefix, to_length_prefixed,
};
use moq_mux_core::{Span, next_prefixed, next_sei, next_unit};

/// The units of a buffer, up to the first error.
fn iterate(
    data: &[u8],
    next: impl Fn(&[u8]) -> Result<Option<Span>, NalError>,
) -> impl Iterator<Item = Result<&[u8], NalError>> {
    let mut rest = Some(data);
    std::iter::from_fn(move || match next(rest?) {
        Ok(span) => {
            let (unit, behind) = crate::split(rest?, span?);
            rest = Some(behind);
            Some(Ok(unit))
        }
        Err(error) => {
            rest = None;
            Some(Err(error))
        }
    })
}

/// The units of a whole Annex B buffer, whose last one runs to its end.
pub fn units(data: &[u8]) -> impl Iterator<Item = Result<&[u8], NalError>> {
    iterate(data, |rest| next_unit(rest, true))
}

/// The units of the beginning of an Annex B stream, without the last one, which may go on.
pub fn complete_units(data: &[u8]) -> impl Iterator<Item = Result<&[u8], NalError>> {
    iterate(data, |rest| next_unit(rest, false))
}

/// Units that each have a big-endian length of `size` bytes ahead.
pub fn length_prefixed(data: &[u8], size: usize) -> impl Iterator<Item = Result<&[u8], NalError>> {
    iterate(data, move |rest| next_prefixed(rest, size))
}

/// The type and the payload of each message in the RBSP of an SEI unit, up to the first that is malformed.
pub fn sei_messages(rbsp: &[u8]) -> impl Iterator<Item = (u32, &[u8])> {
    let mut rest = rbsp;
    std::iter::from_fn(move || {
        let it = next_sei(rest)?;
        let (payload, behind) = crate::split(rest, it.payload());
        rest = behind;
        Some((it.kind(), payload))
    })
}
