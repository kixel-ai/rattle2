//! Compares the translation with what the real `kodecs-h265` answers, which `just record kodecs_h265` wrote.

use kodecs_h265::{Nalu, ParseError, Parser, SliceHeader, Sps, Units};
use said::long::{PREFIX, escape, header, header_of, sets};

mod said;

const CASES: &str = include_str!("../../../rattle/kodecs_h265/mir/cases.txt");

/// The shortest stream of only good units, with each set and a slice.
fn first() -> Box<[u8]> {
    let mut inputs = record::every(CASES, "stream").map(|it| it.input);
    let is_whole = |bytes: &[u8]| {
        let mut parser = Parser::new(1 << 20);
        let mut units = Units::new(bytes);
        let mut slices = 0;
        while let Ok(Some(nalu)) = units.next(1 << 20) {
            let is_good = match nalu.kind() {
                32 => parser.parse_vps(&nalu) == Ok(0),
                33 => parser.parse_sps(&nalu) == Ok(0),
                34 => parser.parse_pps(&nalu) == Ok(0),
                0..=31 => {
                    slices += 1;
                    let header = parser.parse_slice(&nalu);
                    header.is_ok_and(|it| !it.dependent_slice_segment_flag)
                }
                _ => true,
            };
            if !is_good {
                return false;
            }
        }
        slices > 0 && parser.vps(0).is_some()
    };
    inputs
        .find(|it| is_whole(it))
        .expect("a stream with a slice")
}

/// All that kodecs says of a stream, of which `stream_cases` answers another hash.
#[test]
fn stream() {
    record::replay(CASES, "stream", |bytes| {
        said::hash(said::stream(bytes).as_bytes())
    });
}

/// As a caller would, with one of kodecs' streams.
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

/// A parser that has the sets of `long`.
fn with_sets(max_bytes: usize) -> Parser {
    let bytes = sets();
    let mut parser = Parser::new(max_bytes);
    let mut units = Units::new(&bytes);
    let sps = units.next(1 << 20).expect("a unit").expect("an SPS");
    assert_eq!(parser.parse_sps(&sps), Ok(0));
    let pps = units.next(1 << 20).expect("a unit").expect("a PPS");
    assert_eq!(parser.parse_pps(&pps), Ok(0));
    parser
}

/// An IDR slice with this payload, which has its escapes.
fn parse(parser: &mut Parser, payload: &[u8]) -> Result<SliceHeader, ParseError> {
    let unit = [&[19 << 1, 1], payload].concat();
    parser.parse_slice(&Nalu::new(&unit, usize::MAX).expect("a unit"))
}

/// All of a payload without its escapes, up to the first place that is wrong, and how many bytes came before each escape.
fn unescape_whole(payload: &[u8]) -> (Vec<u8>, Vec<usize>) {
    let (mut out, mut escapes, mut zeros) = (Vec::new(), Vec::new(), 0);
    for (i, byte) in payload.iter().enumerate() {
        if zeros == 2 && *byte <= 3 {
            if *byte != 3 || payload.get(i + 1).is_some_and(|it| *it > 3) {
                break;
            }
            escapes.push(out.len());
            zeros = 0;
            continue;
        }
        out.push(*byte);
        zeros = if *byte == 0 { zeros + 1 } else { 0 };
    }
    (out, escapes)
}

/// What a header from `header_of` says once its payload is damaged after its first fields, if one unescapes all of it.
fn expected(
    whole: &SliceHeader,
    (bytes, align): &(Vec<u8>, usize),
    payload: &[u8],
) -> Result<SliceHeader, ParseError> {
    let end = payload
        .iter()
        .rposition(|it| *it != 0)
        .map_or(0, |it| it + 1);
    let (out, escapes) = unescape_whole(&payload[..end]);
    let Some(last) = out.get(align / 8) else {
        return Err(ParseError::Eof);
    };
    let rest = last << (align % 8);
    if rest != 0x80 {
        let one = rest & 0x80 != 0;
        return Err(ParseError::Invalid(if one {
            "alignment_bit_equal_to_zero"
        } else {
            "alignment_bit_equal_to_one"
        }));
    }
    let data = &out[bytes.len()..];
    let mut bits = data.iter().enumerate();
    if !bits.any(|(i, it)| if i == 0 { it & 0x7f != 0 } else { *it != 0 }) {
        let missing = "slice segment header without slice data";
        return Err(ParseError::Invalid(missing));
    }
    let mut header = whole.clone();
    let before = escapes.iter().filter(|it| **it <= bytes.len());
    header.n_emulation_prevention_bytes = before.count() as u32;
    Ok(header)
}

