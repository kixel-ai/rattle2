//! All that the translation says of a stream, as text, to compare with what `parity/kodecs` has `kodecs-h265` say.

use std::fmt::Write;

use kodecs_h265::{Nalu, Parser, SliceHeader, Sps, Units, Vps};

pub mod long;
#[path = "../../../sorted.rs"]
mod sorted;

pub use sorted::{hash, sorted};

/// The most bytes of a unit.
pub const MAX_BYTES: usize = 1 << 24;

/// A line for each unit, with the ids of the parameter sets that the parser then has.
pub fn stream(bytes: &[u8]) -> String {
    let mut out = String::new();
    let mut parser = Parser::new(MAX_BYTES);
    let mut independent = None;
    let mut units = Units::new(bytes);
    loop {
        match units.next(MAX_BYTES) {
            Ok(Some(nalu)) => unit(&nalu, &mut parser, &mut independent, &mut out),
            Ok(None) => break,
            Err(error) => {
                write!(out, "{error:?}").expect("room");
                break;
            }
        }
        let vps: Vec<_> = (0..=16).filter(|id| parser.vps(*id).is_some()).collect();
        let sps: Vec<_> = (0..=16).filter(|id| parser.sps(*id).is_some()).collect();
        let pps: Vec<_> = (0..=64).filter(|id| parser.pps(*id).is_some()).collect();
        write!(out, " {vps:?} {sps:?} {pps:?}").expect("room");
        out.push('\n');
    }
    sorted(&out)
}

pub fn unit(
    nalu: &Nalu,
    parser: &mut Parser,
    independent: &mut Option<SliceHeader>,
    out: &mut String,
) {
    let (kind, layer, temporal_id) = (nalu.kind(), nalu.layer(), nalu.temporal_id());
    write!(out, "{kind} {layer} {temporal_id} {} ", hash(nalu.data())).expect("room");
    match kind {
        32 => {
            let stored = parser.parse_vps(nalu);
            let stored = stored.map(|id| parser.vps(id).expect("it is stored"));
            write!(out, "{:?} {stored:?}", Vps::parse(nalu))
        }
        33 => {
            let stored = parser.parse_sps(nalu);
            let stored = stored.map(|id| parser.sps(id).expect("it is stored"));
            let derived = stored.clone();
            let derived = derived.map(|it| (it.clone().visible_rectangle(), it.max_dpb_size()));
            let (whole, short) = (Sps::parse(nalu), Sps::parse_without_vui(nalu));
            write!(out, "{whole:?} {short:?} {stored:?} {derived:?}")
        }
        34 => {
            let stored = parser.parse_pps(nalu);
            let stored = stored.map(|id| parser.pps(id).expect("it is stored"));
            write!(out, "{stored:?}")
        }
        kind if nalu.is_slice() => {
            let header = parser.parse_slice(nalu);
            write!(out, "{kind} {header:?}").expect("room");
            if let Ok(mut header) = header {
                if !header.dependent_slice_segment_flag {
                    *independent = Some(header);
                } else if let Some(from) = independent {
                    header.inherit(from);
                    write!(out, " {header:?}").expect("room");
                }
            }
            Ok(())
        }
        _ => Ok(()),
    }
    .expect("room");
}
