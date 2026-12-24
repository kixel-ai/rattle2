//! Compares the translation with what moq-mux says, which `just record av1_sequence` wrote.

use av1_sequence::{Error, ObuHeader, SequenceHeader};

mod said;

#[test]
fn moq_mux_agrees() {
    let recorded = include_str!("../../../rattle/av1_sequence/moq.txt");
    let list = include_str!("miri/moq_mux_agrees.txt");
    for [line] in chosen::lines(list, &[[recorded]], chosen::of_script) {
        let [_, hex, answer] = line.split(' ').collect::<Vec<_>>()[..] else {
            panic!("{line} has other than 3 parts")
        };
        let unit: Box<[u8]> = (0..hex.len() / 2)
            .map(|it| u8::from_str_radix(&hex[2 * it..2 * it + 2], 16).expect("hexadecimal"))
            .collect();
        let header = SequenceHeader::parse(&unit);
        assert_eq!(
            said::hash(&header).to_string(),
            answer,
            "{line}\n{header:?}"
        );
    }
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
