//! Calls the translation as a recorder and a reader would.

use std::collections::HashMap;

use moq_archive::{
    Archive, Arrival, Ask, Cutter, Held, Key, Loader, Next, Policy, Prefix, Reader, Stage, Start,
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

/// However slow the store, a recorder never holds more than two objects of 100 bytes.
#[test]
fn a_cutter_waits_for_the_store() {
    let mut cutter = Cutter::new(Policy::new(10, 5, 50, 100));
    let push = |cutter: &mut Cutter, index, size| {
        let taken = cutter.push(Arrival::new(0, index, index, index, size));
        assert!(cutter.held() <= 200);
        taken
    };
    assert!(matches!(push(&mut cutter, 0, 101), Err(Held::TooLarge)));
    assert!(matches!(push(&mut cutter, 0, 80), Ok(false)));
    assert!(matches!(push(&mut cutter, 1, 80), Ok(true)));
    assert!(matches!(push(&mut cutter, 2, 80), Err(Held::Wait)));
    cutter.written();
    assert!(matches!(push(&mut cutter, 2, 80), Ok(true)));
}
