//! Calls the translation as a recorder and a reader would.

use std::collections::HashMap;

use moq_archive::{
    Archive, Arrival, Ask, Cutter, Fate, Held, Key, Loader, Name, Next, Policy, Prefix, Reader,
    Skips, Stage, Start,
};

/// Every name of up to two bytes, and a few more, has a segment of its own.
#[test]
fn names_come_back() {
    let bytes = || (0..=u8::MAX).step_by(if cfg!(miri) { 51 } else { 1 });
    let mut names: Vec<Vec<u8>> = bytes().map(|it| vec![it]).collect();
    names.extend(bytes().flat_map(|one| bytes().map(move |two| vec![one, two])));
    names.push(Vec::new());
    names.push(b".skips".to_vec());
    for folded in [false, true] {
        let mut segments = HashMap::new();
        for name in &names {
            let segment = moq_archive::encode_segment(name, folded);
            assert_eq!(
                moq_archive::decode_segment(&segment, folded).as_ref(),
                Some(name)
            );
            let folder = if folded {
                segment.to_ascii_lowercase()
            } else {
                segment
            };
            assert!(!folder.starts_with(b"."));
            assert_eq!(segments.insert(folder, name), None);
        }
    }
    assert!(matches!(moq_archive::parse(b".end"), Ok(Key::BroadcastEnd)));
    assert!(moq_archive::parse(b"a/b/end").is_err());
}

/// Whoever asks, and whatever the store says.
#[test]
fn a_loader_is_bounded() {
    let mut loader = Loader::new(2, 100, 8);
    let key = |group| Start::new(group, 0).ok().expect("a small number");
    let mut reading = Vec::new();
    let mut held = 0;
    for step in 0..500_u64 {
        let size = step * 37 % 130;
        match loader.ask(key(step), size, step % 5 == 0) {
            Ask::TooLarge => assert!(size > 100),
            Ask::Full => assert_eq!(loader.len(), 8),
            Ask::Wait | Ask::Ready => {}
        }
        match loader.next() {
            Next::Read(key) => reading.push(key),
            Next::Evict(_) | Next::Idle => {
                if !reading.is_empty() {
                    // Some objects are larger than the listing said.
                    held += u64::from(loader.loaded(reading.remove(0), step % 90));
                }
            }
        }
        assert!(reading.len() <= 3 && loader.loading() == reading.len() as u64);
        assert!(loader.used() <= 100 && loader.len() <= 8);
    }
    assert!(held > 10);
    // It keeps what is asked for again.
    let mut loader = Loader::new(1, 2, 8);
    for group in 0..2 {
        loader.ask(key(group), 1, false);
        assert!(matches!(loader.next(), Next::Read(_)) && loader.loaded(key(group), 1));
    }
    assert!(matches!(loader.ask(key(0), 1, false), Ask::Ready));
    assert!(matches!(loader.evict(), Some(key) if key.group() == 1));
}

/// A listing that is behind hides an end until all that is before it is listed.
#[test]
fn a_slow_store_shows_no_early_end() {
    let mut archive = Archive::new();
    assert!(archive.write_end(5).is_err());
    assert!(archive.write_info().is_ok());
    assert!(archive.write_media(4).is_ok());
    assert!(archive.write_broadcast_end().is_err());
    assert!(archive.write_end(3).is_err());
    assert!(archive.write_end(5).is_ok());
    assert!(archive.write_media(6).is_err());
    assert!(archive.write_broadcast_end().is_ok());
    let seen = |stage, reached| Prefix::new(stage, reached);
    assert!(archive.list(seen(Stage::TrackEnd, 4)).is_ok());
    assert!(archive.list(seen(Stage::Media, 4)).is_err());
    assert!(archive.open().is_ok());
    assert!(matches!(archive.refresh(), Reader::Following));
    assert!(archive.list(seen(Stage::BroadcastEnd, 4)).is_ok());
    assert!(matches!(archive.refresh(), Reader::Ended(5)));
}

