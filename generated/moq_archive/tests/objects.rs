//! Calls the translation as a recorder and a reader would.

use moq_archive::{
    Ask, Deadline, Fate, Group, Invalid, Key, Limits, Listed, Loader, Name, Next, Object, Rejected,
    Retention, Run, Start, Track, Unit, decode, decode_skips, encode_skips, parse, write_key,
};

fn start(group: u64, frame: u64) -> Start {
    Start::new(group, frame).expect("small numbers")
}

fn places(starts: &[Start]) -> Vec<(u64, u64)> {
    starts.iter().map(|it| (it.group(), it.frame())).collect()
}

fn run(start: u64, end: u64) -> Run {
    Run { start, end }
}

fn listed(group: u64, frame: u64, modified: u64) -> Listed {
    Listed {
        start: start(group, frame),
        modified,
    }
}

/// Group 4, group 6 with an end, and groups 1, 2 and 5 skipped.
fn object() -> Object {
    let unit = |timestamp, len| Unit { timestamp, len };
    Object {
        frame_start: 0,
        groups: vec![
            Group {
                sequence: 4,
                end: None,
                frames: vec![unit(Some(30), 2), unit(Some(31), 0)],
            },
            Group {
                sequence: 6,
                end: Some(50),
                frames: vec![unit(Some(40), 3)],
            },
        ],
        skips: Some(vec![run(1, 3), run(5, 6)]),
    }
}

#[test]
fn what_is_written_is_read_back() {
    let bytes = object().encode(true).expect("it is valid");
    let whole: Box<[u8]> = [&bytes[..], b"abcde"].concat().into();
    let table = decode(&whole, true).expect("its own");
    assert_eq!((table.frame_start(), table.payload()), (0, bytes.len()));
    let entries: Vec<_> = (0..).map_while(|at| table.entry(at)).collect();
    let entries: Vec<_> = entries
        .iter()
        .map(|it| (it.sequence, it.end, it.frames))
        .collect();
    assert_eq!(entries, [(4, None, 2), (6, Some(50), 1)]);
    let frames: Vec<_> = (0..).map_while(|at| table.frame(at)).collect();
    let frames: Vec<_> = frames
        .iter()
        .map(|it| (it.timestamp, it.start, it.len))
        .collect();
    assert_eq!(
        frames,
        [(Some(30), 0, 2), (Some(31), 2, 0), (Some(40), 2, 3)]
    );
    let runs: Vec<_> = (0..).map_while(|at| table.skip(at)).collect();
    assert_eq!(runs, [run(1, 3), run(5, 6)]);
    assert!(decode(&bytes, true).is_err(), "it has no payloads");

    let record = encode_skips(&runs).expect("they are valid");
    assert_eq!(decode_skips(&record).expect("its own").runs, runs);
}

#[test]
fn an_object_that_no_reader_takes_is_not_written() {
    assert_eq!(object().encode(false), Err(Invalid::Timing));
    let mut again = object();
    again.groups[1].sequence = 4;
    assert_eq!(again.encode(true), Err(Invalid::Sequence));
    let mut far = object();
    far.groups[1].sequence = 1 << 53;
    assert_eq!(far.encode(true), Err(Invalid::Id));
    let mut skipped = object();
    skipped.skips = Some(vec![run(4, 5)]);
    assert!(skipped.encode(true).is_err());
    assert_eq!(encode_skips(&[]), Err(Invalid::Empty));
    assert_eq!(
        encode_skips(&[run(3, 5), run(4, 6)]),
        Err(Invalid::Sequence)
    );
}

/// A recorder keeps media for 10 after newer media took its place, and its last skip record for good.
#[test]
fn only_what_is_too_old_is_pruned() {
    let mut retention = Retention::new(10, 0);
    retention.closed(start(0, 0), 1, 100);
    assert_eq!(retention.due(), None);
    retention.closed(start(2, 0), 2, 105);
    assert_eq!(retention.skip(0, 105), Some(0));
    assert_eq!(retention.skip(2, 105), Some(1));
    assert_eq!(retention.due(), Some(115));
    assert!(retention.prune(114).objects.is_empty());
    let gone = retention.prune(115);
    assert_eq!((places(&gone.objects), gone.skips), (vec![(0, 0)], vec![0]));
    assert_eq!(retention.due(), None);
    let gone = retention.prune(u64::MAX);
    assert!(gone.objects.is_empty() && gone.skips.is_empty());
}

fn track() -> Track {
    let mut track = Track::new(Limits {
        age: Some(10),
        objects: 8,
        runs: 8,
    });
    // Group 3 goes on in a second object, and group 5 in a third.
    let found = [
        listed(0, 0, 100),
        listed(3, 0, 101),
        listed(3, 4, 102),
        listed(5, 0, 103),
        listed(5, 9, 104),
    ];
    assert_eq!(track.add(&found), Ok(5));
    track
}

