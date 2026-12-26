//! What `rattle/kuic_provider` promises of keys that are gone, and of the comparison of tokens.

use stand_ins::provider::{is_same, seal};

/// Nothing may leave in the clear, so all of it is wiped, the header too.
#[test]
fn a_missing_key_wipes_the_packet() {
    for len in [0, 1, 15, 16, 17, 1200] {
        let mut packet = vec![5; len];
        // No entry has the number 0.
        seal(0, 0, 0, &mut packet, len.min(10));
        assert_eq!(packet, vec![0; len]);
    }
}

#[test]
fn it_compares_all_bytes() {
    let one: [u8; 16] = std::array::from_fn(|at| (at * 37) as u8);
    assert!(is_same(one, one) && is_same([0; 16], [0; 16]) && is_same([255; 16], [255; 16]));
    for at in 0..16 {
        for bit in 0..8 {
            let mut other = one;
            other[at] ^= 1 << bit;
            assert!(!is_same(one, other) && !is_same(other, one));
            // The same difference twice doesn't cancel out.
            other[(at + 1) % 16] ^= 1 << bit;
            assert!(!is_same(one, other));
        }
    }
}
