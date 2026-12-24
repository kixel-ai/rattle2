//! Compares the translation with what the real `kodecs-h265` answers, which `just record kodecs_h265` wrote.

use kodecs_h265::{Nalu, ParseError, Parser, Sps, Units};

mod said;

const RECORDED: &str = include_str!("../../../rattle/kodecs_h265/kodecs.txt");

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
fn real_h265_agrees() {
    let list = include_str!("miri/real_h265_agrees.txt");
    for [line] in chosen::lines(list, &[[RECORDED]], chosen::of_script) {
        let (bytes, answer) = input(line);
        let said = said::stream(&bytes);
        assert_eq!(said::hash(said.as_bytes()), answer, "{bytes:02x?}\n{said}");
    }
}

/// As a caller would, with the first stream of kodecs' tests.
#[test]
fn h265_sets_come_before_slices() {
    let bytes = first();
    let mut units = Units::new(&bytes);
    let mut parser = Parser::new(1 << 20);
    let mut early = Parser::new(1 << 20);
    let mut slices = 0;
    while let Ok(Some(nalu)) = units.next(1 << 20) {
        match nalu.kind() {
            32 => assert!(matches!(parser.parse_vps(&nalu), Ok(0))),
            33 => assert!(matches!(parser.parse_sps(&nalu), Ok(0))),
            34 => assert!(matches!(parser.parse_pps(&nalu), Ok(0))),
            0..=31 => {
                let header = parser.parse_slice(&nalu).expect("a header");
                assert!(!header.dependent_slice_segment_flag);
                let pps = parser.pps(header.pic_parameter_set_id).expect("its PPS");
                let sps = parser.sps(pps.seq_parameter_set_id).expect("its SPS");
                assert!(header.segment_address < sps.pic_size_in_ctbs_y);
                assert_eq!(early.parse_slice(&nalu), Err(ParseError::MissingPps(0)));
                slices += 1;
            }
            _ => {}
        }
    }
    assert!(slices > 0 && parser.vps(0).is_some() && parser.pps(0).is_some());
    assert!(parser.sps(1).is_none());
}

/// The fields are public, so a caller can say anything in them.
#[test]
fn any_sps_has_a_window() {
    let bytes = first();
    let mut units = Units::new(&bytes);
    let mut sps = loop {
        let nalu = units.next(1 << 20).expect("a unit").expect("an SPS");
        if nalu.kind() == 33 {
            break Sps::parse(&nalu).expect("a valid one");
        }
    };
    assert_eq!(
        sps.pic_size_in_ctbs_y,
        sps.pic_width_in_ctbs_y * sps.pic_height_in_ctbs_y
    );
    sps.conf_win_left_offset = u32::MAX;
    sps.conf_win_bottom_offset = u32::MAX;
    sps.chroma_array_type = 200;
    sps.pic_size_in_samples_y = u32::MAX;
    sps.profile_tier_level.general_level_idc = 255;
    let shown = sps.clone().visible_rectangle();
    assert_eq!((shown.min.x, shown.max.y), (u32::MAX, 0));
    assert_eq!(sps.max_dpb_size(), 6);
}

#[test]
fn a_unit_over_the_budget_is_refused() {
    assert!(matches!(Nalu::new(&[66, 1, 1], 2), Err(ParseError::Budget)));
}
