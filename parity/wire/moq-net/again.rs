//! Reads a message and writes it again with moq-net's own code, as `rattle/moq_wire` does with the port, so that `just
//! rs-bench` can compare what that costs. `../patch.sh` makes this a module of it.

use crate::coding::{Decode, Decoder, Encode, Encoder, Form};
use crate::{ietf, lite};

/// How many bytes the message had, and what it was written as.
pub type Again = Option<(usize, Option<Vec<u8>>)>;

fn again<'a, M, V>(bytes: &'a [u8], version: V) -> Again
where
    M: Decode<'a, V> + Encode<V>,
    V: Copy + Into<Form>,
{
    let mut r = Decoder::new(bytes, version.into());
    let message = M::decode(&mut r, version).ok()?;
    let mut written = Vec::new();
    let result = message.encode(&mut Encoder::new(&mut written, version.into()), version);
    Some((
        bytes.len() - r.remaining(),
        result.is_ok().then_some(written),
    ))
}

/// The messages of moq-lite-06 that `fuzz::Messages` has, by their numbers in `rattle/moq_wire/src/lite.rt`.
pub fn lite(kind: u8, bytes: &[u8]) -> Again {
    let version = lite::Version::Lite06;
    match kind {
        6 => again::<lite::Subscribe, _>(bytes, version),
        10 => again::<lite::SubscribeUpdate, _>(bytes, version),
        12 => again::<lite::SubscribeResponse, _>(bytes, version),
        13 => again::<lite::Group, _>(bytes, version),
        16 => again::<lite::TrackInfo, _>(bytes, version),
        _ => None,
    }
}

/// The same of moq-transport's draft 22, by their numbers in `rattle/moq_wire/src/ietf.rt`.
pub fn ietf(kind: u8, bytes: &[u8]) -> Again {
    let version = ietf::Version::Draft22;
    match kind {
        11 => again::<ietf::Subscribe, _>(bytes, version),
        12 => again::<ietf::SubscribeOk, _>(bytes, version),
        19 => again::<ietf::GroupHeader, _>(bytes, version),
        _ => None,
    }
}
