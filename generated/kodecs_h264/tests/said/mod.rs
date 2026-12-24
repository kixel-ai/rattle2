//! All that the translation says of a stream, as text, to compare with what `parity/kodecs_syntax` has `kodecs-h264` say.

use std::fmt::Write;

use kodecs_h264::{Nalu, NaluType, Parser, Sps, SpsMetadata};

#[path = "../../../sorted.rs"]
mod sorted;

pub use sorted::{hash, sorted};

/// The most bytes of a unit.
pub const MAX_BYTES: usize = 1 << 24;

/// A line for each unit, with the parameter sets that the parser then has.
pub fn stream(bytes: &[u8]) -> String {
    let mut out = String::new();
    let mut parser = Parser::new(MAX_BYTES);
    let mut stream = bytes;
    loop {
        if let Ok(Some((nal, rest))) = Nalu::next(stream, MAX_BYTES) {
            self::nal(&nal, rest.len(), &mut out);
        }
        let (unit, rest) = parser.next(stream);
        stream = rest;
        let budget = parser.max_nal_bytes();
        writeln!(out, "{unit:?} {} {budget}", rest.len()).expect("room");
        if let Ok(None) = unit {
            return sorted(&out);
        }
        for sps in (0..=255).filter_map(|id| parser.sps(id)) {
            write!(out, "{} {:?} ", sps.id, sps.check_decoder_scope()).expect("room");
        }
        for pps in (0..=255).filter_map(|id| parser.pps(id)) {
            write!(out, "{} {:?} ", pps.id, pps.scaling).expect("room");
        }
    }
}

fn nal(nal: &Nalu, left: usize, out: &mut String) {
    let Nalu { header, payload } = nal;
    write!(
        out,
        "{header:?} {} {} {left} ",
        header.type_.value(),
        hash(payload)
    )
    .expect("room");
    let (rbsp, whole) = kodecs_h264::unescape_prefix(payload);
    let mut escaped = Vec::new();
    kodecs_h264::escape(&rbsp, &mut escaped);
    let all = kodecs_h264::unescape(payload, 1000).map(|it| it.len());
    write!(out, "{} {whole} {} {all:?} ", hash(&rbsp), hash(&escaped)).expect("room");
    if header.type_ == NaluType::Sps {
        let unit = [&[0x67], *payload].concat();
        let (sps, metadata) = (
            Sps::parse(&unit, MAX_BYTES),
            SpsMetadata::parse(&unit, MAX_BYTES),
        );
        write!(out, "{sps:?} {metadata:?} ").expect("room");
    }
}
