use super::*;
use alloc::string::ToString;
use alloc::vec;

const SOURCE: &str = "mod a;\n\nfn main() -> u8 {\n    0\n}\n";

fn entries(paths: &[&str]) -> Vec<Option<String>> {
    let entries = paths.iter().map(|it| Some((*it).to_owned()));
    entries.map(|it| it.filter(|it| !it.is_empty())).collect()
}

#[test]
fn a_driver_runs_each_entry_by_its_number() {
    let text = driver(SOURCE, "c", &entries(&["c::a::f", "", "c::g"])).unwrap();
    assert!(text.starts_with("mod a;\n\nfn snek_own_main() -> u8 {\n    0\n}\n"));
    assert!(
        text.contains("crate::a::f(it.as_slice())") && text.contains("crate::g(it.as_slice())")
    );
    // One that a commit lacks leaves its number unused, so that the others keep theirs.
    let arms: Vec<_> = text
        .lines()
        .filter(|it| it.contains(" => snek_bench_"))
        .collect();
    let expected = [0, 2].map(|it| format!("        {it} => snek_bench_{it}(count, inputs),"));
    assert_eq!(arms, expected);
    assert_eq!(text.matches("fn main()").count(), 1);
    assert!(!text.contains("ENTRIES"));
}

#[test]
fn a_driver_refuses_what_it_does_not_know() {
    let own = entries(&["c::f"]);
    assert_eq!(driver("fn main() {\n}\n", "c", &own), Err(Error::Mains(0)));
    let twice = format!("{SOURCE}{SOURCE}");
    assert_eq!(driver(&twice, "c", &own), Err(Error::Mains(2)));
    for path in ["cc::f", "f", "c"] {
        let refused = Err(Error::Outside(path.to_owned()));
        assert_eq!(driver(SOURCE, "c", &entries(&[path])), refused);
    }
}

#[test]
fn a_total_is_of_each_answer_in_its_order() {
    let total_of = |answers: &[u64]| {
        let mix = |all: u64, it: &u64| (all ^ it).wrapping_mul(1_099_511_628_211);
        answers.iter().fold(0, mix)
    };
    assert_eq!(
        total("00ff 7\n\n1").err(),
        Some(Error::Answer(String::new()))
    );
    assert_eq!(total("00ff 7\n01 9\n"), Ok(total_of(&[7, 9])));
    assert_ne!(total("7\n9\n"), total("9\n7\n"));
    assert_eq!(total("stuck\n"), Err(Error::Answer("stuck".to_owned())));
}

#[test]
fn a_cost_is_of_one_pass_alone() {
    let line = |program, entry, cost, total| Measured {
        program,
        entry,
        cost: Cost {
            cost,
            elapsed: None,
        },
        total,
    };
    assert_eq!(
        measured("0 0 1 150 100 5\n1 3 4 500 100 6\n"),
        Ok(vec![line(0, 0, 50, 5), line(1, 3, 100, 6)])
    );
    let timed = Measured {
        cost: Cost {
            cost: 40,
            elapsed: Some(15),
        },
        ..line(1, 0, 0, 9)
    };
    assert_eq!(measured("1 0 2 100 20 9 40 10\n"), Ok(vec![timed]));
    // A count that is missing, one below that of no pass, no passes, and what isn't a line at all.
    for wrong in [
        "0 0 1  100 5",
        "0 0 1 99 100 5",
        "0 0 0 9 1 5",
        "killed",
        "0 0 1 2 1 5 6",
        "0 0 1 2 1 5 6 7",
        "0 0 1 2 1 5 7 6 1",
    ] {
        assert_eq!(
            measured(wrong),
            Err(Error::Line(wrong.to_owned())),
            "{wrong}"
        );
    }
}

/// An executable with these segments: their kinds, addresses and sizes.
fn executable(segments: &[(u32, u64, u64)], start: u64) -> Vec<u8> {
    let mut bytes = b"\x7fELF\x02\x01".to_vec();
    bytes.resize(64, 0);
    bytes[24..32].copy_from_slice(&start.to_le_bytes());
    bytes[32..40].copy_from_slice(&64_u64.to_le_bytes());
    bytes[54..56].copy_from_slice(&56_u16.to_le_bytes());
    bytes[56..58].copy_from_slice(&u16::try_from(segments.len()).unwrap().to_le_bytes());
    for (kind, address, size) in segments {
        let mut segment = [0; 56];
        segment[..4].copy_from_slice(&kind.to_le_bytes());
        segment[16..24].copy_from_slice(&address.to_le_bytes());
        segment[40..48].copy_from_slice(&size.to_le_bytes());
        bytes.extend(segment);
    }
    bytes
}

