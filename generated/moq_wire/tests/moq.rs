//! What messages of moq-net are as values. The inputs are moq-net's fixtures and fuzz regressions, and messages that its fuzz
//! targets read, as `interpreter.rs` has them.

use moq_wire::Decoded;

const CASES: &str = include_str!("../../../rattle/moq_wire/mir/cases.txt");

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
    for case in record::cases(CASES, "lite_cases") {
        let bytes: Box<[u8]> = case.input.get(2..).unwrap_or_default().into();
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
    assert!(cfg!(miri) || count > 100, "{count}");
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
    type Read = fn(u8, u8, &[u8]) -> Option<Decoded>;
    let lite: Read = |version, kind, bytes| moq_wire::lite(version % 7 + 1, kind % 33, bytes);
    let ietf: Read = |version, kind, bytes| {
        let version = match version {
            23 => 23,
            it => 18 + it % 3 * 2,
        };
        moq_wire::ietf(version, kind % 27, bytes)
    };
    let mut count = 0;
    let both = [("lite_cases", lite), ("ietf_cases", ietf)];
    let both = both.map(|(name, read)| record::cases(CASES, name).map(move |it| (read, it)));
    for (read, case) in both.into_iter().flatten() {
        let [version, kind, bytes @ ..] = &*case.input else {
            continue;
        };
        let Some(first) = read(*version, *kind, bytes) else {
            continue;
        };
        assert!(first.consumed() <= bytes.len());
        let Some(written) = first.written() else {
            continue;
        };
        let again: Box<[u8]> = written.into();
        let second = read(*version, *kind, &again).expect("it wrote a message");
        assert_eq!(second.consumed(), written.len(), "{}", case.line);
        assert_eq!(second.written(), Some(written), "{}", case.line);
        count += 1;
    }
    assert!(cfg!(miri) || count > 40, "{count}");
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