/// Escapes and what is forbidden, at each place around the end of a prefix, in the header and in the data after it.
#[test]
fn a_cut_changes_no_answer() {
    let mut parser = with_sets(1 << 20);
    let runs: [&[u8]; 14] = [
        &[0, 0, 0],
        &[0, 0, 1],
        &[0, 0, 2],
        &[0, 0, 3, 0],
        &[0, 0, 3, 1],
        &[0, 0, 3, 2],
        &[0, 0, 3, 3],
        &[0, 0, 3, 4],
        &[0, 0, 3, 0, 0, 3, 0, 0, 3],
        &[0, 0, 3, 0, 0, 3, 0x80],
        &[0, 0, 3, 0, 0, 0],
        &[0, 0, 0x80],
        &[0x80],
        &[0, 0x80, 0, 0],
    ];
    let zeros = [0, 0, 3].repeat(PREFIX);
    let mut tails = vec![vec![], vec![0x80], vec![0xff; 600], zeros.clone()];
    for end in [&[1][..], &[4], &[0, 1], &[0, 0, 1], &[0, 0, 3, 1]] {
        tails.push([&zeros[..], end].concat());
    }
    let (mut fine, mut wrong) = (0, 0);
    let limits: &[usize] = if cfg!(miri) {
        &[PREFIX]
    } else {
        &[PREFIX, 2 * PREFIX]
    };
    for limit in limits {
        // Long before it, right around it and after it.
        for length in [
            100,
            limit - 4,
            limit - 3,
            limit - 2,
            limit - 1,
            *limit,
            limit + 1,
            limit + 40,
        ] {
            let made = header_of(length);
            let whole = parse(&mut parser, &[&made.0[..], &[0xff]].concat()).expect("a header");
            assert_eq!(whole.header_bit_size, 16 + 8 * length as u32);
            for at in limit - 4..=limit + 2 {
                for run in runs {
                    for (index, tail) in tails.iter().enumerate() {
                        if cfg!(miri)
                            && !(at + 7 * index + 31 * run.len() + length).is_multiple_of(151)
                        {
                            continue;
                        }
                        // The run overwrites what is there, and zeros lead from a short header to it.
                        let mut payload = made.0.clone();
                        let filler = [0, 0, 3].iter().cycle();
                        payload.extend(filler.take(at.saturating_sub(length)));
                        payload.truncate(at.max(length));
                        let kept = payload.split_off(at);
                        payload.extend(run);
                        payload.extend(kept.iter().skip(run.len()));
                        payload.extend(tail);
                        let said = parse(&mut parser, &payload);
                        assert_eq!(said, expected(&whole, &made, &payload), "{payload:02x?}");
                        *if said.is_ok() { &mut fine } else { &mut wrong } += 1;
                    }
                }
            }
        }
    }
    assert!(fine > 0 && wrong > 0);
}

/// Up to the most entry points and the longest extension, whose bytes need escapes.
#[test]
fn a_long_header_is_read_whole() {
    let mut parser = with_sets(1 << 20);
    for (count, length) in [
        (0, 0),
        (0, 256),
        (60, 0),
        (61, 7),
        (127, 0),
        (255, 0),
        (255, 256),
    ] {
        let entries: Vec<u32> = (0..count).map(|it| it % 3 * 0x101).collect();
        let (mut bytes, _) = header(&entries, &vec![0; length]);
        let size = bytes.len();
        bytes.extend([0xff; 5000]);
        let said = parse(&mut parser, &escape(&bytes)).expect("a header");
        assert_eq!(said.entry_point_offset_minus1, entries);
        assert_eq!(said.header_bit_size, 16 + 8 * size as u32);
        let escapes = escape(&bytes[..size]).len() - size;
        assert_eq!(said.n_emulation_prevention_bytes, escapes as u32);
        // It ends inside the header, which no larger prefix changes.
        let cut = &escape(&bytes[..size - 1]);
        let cut = [&cut[..], &[0, 0, 2], &[0xff; 5000]].concat();
        if length == 0 && count > 0 {
            assert!(parse(&mut parser, &cut).is_err());
        }
    }
}

/// The parser reads only the start of a slice that is longer than a `BitReader` can be.
#[test]
#[cfg_attr(miri, ignore = "it takes 256 MiB")]
fn a_huge_slice_has_a_header() {
    let mut parser = with_sets(usize::MAX);
    let mut payload = header_of(300).0;
    payload.resize(0x1000_0001, 0xff);
    let said = parse(&mut parser, &payload).expect("a header");
    assert_eq!(said.header_bit_size, 16 + 8 * 300);
}