#[test]
fn a_grown_executable_starts_in_a_new_segment_and_goes_on_where_it_did() {
    let number = |bytes: &[u8]| {
        let mut own = [0; 8];
        own[..bytes.len()].copy_from_slice(bytes);
        u64::from_le_bytes(own)
    };
    let before = executable(
        &[(1, 0x40_0000, 0x1234), (4, 0, 0), (1, 0x60_0000, 0x10)],
        0x40_0100,
    );
    let after = grown(&before).unwrap();
    let start = number(&after[24..32]);
    // It overlaps nothing that was there.
    assert_eq!(start, 0x60_1000);
    let segment = &after[64 + 56..][..56];
    assert_eq!((number(&segment[..4]), number(&segment[4..8])), (1, 5));
    let field = |at: usize| number(&segment[at..at + 8]);
    let (offset, size) = (usize::try_from(field(8)).unwrap(), 34);
    assert_eq!((field(16), field(32), field(40)), (start, size, size));
    assert_eq!(offset % 4096, 0);
    let stub = &after[offset..];
    assert_eq!(stub.len(), 34);
    let jump = i32::from_le_bytes(stub[30..].try_into().unwrap());
    let target = start
        .checked_add(size)
        .unwrap()
        .checked_add_signed(i64::from(jump));
    assert_eq!((stub[29], target), (0xe9, Some(0x40_0100)));
    // All else is as it was.
    for (at, byte) in before
        .iter()
        .enumerate()
        .filter(|it| !(24..32).contains(&it.0))
    {
        assert!((120..176).contains(&at) || after[at] == *byte, "{at}");
    }
}

#[test]
fn only_a_whole_executable_with_a_note_grows() {
    let whole = executable(&[(1, 0x40_0000, 0x10), (4, 0, 0)], 0x40_0000);
    assert!(grown(&whole).is_ok());
    for end in 0..whole.len() {
        assert!(grown(&whole[..end]).is_err(), "{end}");
    }
    let refused = [
        executable(&[(1, 0x40_0000, 0x10)], 0x40_0000),
        executable(&[(1, u64::MAX, 0x10), (4, 0, 0)], 0),
        executable(&[(1, u64::MAX - 1, 1), (4, 0, 0)], 0),
        executable(&[(1, 0x1_0000_0000_0000, 0x10), (4, 0, 0)], 0x40_0000),
        b"#!/bin/sh\n".to_vec(),
    ];
    for it in refused {
        let why = grown(&it).unwrap_err().to_string();
        assert!(why.starts_with("the executable "), "{why}");
    }
}

fn names(of: &[&str]) -> Vec<String> {
    of.iter().map(|it| (*it).to_owned()).collect()
}

fn pairs(of: &[[&str; 2]]) -> Vec<[String; 2]> {
    of.iter().map(|it| it.map(str::to_owned)).collect()
}

#[test]
fn a_port_is_beside_its_own_original() {
    let known = names(&[
        "f[1/port]",
        "f[1/moq]",
        "f[2/moq]",
        "f[2/port]",
        "g",
        "h",
        "ff[3/port]",
    ]);
    assert_eq!(
        paired(&known, &pairs(&[["f[*/port]", "f[*/moq]"], ["g", "h"]])),
        Ok(pairs(&[
            ["f[1/port]", "f[1/moq]"],
            ["f[2/port]", "f[2/moq]"],
            ["g", "h"]
        ]))
    );
}

#[test]
fn a_port_without_its_original_is_refused() {
    let known = names(&["f[1/port]", "f[1/moq]", "f[2/port]"]);
    let alone = Error::Alone("f[2/port]".to_owned(), "f[2/moq]".to_owned());
    assert_eq!(
        paired(&known, &pairs(&[["f[*/port]", "f[*/moq]"]])),
        Err(alone)
    );
    let missing = Error::NoSuch("g[*]".to_owned());
    assert_eq!(
        paired(&known, &pairs(&[["g[*]", "f[*/moq]"]])),
        Err(missing)
    );
    // The start and the end don't share a letter.
    assert!(paired(&names(&["aba"]), &pairs(&[["ab*ba", "x"]])).is_err());
}
