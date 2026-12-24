//! Compares the translation with what the real `kodecs-h264` answers, which `just record kodecs_h264` wrote.

use kodecs_h264::{Error, Nalu, NaluType, Parser, Unit};

mod said;

const RECORDED: &str = include_str!("../../../rattle/kodecs_h264/kodecs.txt");

/// The stream of a line, and what kodecs says of it.
fn input(line: &str) -> (Box<[u8]>, u64) {
    let [_, hex, answer] = line.split(' ').collect::<Vec<_>>()[..] else {
        panic!("{line} has other than 3 parts")
    };
    let bytes = (0..hex.len() / 2)
        .map(|it| u8::from_str_radix(&hex[2 * it..2 * it + 2], 16).expect("hexadecimal"));
    (bytes.collect(), answer.parse().expect("a hash"))
}

fn first() -> Box<[u8]> {
    input(RECORDED.lines().next().expect("a stream")).0
}

#[test]
fn real_h264_agrees() {
    let list = include_str!("miri/real_h264_agrees.txt");
    for [line] in chosen::lines(list, &[[RECORDED]], chosen::of_script) {
        let (bytes, answer) = input(line);
        let said = said::stream(&bytes);
        assert_eq!(said::hash(said.as_bytes()), answer, "{bytes:02x?}\n{said}");
    }
}

/// As a caller would, with the first stream of kodecs' tests.
#[test]
fn slices_need_their_sets() {
    let bytes = first();
    let mut parser = Parser::new(said::MAX_BYTES);
    let mut stream = &bytes[..];
    let mut slices = 0;
    while let (Ok(Some(unit)), rest) = parser.next(stream) {
        if let Unit::Slice { header, .. } = &unit {
            slices += 1;
            let pps = parser.pps(header.pps_id).expect("its PPS");
            let sps = parser.sps(pps.sps_id).expect("its SPS");
            assert!(header.first_mb_in_slice < sps.width_mbs * sps.height_mbs);
            let Ok(Some((nal, _))) = Nalu::next(stream, said::MAX_BYTES) else {
                panic!("a slice is a unit")
            };
            let unit = [&[0x65], nal.payload].concat();
            let mut early = Parser::new(said::MAX_BYTES);
            assert_eq!(early.parse(&unit), Err(Error::Missing));
        }
        stream = rest;
    }
    assert!(slices > 0);
}

/// The fields are public, so a caller can say anything in them.
#[test]
fn any_sps_can_be_checked() {
    let bytes = first();
    let mut parser = Parser::new(said::MAX_BYTES);
    let mut stream = &bytes[..];
    let mut sps = loop {
        match parser.next(stream) {
            (Ok(Some(Unit::Sps(sps))), _) => break sps,
            (Ok(Some(_)), rest) => stream = rest,
            (other, _) => panic!("{other:?} before an SPS"),
        }
    };
    (sps.width_mbs, sps.height_mbs) = (u32::MAX, u32::MAX);
    assert_eq!(sps.check_decoder_scope(), Err(Error::Level));
}

#[test]
fn a_unit_over_the_budget_is_refused() {
    assert_eq!(Nalu::new(&[0x67, 1, 1], 2), Err(Error::Budget));
    assert_eq!(NaluType::new(0xe7), NaluType::Sps);
}