#[test]
fn a_group_is_held_by_all_objects_with_a_part_of_it() {
    let track = track();
    let holding = track.holding(3, 2);
    assert_eq!(places(&holding.objects), [(3, 0), (3, 4)]);
    assert_eq!(holding.after.map(|it| it.group()), Some(5));
    assert_eq!(places(&track.holding(3, 4).objects), [(3, 4)]);
    assert_eq!(places(&track.around(4)), [(3, 4), (3, 0)]);
    assert_eq!(places(&track.around(0)), [(0, 0)]);
    assert_eq!(track.at(4, 0).map(|it| it.frame()), Some(4));
}

#[test]
fn the_newest_group_stays_however_old() {
    let mut track = track();
    assert_eq!(track.deadline(3), Deadline::At(111));
    assert_eq!(track.deadline(5), Deadline::Never);
    assert!(track.expire(109).is_empty());
    assert_eq!(places(&track.expire(111)), [(0, 0), (3, 0)]);
    assert_eq!(track.deadline(0), Deadline::Gone);
    assert_eq!(places(&track.expire(u64::MAX)), [(3, 4)]);
    assert_eq!(track.len(), 2);
    assert_eq!(
        track.add(&[listed(9, 0, 0), listed(8, 0, 0)]),
        Err(Rejected::Unsorted)
    );
}

#[test]
fn a_group_whose_rest_was_deleted_is_torn() {
    let mut track = track();
    assert!(track.remove(&start(3, 4)));
    assert!(!track.remove(&start(3, 4)));
    assert_eq!(track.torn(&start(3, 0)), Some(3));
    assert_eq!(track.torn(&start(5, 0)), None);
    // A listing that began before the last object was known.
    let found = [listed(3, 0, 101), listed(5, 0, 103)];
    assert_eq!(track.reconcile(Some(start(5, 0)), &found), Ok(true));
    assert!(!track.contains(&start(0, 0)) && track.contains(&start(5, 9)));
}

/// Groups that nothing says were skipped are lost, until a record that comes late says so.
#[test]
fn a_late_record_turns_lost_groups_into_skipped_ones() {
    let mut track = track();
    let table = |sequence| {
        let frames = vec![Unit {
            timestamp: None,
            len: 0,
        }];
        let group = Group {
            sequence,
            end: None,
            frames,
        };
        let object = Object {
            frame_start: 0,
            groups: vec![group],
            skips: Some(Vec::new()),
        };
        decode(&object.encode(false).expect("it is valid"), false).expect("its own")
    };
    let (lower, upper) = (table(5), table(9));
    assert!(matches!(track.record(0, vec![run(6, 7)]), Ok(late) if late.is_empty()));
    let verdict = track.judge(6, 9, Some(&lower), Some(&upper));
    assert_eq!(verdict.fate(6), Fate::Skipped(run(6, 7)));
    assert_eq!(verdict.fate(7), Fate::Lost(run(7, 9)));
    assert!(track.is_lost(8));
    assert_eq!(
        track.record(1, vec![run(8, 12)]).ok(),
        Some(vec![run(8, 9)])
    );
    assert!(track.is_lost(7) && !track.is_lost(8));
    assert!(track.has_record(1) && track.retain_records(&[1]) && !track.has_record(0));
}

/// One name of an object goes through all that a recorder and a reader do with it.
#[test]
fn a_start_goes_from_the_recorder_to_the_reader_and_back() {
    let named = |group| Key::Track {
        track: b"video".to_vec(),
        name: Name::Object(start(group, 0)),
    };
    let stored = [4, 6].map(|group| write_key(named(group)).expect("it is valid"));

    let found = stored.iter().map(|key| match parse(key) {
        Ok(Key::Track {
            name: Name::Object(start),
            ..
        }) => Listed { start, modified: 0 },
        _ => panic!("another key"),
    });
    let mut track = Track::new(Limits {
        age: None,
        objects: 8,
        runs: 8,
    });
    assert_eq!(track.add(&found.collect::<Vec<_>>()), Ok(2));

    let bytes = object().encode(true).expect("it is valid");
    let whole: Box<[u8]> = [&bytes[..], b"abcde"].concat().into();
    let mut loader = Loader::new(1, 100, 8);
    let wanted = track.at(5, 0).expect("the object of group 4");
    assert!(matches!(
        loader.ask(wanted, whole.len() as u64, true),
        Ask::Wait
    ));
    let Next::Read(read) = loader.next() else {
        panic!("it has room")
    };
    let table = decode(&whole, true).expect("its own");
    assert!(loader.loaded(read, whole.len() as u64));
    // Group 5, which the object itself says was skipped.
    let verdict = track.judge(5, 6, Some(&table), None);
    assert_eq!(verdict.fate(5), Fate::Skipped(run(5, 6)));

    let mut retention = Retention::new(10, 0);
    for listed in stored.iter().zip([1, 2]) {
        let Ok(Key::Track {
            name: Name::Object(start),
            ..
        }) = parse(listed.0)
        else {
            panic!("another key")
        };
        retention.closed(start, listed.1, 100);
    }
    let gone = retention.prune(110).objects;
    let gone = gone.into_iter().map(|start| {
        let name = Name::Object(start);
        let track = b"video".to_vec();
        write_key(Key::Track { track, name }).expect("it is valid")
    });
    assert_eq!(gone.collect::<Vec<_>>(), stored[..1]);
}