/// Version 3, from frame 0: group 2 with an end at 9 and two frames, at 7 and 8, and groups 0 and 1 skipped.
#[test]
fn an_object_is_read_in_place() {
    let table = [
        3, 0, 1, 2, 1, 0, 0, 0, 0, 0, 0, 0, 9, 2, 7, 3, 8, 1, 1, 0, 1,
    ];
    let bytes: Box<[u8]> = [&table[..], b"abcd"].concat().into();
    let object = moq_archive::decode(&bytes, true).ok().expect("an object");
    assert_eq!((object.frame_start(), object.payload()), (0, table.len()));
    let entry = object.entry(0).expect("an entry");
    assert_eq!(
        (entry.sequence(), entry.end(), entry.frames()),
        (2, Some(9), 2)
    );
    let frame = object.frame(1).expect("a frame");
    assert_eq!(
        (frame.timestamp(), frame.start(), frame.len()),
        (Some(8), 3, 1)
    );
    let skip = object.skip(0).expect("a run");
    assert_eq!((skip.start(), skip.end()), (0, 2));
    assert!(object.is_recorded() && object.skip(1).is_none() && object.frame(2).is_none());
    assert!(moq_archive::decode(&bytes[..bytes.len() - 1], true).is_err());
}

/// What moq's objects say of their skips, and a skip record, make a hole's verdict.
#[test]
fn a_hole_is_judged() {
    let object = |bytes: &[u8]| moq_archive::decode(bytes, false).ok().expect("an object");
    // Group 2, and then group 9 after skipping 7 and 8. Then the first again, of version 2.
    let lower = object(&[3, 0, 1, 2, 0, 1, 0, 0]);
    let upper = object(&[3, 0, 1, 9, 0, 1, 0, 1, 7, 1]);
    let silent = object(&[2, 0, 1, 2, 0, 1, 0]);
    // Groups 4 and 5.
    let record = moq_archive::decode_skips(&[3, 1, 4, 1]).ok().expect("runs");
    let runs: Vec<_> = (0..record.len()).filter_map(|at| record.get(at)).collect();
    let mut skips = Skips::new(8);
    assert!(skips.record(&runs));
    let fates = |lower| {
        let verdict = skips.judge(3, 9, lower, Some(&upper));
        let fates = (0..10).map(|group| match verdict.fate(group) {
            Fate::Unknown => '?',
            Fate::Skipped(run) if run.start() <= group && group < run.end() => 's',
            Fate::Lost(run) if run.start() <= group && group < run.end() => 'l',
            _ => panic!("another run"),
        });
        fates.collect::<String>()
    };
    assert_eq!(fates(Some(&lower)), "???lsslss?");
    assert_eq!(fates(None), "???lsslss?");
    assert_eq!(fates(Some(&silent)), "??????????");
}

#[test]
fn only_a_key_is_written() {
    let object = Name::Object(Start::new(7, 3).ok().expect("small numbers"));
    let track = b"a/b".to_vec();
    let key = moq_archive::write_key(Key::Track {
        track,
        name: object,
    })
    .ok();
    let expected = b"a%2Fb/0000000000000000007-0000000000000000003";
    assert_eq!(key.as_deref(), Some(&expected[..]));
    assert!(matches!(
        moq_archive::parse(expected),
        Ok(Key::Track { track, name: Name::Object(start) })
            if track == b"a/b" && (start.group(), start.frame()) == (7, 3)
    ));
    for track in [vec![], vec![0xff]] {
        assert!(
            moq_archive::write_key(Key::Track {
                track,
                name: Name::End
            })
            .is_err()
        );
    }
    let skip = |sequence| {
        moq_archive::write_key(Key::Skip {
            track: b"a".to_vec(),
            sequence,
        })
    };
    assert!(skip((1 << 53) - 1).is_ok() && skip(1 << 53).is_err());
}

/// However slow the store, a recorder never holds more than two objects of 141 bytes.
#[test]
fn a_cutter_waits_for_the_store() {
    let mut cutter = Cutter::new(Policy::new(10, 5, 50, 141));
    let push = |cutter: &mut Cutter, index, payload| {
        let taken = cutter.push(Arrival::new(0, index, index, index, payload));
        assert!(cutter.held() <= 282);
        taken
    };
    assert!(matches!(push(&mut cutter, 0, 101), Err(Held::TooLarge)));
    assert!(matches!(push(&mut cutter, 0, 80), Ok(false)));
    assert!(matches!(push(&mut cutter, 1, 80), Ok(true)));
    assert!(matches!(push(&mut cutter, 2, 80), Err(Held::Wait)));
    cutter.written();
    assert!(matches!(push(&mut cutter, 2, 80), Ok(true)));
}

/// A publisher that sends nothing, at one time, for good.
#[test]
fn frames_of_nothing_fill_an_object() {
    let mut cutter = Cutter::new(Policy::new(10, 5, 50, 410));
    let mut taken = 0;
    while cutter.push(Arrival::new(0, taken, 0, 0, 0)).is_ok() {
        taken += 1;
        assert!(cutter.frames() <= 10);
    }
    assert_eq!(taken, 20);
}
