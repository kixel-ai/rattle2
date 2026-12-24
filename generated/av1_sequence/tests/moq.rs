//! Compares the translation with what moq-mux says, which `just record av1_sequence` wrote.

use av1_sequence::{Error, ObuHeader, SequenceHeader};

mod said;

fn inputs() -> impl Iterator<Item = (Box<[u8]>, u64)> {
    include_str!("../../../rattle/av1_sequence/moq.txt")
        .lines()
        .map(|line| {
            let [_, hex, answer] = line.split(' ').collect::<Vec<_>>()[..] else {
                panic!("{line} has other than 3 parts")
            };
            let bytes = (0..hex.len() / 2)
                .map(|it| u8::from_str_radix(&hex[2 * it..2 * it + 2], 16).expect("hexadecimal"));
            (bytes.collect(), answer.parse().expect("a hash"))
        })
}

#[test]
fn moq_mux_agrees() {
    let mut count = 0;
    for (index, (unit, answer)) in inputs().enumerate() {
        count += 1;
        // Miri would take long for all.
        if cfg!(miri) && index % 24 != 5 {
            continue;
        }
        let header = SequenceHeader::parse(&unit);
        assert_eq!(said::hash(&header), answer, "{unit:02x?}\n{header:?}");
    }
    assert!(count > 100);
}

/// What a catalog needs of a clip that SVT-AV1 wrote, as a caller reads it.
#[test]
fn the_fields_are_public() {
    let unit = [
        0x0a, 0x0e, 0, 0, 0, 0x0c, 0xc4, 0xff, 0x67, 0x12, 0xbe, 0x54, 0x08, 0x08, 0x24, 0x30,
    ];
    let header = SequenceHeader::parse(&unit).expect("a header");
    assert_eq!(
        (header.max_frame_width, header.max_frame_height),
        (640, 360)
    );
    assert_eq!((header.profile, header.operating_points[0].level), (0, 1));
    let color = header.color;
    // BT.2020's matrix. The encoder left the other two unspecified.
    assert_eq!(
        (
            color.bit_depth,
            color.primaries,
            color.transfer,
            color.matrix
        ),
        (10, 2, 2, 9)
    );
    assert!(header.film_grain_params_present);
    assert_eq!(ObuHeader::parse(&unit), Ok(header.obu));
    assert_eq!(SequenceHeader::parse(&unit[..9]), Err(Error::Eof));
}
