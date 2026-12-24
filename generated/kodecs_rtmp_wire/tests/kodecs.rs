//! Compares the translation with what the real `kodecs-rtmp` answers, which `just record kodecs_rtmp_wire` wrote.

use kodecs_rtmp_wire::{amf0, chunks, handshake, serializer};

/// FNV-1a, as in `parity/kodecs`.
fn hash(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, it| {
        (hash ^ u64::from(*it)).wrapping_mul(0x100_0000_01b3)
    })
}

#[test]
fn real_rtmp_agrees() {
    let mut counts = [0; 4];
    for (index, line) in include_str!("../../../rattle/kodecs_rtmp_wire/kodecs.txt")
        .lines()
        .enumerate()
    {
        let [name, hex, answer] = line.split(' ').collect::<Vec<_>>()[..] else {
            panic!("{line} has other than 3 parts")
        };
        let (target, ours): (_, fn(&[u8]) -> u64) = match name {
            "amf0" => (0, |it| hash(amf0(it).bytes())),
            "handshake" => (1, |it| handshake(it).map_or(0, |it| hash(it.bytes()))),
            "chunks" => (2, |it| hash(chunks(it).bytes())),
            "serializer" => (3, |it| hash(serializer(it).bytes())),
            _ => panic!("{name} isn't known"),
        };
        counts[target] += 1;
        // Miri would take hours for all.
        if cfg!(miri) && (index % 12 != 0 || hex.len() > 2 * 400) {
            continue;
        }
        let bytes: Box<[u8]> = (0..hex.len() / 2)
            .map(|it| u8::from_str_radix(&hex[2 * it..2 * it + 2], 16).expect("hexadecimal"))
            .collect();
        assert_eq!(ours(&bytes).to_string(), answer, "{line}");
    }
    assert!(counts.iter().all(|it| *it > 20), "{counts:?}");
}
