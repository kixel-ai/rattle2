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
    let recorded = include_str!("../../rattle/moq_mux_core/moq.txt");
    let mut count = 0;
    for (index, line) in recorded.lines().enumerate() {
        let mut parts = line.split(' ');
        let mut part = || parts.next().expect("three parts");
        let (name, hex, answer) = (part(), part(), part());
        // Miri would take hours for all.
        if name != target || cfg!(miri) && (index % 24 != 0 || hex.len() > 2 * 150) {
            continue;
        }
        let bytes: Box<[u8]> = (0..hex.len() / 2)
            .map(|it| u8::from_str_radix(&hex[2 * it..2 * it + 2], 16).expect("hexadecimal"))
            .collect();
        let hash = function(&bytes).iter().fold(1_u64, |hash, it| {
            hash.wrapping_mul(31).wrapping_add((*it).into())
        });
        assert_eq!(hash.to_string(), answer, "{line}");
        count += 1;
    }
    assert!(count >= if cfg!(miri) { 1 } else { 250 }, "{count}");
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
