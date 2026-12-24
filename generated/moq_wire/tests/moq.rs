//! Compares the translation with the answers of moq-net, kixel-net and kio, which `just record moq_wire` wrote. The inputs are
//! moq-net's fixtures and fuzz regressions, and messages that its fuzz targets read.

use moq_wire::Decoded;

const RECORDED: &str = include_str!("../../../rattle/moq_wire/moq.txt");

struct Case {
    target: &'static str,
    /// A block of its own, so that a sanitizer sees a read past the end.
    bytes: Box<[u8]>,
    answer: u64,
}

fn cases() -> impl Iterator<Item = Case> {
    let lines = RECORDED.lines().enumerate();
    // Miri would take hours for all.
    let lines = lines.filter(|(index, line)| !cfg!(miri) || (index % 24 == 0 && line.len() < 150));
    lines.map(|(_, line)| {
        let mut parts = line.split(' ');
        let mut part = || parts.next().expect("three parts");
        let (target, hex, answer) = (part(), part(), part());
        let bytes = (0..hex.len() / 2)
            .map(|it| u8::from_str_radix(&hex[2 * it..2 * it + 2], 16).expect("hexadecimal"))
            .collect();
        Case {
            target,
            bytes,
            answer: answer.parse().expect("a number"),
        }
    })
}

#[test]
fn real_crates_agree() {
    for case in cases() {
        let function = match case.target {
            "lite" => moq_wire::lite_cases,
            "ietf" => moq_wire::ietf_cases,
            "announces" => moq_wire::announces_cases,
            "clock" => moq_wire::clock_cases,
            "ledger" => moq_wire::ledger_cases,
            "paths" => moq_wire::paths_cases,
            "times" => moq_wire::times_cases,
            "codes" => moq_wire::codes_cases,
            "objects" => moq_wire::objects_cases,
            "options" => moq_wire::options_cases,
            "ranges" => moq_wire::ranges_cases,
            "requests" => moq_wire::requests_cases,
            "adverts" => moq_wire::adverts_cases,
            "sessions" => moq_wire::sessions_cases,
            other => panic!("{other} is new"),
        };
        assert_eq!(
            function(&case.bytes),
            case.answer,
            "{} {:?}",
            case.target,
            case.bytes
        );
    }
}

/// A message that leaves the crate as a value and comes back is the one that `lite` keeps inside.
#[test]
fn values_cross() {
    use moq_wire::{Kind, Version};
    let versions = [
        Version::Lite01,
        Version::Lite02,
        Version::Lite03,
        Version::Lite04,
        Version::Lite05,
        Version::Lite06,
        Version::Lite07,
    ];
    let kinds = [
        (13, Kind::Group),
        (17, Kind::Probe),
        (18, Kind::Datagram),
        (25, Kind::AuthError),
    ];
    let mut count = 0;
    for case in cases().filter(|it| it.target == "lite") {
        let bytes: Box<[u8]> = case.bytes.get(2..).unwrap_or_default().into();
        for (number, version) in (1..).zip(versions) {
            for (kind, it) in kinds {
                let whole = moq_wire::lite(number, kind, &bytes);
                let value = moq_wire::read(version, it, &bytes).ok();
                assert_eq!(
                    value.as_ref().map(|it| it.consumed),
                    whole.as_ref().map(|it| it.consumed())
                );
                if let (Some(value), Some(whole)) = (value, whole) {
                    let written = moq_wire::write(version, value.message).ok();
                    assert_eq!(written.as_deref(), whole.written());
                    count += 1;
                }
            }
        }
    }
    assert!(cfg!(miri) || count > 1000, "{count}");
}

/// No more bytes of a datagram can arrive, so one that is cut off isn't short.
#[test]
fn a_datagram_is_whole() {
    use moq_wire::{Kind, ReadError, Version, read};
    let short = |kind| read(Version::Lite07, kind, &[]).err();
    assert!(matches!(short(Kind::Datagram), Some(ReadError::Invalid)));
    assert!(matches!(short(Kind::Group), Some(ReadError::Short)));
}

/// What it wrote, it reads as the same message, which is proven for some messages only.
#[test]
fn messages_come_back() {
    let read = |target: &str, version: u8, kind: u8, bytes: &[u8]| -> Option<Decoded> {
        match target {
            "lite" => moq_wire::lite(version % 7 + 1, kind % 33, bytes),
            _ => moq_wire::ietf(
                if version == 23 {
                    23
                } else {
                    18 + version % 3 * 2
                },
                kind % 27,
                bytes,
            ),
        }
    };
    let mut count = 0;
    for case in cases().filter(|it| matches!(it.target, "lite" | "ietf")) {
        let [version, kind, bytes @ ..] = &*case.bytes else {
            continue;
        };
        let Some(first) = read(case.target, *version, *kind, bytes) else {
            continue;
        };
        assert!(first.consumed() <= bytes.len());
        let Some(written) = first.written() else {
            continue;
        };
        let again: Box<[u8]> = written.into();
        let second = read(case.target, *version, *kind, &again).expect("it wrote a message");
        assert_eq!(
            second.consumed(),
            written.len(),
            "{} {:?}",
            case.target,
            case.bytes
        );
        assert_eq!(
            second.written(),
            Some(written),
            "{} {:?}",
            case.target,
            case.bytes
        );
        count += 1;
    }
    assert!(cfg!(miri) || count > 900);
}

#[test]
fn unknown_versions_and_kinds() {
    let bytes = [0; 8];
    assert!(moq_wire::lite(0, 1, &bytes).is_none());
    assert!(moq_wire::lite(8, 1, &bytes).is_none());
    assert!(moq_wire::lite(7, 33, &bytes).is_none());
    assert!(moq_wire::ietf(19, 0, &bytes).is_none());
    assert!(moq_wire::ietf(22, 27, &bytes).is_none());
    assert!(moq_wire::announces(0, &bytes).is_none());
}
