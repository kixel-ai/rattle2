//! Compares this crate with the answers of moq-mux, which `just record moq_mux_core` wrote. It runs the script of the core, but here
//! each call crosses from safe Rust.

mod api;
#[expect(
    clippy::manual_is_multiple_of,
    reason = "the file is Rattle too, which has no `is_multiple_of`"
)]
#[path = "../../rattle/moq_mux_core/src/cases.rt"]
mod cases;

use rattle_mux::av1::ObuError;

fn agrees(target: &str, function: fn(&[u8]) -> Vec<u8>) {
    let recorded = include_str!("../../rattle/moq_mux_core/mir/cases.txt");
    record::replay(recorded, &format!("{target}_cases"), |bytes| {
        function(bytes).iter().fold(1, |hash, it| {
            hash.wrapping_mul(31).wrapping_add((*it).into())
        })
    });
}

#[test]
fn mux_annexb() {
    agrees("annexb", cases::annexb);
}

#[test]
fn mux_av1() {
    agrees("av1", cases::av1);
}

#[test]
fn mux_fmp4() {
    agrees("fmp4", cases::fmp4);
}

#[test]
fn mux_times() {
    agrees("times", cases::times);
}

/// The units are all the bytes, in order, up to one that is cut off.
#[test]
fn mux_av1_units() {
    let stream = [0x12, 0, 0x0a, 2, 7, 8, 0x32, 9, 1];
    let units: Vec<_> = rattle_mux::av1::units(&stream).map(Result::ok).collect();
    assert_eq!(units, [Some(&stream[..2]), Some(&stream[2..6])]);
    let too_large = [0x0a, 0xff, 0xff, 0xff, 0xff, 0x7f];
    let units: Vec<_> = rattle_mux::av1::units(&too_large).collect();
    assert!(matches!(units[..], [Err(ObuError::SizeTooLarge)]));
}
