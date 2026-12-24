//! Compares the translation with the answers of moq-msf and moq-mux, which `just record moq_msf` wrote, and has the rules that
//! those answers don't show.

use moq_msf::{Entry, Packaging, Reason, Refused, Wired};

const RECORDED: &str = include_str!("../../../rattle/moq_msf/moq.txt");

#[test]
fn the_real_crates_agree() {
    for (index, line) in RECORDED.lines().enumerate() {
        // Miri would take hours for all.
        if cfg!(miri) && (index % 14 != 0 || line.len() > 150) {
            continue;
        }
        let parts: Vec<_> = line.split(' ').collect();
        let [target, hex, answer] = parts[..] else {
            panic!("{line} hasn't three parts");
        };
        // A block of its own, so that a sanitizer sees a read past the end.
        let bytes: Box<[u8]> = (0..hex.len() / 2)
            .map(|it| u8::from_str_radix(&hex[2 * it..2 * it + 2], 16).expect("hexadecimal"))
            .collect();
        let function = match target {
            "tracks" => moq_msf::tracks_cases,
            "inits" => moq_msf::inits_cases,
            "values" => moq_msf::values_cases,
            other => panic!("{other} is new"),
        };
        assert_eq!(function(&bytes).to_string(), answer, "{line}");
    }
}

/// What the recorded hashes are of.
#[test]
fn answers_are_text() {
    let answer = moq_msf::run_tracks(
        b"a/b\nv\t=a/c\tloc\t=video\t=vp8\t\t\t\t\t\t\t2000\nv\t\tnew\t=caption\t\t\t\t\t\t\t\t",
    );
    assert_eq!(
        answer,
        "fit yes\ntext v\ncontainer unknown\nbroadcast \nframerate none\nsamplerate none\nchannels none\ninterval none\n"
    );
}

fn entry(id: &str, kind: &str, data: &str) -> Entry {
    Entry {
        id: id.into(),
        kind: kind.into(),
        data: data.into(),
    }
}

fn wired(data: Option<&str>, reference: Option<&str>) -> Wired {
    Wired {
        data: data.map(Into::into),
        reference: reference.map(Into::into),
    }
}

/// Which rule a catalog breaks. The recorded answers only say that it does.
#[test]
fn a_refusal_names_its_rule() {
    let good = || entry("a", "inline", "AAAA");
    let cases = [
        (
            vec![good(), good()],
            wired(None, None),
            Reason::DuplicateEntry,
            1,
        ),
        (
            vec![good()],
            wired(None, Some("b")),
            Reason::MissingEntry,
            0,
        ),
        (
            vec![entry("a", "url", "AAAA")],
            wired(None, Some("a")),
            Reason::UnknownEntry,
            0,
        ),
        (
            vec![good()],
            wired(Some("AAAB"), Some("a")),
            Reason::Conflict,
            0,
        ),
    ];
    for (entries, track, reason, at) in cases {
        let refused = moq_msf::read(entries, vec![track]).err();
        assert!(refused.is_some_and(
            |Refused {
                 reason: it,
                 at: index,
             }| it == reason && index == at
        ));
    }
    let same = moq_msf::read(vec![good()], vec![wired(Some("AAAA"), Some("a"))]);
    assert!(same.is_ok_and(|it| it == [Some("AAAA".to_string())]));
}

/// Tracks that share an entry each count all of it, up to 32 MiB. What is over that is written, and isn't read again.
#[test]
fn init_data_is_bounded() {
    // Miri would take hours for the copies.
    if cfg!(miri) {
        return;
    }
    let shared = "A".repeat(1 << 19);
    for (more, is_read) in [("", true), ("B", false)] {
        let mut all = vec![Some(shared.clone()); 64];
        all.extend([None, Some(more.to_string())]);
        let written = moq_msf::write(all.clone());
        assert_eq!(written.entries.len(), 2);
        let read = moq_msf::read(written.entries, written.tracks);
        assert_eq!(read.as_ref().ok() == Some(&all), is_read);
        if let Err(Refused { reason, at }) = read {
            assert!(reason == Reason::TooMuchInit && at == 65);
        }
    }
}

#[test]
fn sizes_are_bounded() {
    assert!(moq_msf::fits(1 << 20) && !moq_msf::fits((1 << 20) + 1));
    let mut all = vec![(true, Packaging::Loc); 256];
    // Neither counts.
    all.extend([(false, Packaging::Loc), (true, Packaging::Mpeg2ts)]);
    assert!(moq_msf::renditions_fit(all.clone()));
    all.push((true, Packaging::Unknown));
    assert!(!moq_msf::renditions_fit(all));
}
