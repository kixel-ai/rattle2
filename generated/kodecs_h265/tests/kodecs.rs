//! Compares the translation with what the real `kodecs-h265` answers, which `just record kodecs_h265` wrote.

use kodecs_h265::{Nalu, ParseError, Parser, Units, stream};

/// FNV-1a, as in `parity/kodecs`.
fn hash(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, it| {
        (hash ^ u64::from(*it)).wrapping_mul(0x100_0000_01b3)
    })
}

fn inputs() -> impl Iterator<Item = (Box<[u8]>, u64)> {
    include_str!("../../../rattle/kodecs_h265/kodecs.txt")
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
fn real_h265_agrees() {
    let mut count = 0;
    for (index, (bytes, answer)) in inputs().enumerate() {
        count += 1;
        // Miri would take hours for all.
        if cfg!(miri) && (index % 8 != 4 || bytes.len() > 400) {
            continue;
        }
        assert_eq!(hash(stream(&bytes).bytes()), answer, "{bytes:02x?}");
    }
    assert!(count > 100);
}

/// As a caller would, with the first stream of kodecs' tests.
#[test]
fn h265_sets_come_before_slices() {
    let (bytes, _) = inputs().next().expect("a stream");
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
                assert!(parser.parse_slice(&nalu).is_ok_and(|it| !it.is_dependent()));
                assert!(matches!(
                    early.parse_slice(&nalu),
                    Err(ParseError::MissingPps(0))
                ));
                slices += 1;
            }
            _ => {}
        }
    }
    assert!(slices > 0 && parser.vps(0).is_some() && parser.pps(0).is_some());
    assert!(parser.sps(1).is_none());
}

#[test]
fn a_unit_over_the_budget_is_refused() {
    assert!(matches!(Nalu::new(&[66, 1, 1], 2), Err(ParseError::Budget)));
}
