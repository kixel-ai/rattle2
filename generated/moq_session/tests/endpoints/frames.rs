//! Frames with times, compressed ones, and headers alone: what a hostile or an odd peer hears, and what a session says when.

use super::*;
use moq_session::{Group, Head, Inflated, Inflater};

const MALFORMED: u32 = 0x12;
const WRONG_SIZE: u32 = 0x37;
const TOO_LARGE: u32 = 0x38;
const MISMATCH: u32 = 0x39;
/// The largest that a frame may be.
const MOST: u64 = 32 << 20;

/// What TRACK_INFO says of tracks that have times, nothing, compressed frames, or both.
const TIMED: &[u8] = &[6, 128, 0, 1, 0, 0, 0];
const PLAIN: &[u8] = &[6, 128, 0, 0, 0, 0, 0];
const PACKED: &[u8] = &[6, 128, 0, 0, 0, 0, 1];
const BOTH: &[u8] = &[6, 128, 0, 1, 0, 0, 1];

/// A number as moq-lite 07 writes it.
fn number(value: u64) -> Vec<u8> {
    let bytes = value.to_be_bytes();
    match value {
        0..0x80 => vec![value as u8],
        0x80..0x4000 => vec![0x80 | bytes[6], bytes[7]],
        0x4000..0x20_0000 => vec![0xc0 | bytes[5], bytes[6], bytes[7]],
        0x20_0000..0x1000_0000 => vec![0xe0 | bytes[4], bytes[5], bytes[6], bytes[7]],
        _ => [&[0xff][..], &bytes].concat(),
    }
}

/// A peer whose track is like this.
fn peer(info: &[u8]) -> Peer {
    peer_until(info, None)
}

/// The same, whose subscriber asks for the groups before this one.
fn peer_until(info: &[u8], until: Option<u64>) -> Peer {
    let mut peer = Peer::until(until);
    peer.send(peer.info, info);
    peer.send(peer.asked, &[4, 3, 0, 1, 1]);
    peer
}

/// Sends a group whose stream says this, in one piece or byte by byte.
fn send_group(peer: &mut Peer, key: u8, wire: &[u8], is_split: bool) -> Stream {
    let stream = peer.end.accept(false).unwrap();
    peer.send(stream, &[0, 3, 0, key, 0]);
    for piece in wire.chunks(if is_split { 1 } else { usize::MAX }) {
        let taken = peer.end.recv(stream, piece);
        peer.drive();
        if taken < piece.len() {
            break;
        }
    }
    stream
}

/// With which code it stopped a stream.
fn stopped(peer: &Peer, stream: Stream) -> Option<u32> {
    peer.events.iter().find_map(|it| match it {
        Event::Stop(it, code) if it.serial() == stream.serial() => Some(*code),
        _ => None,
    })
}

/// Whether its subscription is complete.
fn is_over(peer: &Peer) -> bool {
    let mut events = peer.events.iter();
    events.any(|it| matches!(it, Event::Complete(it) if it.serial() == peer.asked.serial()))
}

fn refused(peer: &Peer) -> Option<u32> {
    peer.events.iter().find_map(|it| match it {
        Event::Refused(_, code) => Some(*code),
        _ => None,
    })
}

/// A compressed frame as `deflate` gives it.
fn packed(frame: &[u8]) -> Vec<u8> {
    let mut end = endpoint();
    let track = end.open_track().unwrap();
    let group = end.begin(track, 0).unwrap();
    end.deflate(group, frame).unwrap()
}

/// The FRAME of a slice that says it has so many bytes inflated.
fn said(size: u64, slice: &[u8]) -> Vec<u8> {
    [&number(slice.len() as u64 + 1)[..], &number(size), slice].concat()
}

/// Reads one compressed frame to its end.
fn inflate(peer: &mut Peer, inflater: &mut Inflater) -> Option<Inflated> {
    loop {
        match peer.end.poll(peer.reader, 0) {
            Step::Chunk { left, .. } => match peer.end.inflate(peer.reader, left, inflater) {
                Inflated::More => {}
                it => return Some(it),
            },
            Step::Wait | Step::End => return None,
            _ => {}
        }
    }
}

#[test]
fn a_compressed_frame_has_the_size_that_it_says() {
    let frame = [9; 1000];
    let slice = packed(&frame).split_off(2);
    for is_split in [false, true] {
        for (size, wanted) in [
            (1000, None),
            (999, Some(WRONG_SIZE)),
            (1001, Some(WRONG_SIZE)),
            (0, Some(WRONG_SIZE)),
        ] {
            let mut peer = peer(PACKED);
            let stream = send_group(&mut peer, 0, &said(size, &slice), is_split);
            let mut inflater = Inflater::new(u64::MAX);
            match inflate(&mut peer, &mut inflater).unwrap() {
                Inflated::Frame(size) => {
                    assert_eq!((size, wanted), (1000, None));
                    let parts: Vec<_> = std::iter::from_fn(|| inflater.next_part()).collect();
                    assert_eq!(parts.concat(), frame);
                }
                Inflated::Refused(code) => {
                    assert_eq!(Some(code), wanted);
                    peer.drive();
                    // Nobody else reads it either, and the rest needn't come.
                    assert_eq!(stopped(&peer, stream), wanted);
                    assert!(inflater.next_part().is_none());
                }
                _ => panic!("it is whole"),
            }
            // The subscription goes on.
            assert_eq!(refused(&peer), None);
        }
    }
}

#[test]
fn a_broken_slice_ends_its_group_alone() {
    let mut peer = peer(PACKED);
    // A block of a kind that doesn't exist.
    let broken = send_group(&mut peer, 0, &said(5, &[0xff, 0xff, 0xff]), false);
    let whole = [said(5, &packed(b"hello")[1..]), vec![0, 1]].concat();
    let next = send_group(&mut peer, 1, &whole, false);
    let mut inflater = Inflater::new(100);
    let refused = inflate(&mut peer, &mut inflater).unwrap();
    assert!(refused == Inflated::Refused(MALFORMED));
    let found = inflate(&mut peer, &mut inflater).unwrap();
    assert!(found == Inflated::Frame(5));
    peer.drive();
    assert_eq!(stopped(&peer, broken), Some(MALFORMED));
    assert_eq!(stopped(&peer, next), None);
}

/// A size is checked before anything of its frame is kept, and one that is allowed takes no room before its bytes come.
#[test]
fn a_size_is_checked_first() {
    let bound = |size: u64| size + (size >> 3) + (size >> 8) + (size >> 9) + 13;
    for is_split in [false, true] {
        for (size, len, wanted) in [
            (MOST, 100, None),
            (MOST + 1, 100, Some(TOO_LARGE)),
            (u64::MAX, 100, Some(TOO_LARGE)),
            (10, bound(10), None),
            (10, bound(10) + 1, Some(TOO_LARGE)),
            (MOST, bound(MOST), None),
            (MOST, bound(MOST) + 1, Some(TOO_LARGE)),
        ] {
            for info in [PACKED, BOTH] {
                let mut peer = peer(info);
                let wire = [number(len + 1), number(size), vec![1; 5]].concat();
                let stream = send_group(&mut peer, 0, &wire, is_split);
                assert_eq!(stopped(&peer, stream), wanted, "{size} in {len}");
                let mut found = 0;
                while let Step::Group(_) | Step::Chunk { .. } | Step::Lost =
                    peer.end.poll(peer.reader, 0)
                {
                    found += peer.end.chunk(peer.reader).map_or(0, <[u8]>::len);
                }
                let kept = number(size).len() + 5;
                assert_eq!(found, if wanted.is_none() { kept } else { 0 });
            }
        }
    }
}

/// A reader keeps no more than a frame within its limit can take, whatever it is given.
#[test]
fn a_reader_has_its_own_limit() {
    let mut peer = peer(PACKED);
    let wire = [said(1000, &packed(&[1; 1000])[2..]), vec![0, 1]].concat();
    let first = send_group(&mut peer, 0, &wire, false);
    peer.end.fin(first);
    let small = [said(9, &packed(&[1; 9])[1..]), vec![0, 1]].concat();
    let stream = send_group(&mut peer, 1, &small, false);
    let mut inflater = Inflater::new(999);
    assert!(inflate(&mut peer, &mut inflater).unwrap() == Inflated::Lost);
    assert!(inflate(&mut peer, &mut inflater).unwrap() == Inflated::Frame(9));
    // That was its choice, so another reader still gets it.
    assert_eq!(stopped(&peer, stream), None);
    let other = peer.end.open_reader(peer.sink, Some(0)).unwrap();
    peer.reader = other;
    let mut inflater = Inflater::new(1000);
    assert!(inflate(&mut peer, &mut inflater).unwrap() == Inflated::Frame(1000));
    assert!(inflater.held() <= 65_858);
}

/// What only a broken publisher says ends the subscription, and what it can't know of only the group.
#[test]
fn times_go_on() {
    let far = number(1 << 61);
    let past = number(u64::MAX);
    let first = [2, 9];
    let cases: [(&[u8], &[u8], Option<u32>); 9] = [
        (TIMED, &[2, 9, 2, 0, 9, 2, 5, 9, 0, 0], None),
        (
            TIMED,
            &[&first[..], &[2], &far, &[9]].concat(),
            Some(MALFORMED),
        ),
        (
            TIMED,
            &[&first[..], &[2], &past, &[9]].concat(),
            Some(MALFORMED),
        ),
        // Its end is no number at all.
        (
            TIMED,
            &[&first[..], &[2, 5, 9, 0], &past].concat(),
            Some(MALFORMED),
        ),
        // A group has a frame, and nothing after its end.
        (TIMED, &[0, 1], Some(MALFORMED)),
        (TIMED, &[2, 9, 0, 1, 2], Some(MALFORMED)),
        (PACKED, &[0, 1], Some(MALFORMED)),
        // One without times has no delta, so this is a frame of one byte and then one of none.
        (&[6, 128, 0, 0, 0, 0, 0], &[2, 1, 1, 0, 1], None),
        (BOTH, &[1, 0, 1, 7, 0, 0, 1], None),
    ];
    for (at, (info, wire, wanted)) in cases.into_iter().enumerate() {
        for is_split in [false, true] {
            let mut peer = peer(info);
            let stream = send_group(&mut peer, 0, wire, is_split);
            peer.end.fin(stream);
            peer.drive();
            assert_eq!(refused(&peer), wanted, "case {at}");
        }
    }
}

/// No frame is at or after the start of a later group, and no group ends after that.
#[test]
fn groups_keep_apart() {
    for (wire, wanted) in [
        (&[2, 9, 2, 7, 9][..], None),
        (&[2, 9, 2, 8, 9], Some(MISMATCH)),
    ] {
        let mut peer = peer(TIMED);
        send_group(&mut peer, 7, &[2, 1], false);
        let stream = send_group(&mut peer, 0, wire, false);
        assert_eq!(stopped(&peer, stream), wanted);
        assert_eq!(refused(&peer), None);
    }
    for (end, wanted) in [(7, Read::Finished), (8, Read::Lost)] {
        let mut peer = peer(TIMED);
        send_group(&mut peer, 7, &[2, 1], false);
        let stream = send_group(&mut peer, 0, &[2, 9, 0, end], false);
        peer.end.fin(stream);
        peer.drive();
        let all = read(&mut peer.end, peer.reader);
        assert!(all.contains(&wanted), "{all:?}");
        let end = peer.end.ends_at(peer.sink, 0);
        assert_eq!(end, (wanted == Read::Finished).then_some(7));
    }
}

fn timed(is_compressed: bool, max_age: Option<u64>) -> Info {
    Info {
        timescale: Some(1000),
        is_compressed,
        max_age,
        ..Info::new()
    }
}

/// `moq-cli` 0.22.0 to 0.22.4 ends each group of a video with a frame at the time of the next one.
#[test]
fn a_last_frame_may_be_as_late_as_the_next_group() {
    for (time, wanted) in [(7, None), (8, Some(MISMATCH))] {
        for is_first in [false, true] {
            let mut peer = peer(TIMED);
            let mut send = |key| {
                let wire: &[u8] = match key {
                    0 => &[2, 9, 2, time, 9, 0, 0],
                    _ => &[2, 1, 0, 1],
                };
                let stream = send_group(&mut peer, key, wire, false);
                peer.end.fin(stream);
                peer.drive();
                stopped(&peer, stream)
            };
            let codes = if is_first {
                [send(0), send(7)]
            } else {
                [send(7), send(0)]
            };
            // Whichever comes later is wrong, if one is.
            assert_eq!(codes, [None, wanted], "{time} {is_first}");
            if wanted.is_none() {
                let mut all = read(&mut peer.end, peer.reader);
                // That no group starts between them.
                all.retain(|it| *it != Read::Lost);
                all.truncate(5);
                let frame = || Read::Frame(vec![9]);
                let (first, next) = (Read::Group(0), Read::Group(7));
                assert_eq!(all, [first, frame(), frame(), Read::Finished, next]);
            }
        }
    }
}

/// The same for a frame in many chunks that is too large for one reader before its size is even read.
#[test]
fn a_long_frame_is_too_large_for_one_reader_only() {
    let mut state = 1u32;
    let mut next = || {
        state = state.wrapping_mul(1_103_515_245).wrapping_add(12345);
        (state >> 16) as u8
    };
    let frame: Vec<u8> = (0..2000).map(|_| next()).collect();
    let mut peer = peer(PACKED);
    let wire = [said(2000, &packed(&frame)[2..]), vec![0, 1]].concat();
    let stream = send_group(&mut peer, 0, &wire, false);
    let first = peer.reader;
    let other = peer.end.open_reader(peer.sink, Some(0)).unwrap();
    assert!(inflate(&mut peer, &mut Inflater::new(100)).unwrap() == Inflated::Lost);
    assert_eq!(stopped(&peer, stream), None);
    peer.end.close_reader(first);
    peer.reader = other;
    let whole = inflate(&mut peer, &mut Inflater::new(2000)).unwrap();
    assert!(whole == Inflated::Frame(2000));
}

/// A group that this side drops before its end leaves keys that its publisher may name no more.
#[test]
fn a_group_lost_here_holds_up_its_subscription_for_a_second_only() {
    for is_named in [false, true] {
        let mut peer = peer(TIMED);
        let next = send_group(&mut peer, 7, &[2, 1, 0, 1], false);
        peer.end.fin(next);
        // It goes on after the next one started.
        let stream = send_group(&mut peer, 0, &[2, 9, 2, 8, 9], false);
        assert_eq!(stopped(&peer, stream), Some(MISMATCH));
        // The track ends with these.
        peer.send(peer.asked, &[1, 1, 8]);
        if is_named {
            peer.send(peer.asked, &[2, 2, 1, 7]);
            assert!(is_over(&peer));
            continue;
        }
        assert!(!is_over(&peer));
        assert_eq!(peer.end.due(), 1000);
        peer.end.advance(999);
        peer.drive();
        assert!(!is_over(&peer));
        peer.end.advance(1000);
        peer.drive();
        assert!(is_over(&peer));
    }
}

/// Those that still come, or may, aren't among them, whatever the subscriber asked for.
#[test]
fn a_group_lost_here_takes_none_that_still_comes_with_it() {
    for (info, until) in [
        (TIMED, None),
        (TIMED, Some(20)),
        (PLAIN, None),
        (PLAIN, Some(20)),
    ] {
        // The next group is open, isn't there yet, or is open when the track's end is known.
        for (is_open, is_ended) in [(true, false), (false, false), (true, true)] {
            let mut peer = peer_until(info, until);
            let is_timed = info == TIMED;
            let (key, end) = if is_timed { (7, 11) } else { (1, 2) };
            // Nobody asked for the rest of a group, so this side takes none of it.
            let lost = peer.end.accept(false).unwrap();
            peer.send(lost, &[0, 3, 0, 0, 1]);
            assert!(stopped(&peer, lost).is_some());
            let mut next = None;
            if is_open {
                next = Some(send_group(&mut peer, key, &[2, 1], false));
            }
            if is_ended {
                peer.send(peer.asked, &[1, 1, end]);
            }
            for now in [1000, 5000] {
                peer.end.advance(now);
                peer.drive();
                assert!(!is_over(&peer), "{is_timed} {until:?} {is_open} {is_ended}");
            }
            let next = next.unwrap_or_else(|| send_group(&mut peer, key, &[2, 1], false));
            assert_eq!(stopped(&peer, next), None);
            let rest: &[u8] = if is_timed {
                &[2, 1, 5, 0, 3]
            } else {
                &[2, 5, 0, 1]
            };
            peer.send(next, rest);
            peer.end.fin(next);
            peer.drive();
            if !is_ended {
                peer.send(peer.asked, &[1, 1, end]);
            }
            assert!(is_over(&peer), "{is_timed} {until:?} {is_open} {is_ended}");
            let all = read(&mut peer.end, peer.reader);
            let wanted = [
                Read::Group(key.into()),
                Read::Frame(vec![1]),
                Read::Frame(vec![5]),
                Read::Finished,
            ];
            assert!(all.windows(4).any(|it| *it == wanted), "{all:?}");
        }
    }
}

/// They end where the next group starts, not where that one ends.
#[test]
fn a_group_that_starts_ends_what_a_lost_one_covered() {
    let mut peer = peer(TIMED);
    let lost = peer.end.accept(false).unwrap();
    peer.send(lost, &[0, 3, 0, 0, 1]);
    peer.end.advance(5000);
    peer.drive();
    send_group(&mut peer, 7, &[2, 1], false);
    let all = read(&mut peer.end, peer.reader);
    assert_eq!(all, [Read::Lost, Read::Group(7), Read::Frame(vec![1])]);
}

/// Without times a group covers its own key alone, so one that is lost says nothing of the next, however late that is.
#[test]
fn a_group_without_times_lost_here_leaves_the_next_owed() {
    let mut peer = peer(PLAIN);
    let lost = peer.end.accept(false).unwrap();
    peer.send(lost, &[0, 3, 0, 0, 1]);
    let last = send_group(&mut peer, 2, &[2, 1, 0, 1], false);
    peer.end.fin(last);
    peer.send(peer.asked, &[1, 1, 3]);
    peer.end.advance(5000);
    peer.drive();
    assert!(!is_over(&peer));
    let next = send_group(&mut peer, 1, &[2, 1, 0, 1], false);
    peer.end.fin(next);
    peer.drive();
    assert!(is_over(&peer));
}

/// A subscriber that stops a group's stream hasn't heard which keys it covers, whether the stream had to say that or did.
#[test]
fn a_stopped_group_has_the_others_named() {
    for is_next_there in [false, true] {
        let (mut pair, source, _, asked) = offered(timed(false, None), Start::Oldest);
        pair.settle();
        pair.is_stuck = true;
        let first = pair.ends[0].append(source, 0).unwrap();
        frame_at(&mut pair.ends[0], first, 0, 10);
        assert!(pair.ends[0].finish_at(first, 50));
        pair.settle();
        if is_next_there {
            let next = pair.ends[0].append(source, 50).unwrap();
            frame_at(&mut pair.ends[0], next, 50, 1);
            pair.settle();
        }
        pair.held = Some(pair.answers(asked));
        let stream = pair.lanes[pair.group(0)].sender;
        pair.ends[0].stopped(stream, 1);
        pair.settle();
        if !is_next_there {
            let next = pair.ends[0].append(source, 50).unwrap();
            frame_at(&mut pair.ends[0], next, 50, 1);
            pair.settle();
        }
        let said = &pair.lanes[pair.answers(asked)].bytes;
        let names = said.windows(4).filter(|it| it[..2] == [2, 2]).count();
        assert!(said.windows(4).any(|it| it == [2, 2, 1, 50]), "{said:?}");
        assert_eq!(names, 1, "{said:?}");
    }
}

/// The publisher's max age holds for the subscriber's track too: by its media if it has times, and by the clock.
#[test]
fn a_subscriber_keeps_no_group_for_longer_than_its_publisher() {
    let has_first = |info: &[u8], wait: u64| {
        let mut peer = peer(info);
        for key in [0, 7, 14] {
            let stream = send_group(&mut peer, key, &[2, 9, 0, 7], false);
            peer.end.fin(stream);
            peer.drive();
        }
        peer.end.advance(wait);
        let all = read(&mut peer.end, peer.reader);
        assert!(all.contains(&Read::Group(14)), "{all:?}");
        all.contains(&Read::Group(0))
    };
    // No max age, one of 500 ms, and one of 8 s, for a track with a unit for each second. The first group ended 7 s before the last.
    for (age, wait, wanted) in [
        (&[0][..], 0, true),
        (&[0], 9000, true),
        (&[0x81, 0xf5], 0, false),
        (&[0x9f, 0x41], 0, true),
        (&[0x9f, 0x41], 9000, false),
    ] {
        let info = [&[5 + age.len() as u8, 128], age, &[1, 0, 0, 0]].concat();
        assert_eq!(has_first(&info, wait), wanted, "{age:?} after {wait} ms");
    }
}

/// A publisher with a track of this kind, and what the other end asked for.
fn offered(info: Info, start: Start) -> (Pair, Track, Track, Stream) {
    // An encoder alone takes 210 KiB.
    let end = || Endpoint::new(1 << 20, 64, 1024);
    let (mut publisher, mut subscriber) = (end(), end());
    let source = publisher.open_track().unwrap();
    assert!(publisher.publish("a", &named("i"), "v", info, source));
    let sink = subscriber.open_track().unwrap();
    let asked = subscriber
        .subscribe("a", None, "v", start, None, 0, sink)
        .unwrap();
    (Pair::new(publisher, subscriber), source, sink, asked)
}

fn frame_at(end: &mut Endpoint, group: Group, time: u64, len: usize) {
    assert_eq!(end.write_at(group, time, &vec![3; len], 0), Some(len));
}

/// Each key that no group starts at gets a name once at most: from GROUP_END, or a SKIP for what that leaves, as `append` says that
/// none is there.
#[test]
fn a_hole_is_named_once() {
    // Where the first group ends, and whether that is before the next one starts.
    for (end, is_early) in [
        (Some(3), true),
        (Some(3), false),
        (Some(6), false),
        (None, false),
    ] {
        let mut end_0 = endpoint();
        let source = end_0.open_track().unwrap();
        assert!(end_0.publish("a", &named("i"), "v", timed(false, None), source));
        let asks = end_0.accept(true).unwrap();
        let wire = asking("a", "v");
        assert_eq!(end_0.recv(asks, &wire), wire.len());
        let mut said = Vec::new();
        let finish = |it: &mut Endpoint, group: Group| match end {
            Some(end) => assert!(it.finish_at(group, end)),
            None => assert!(it.finish(group)),
        };
        let first = end_0.append(source, 0).unwrap();
        frame_at(&mut end_0, first, 0, 1);
        if is_early {
            finish(&mut end_0, first);
        }
        let mut names = |it: &mut Endpoint| -> Vec<(u8, u8, u8)> {
            sent_with(it, asks, &mut said);
            let mut rest = &said[..];
            let mut all = Vec::new();
            while let [kind, len, body @ ..] = rest {
                if matches!(kind, 2 | 3 | 5) {
                    all.push((*kind, body[0], body[1]));
                }
                rest = &body[*len as usize..];
            }
            all
        };
        assert_eq!(names(&mut end_0), []);
        let second = end_0.append(source, 6).unwrap();
        frame_at(&mut end_0, second, 6, 1);
        let now = names(&mut end_0);
        if !is_early {
            assert_eq!(now, [], "the group may still cover them");
            finish(&mut end_0, first);
        }
        let wanted = match end {
            Some(6) => vec![],
            Some(end) => vec![(3, end as u8, 6)],
            None => vec![(3, 1, 6)],
        };
        assert_eq!(names(&mut end_0), wanted, "{end:?} {is_early}");
    }
}

/// Drives an endpoint, and keeps what it said on this stream.
fn sent_with(end: &mut Endpoint, stream: Stream, said: &mut Vec<u8>) {
    loop {
        match end.next() {
            Event::Idle => return,
            Event::Write(it) => {
                let bytes = written(end, it);
                if it.serial() == stream.serial() {
                    said.extend(bytes);
                }
            }
            _ => {}
        }
    }
}

/// `append` leaves nothing to wait for, and goes on from what is there.
#[test]
fn an_appended_group_is_the_next() {
    let (mut pair, source, sink, _) = offered(timed(false, None), Start::Oldest);
    let reader = pair.ends[1].open_reader(sink, Some(0)).unwrap();
    for (key, is_new) in [(5, true), (5, false), (4, false), (9, true)] {
        let group = pair.ends[0].append(source, key);
        assert_eq!(group.is_some(), is_new, "{key}");
        let Some(group) = group else { continue };
        frame_at(&mut pair.ends[0], group, key, 1);
        assert!(pair.ends[0].finish_at(group, key + 1));
        pair.settle();
        assert_eq!(pair.ends[0].due(), u64::MAX, "it waits for nobody");
    }
    // One that ends before it starts is dropped, and so is one whose times go back.
    let group = pair.ends[0].append(source, 15).unwrap();
    frame_at(&mut pair.ends[0], group, 15, 1);
    assert!(!pair.ends[0].finish_at(group, 14));
    let group = pair.ends[0].append(source, 20).unwrap();
    frame_at(&mut pair.ends[0], group, 20, 1);
    assert_eq!(pair.ends[0].write_at(group, 19, &[1], 0), None);
    frame_at(&mut pair.ends[0], group, 25, 1);
    // The newest one goes on for longer.
    let early = pair.ends[0].append(source, 25).unwrap();
    assert_eq!(pair.ends[0].write_at(early, 25, &[1], 0), None);
    // Nor does a reader wait for that one.
    assert!(pair.ends[0].finish_at(group, 25));
    let last = pair.ends[0].append(source, 26).unwrap();
    frame_at(&mut pair.ends[0], last, 26, 1);
    pair.settle();
    let all = read(&mut pair.ends[1], reader);
    assert!(all.contains(&Read::Group(20)), "{all:?}");
    assert!(all.contains(&Read::Group(26)), "{all:?}");
}

/// The application hears it if no subscriber could read a frame, and the group goes on if it had others.
#[test]
fn a_time_that_nobody_can_read_is_refused() {
    const TOO_LATE: u64 = 1 << 61;
    let (mut pair, source, sink, _) = offered(timed(false, None), Start::Oldest);
    let reader = pair.ends[1].open_reader(sink, Some(0)).unwrap();
    pair.settle();
    for (key, time) in [(4, 6), (5, 4)] {
        let group = pair.ends[0].append(source, key).unwrap();
        assert_eq!(pair.ends[0].write_at(group, time, &[1], 0), None);
        assert_eq!(pair.ends[0].write_at(group, key, &[1], 0), None, "gone");
        pair.settle();
    }
    let group = pair.ends[0].append(source, 6).unwrap();
    frame_at(&mut pair.ends[0], group, 6, 2);
    assert!(pair.ends[0].finish_at(group, 7));
    let group = pair.ends[0].append(source, 10).unwrap();
    frame_at(&mut pair.ends[0], group, 10, 3);
    assert_eq!(pair.ends[0].write_at(group, TOO_LATE, &[1], 0), None);
    assert!(pair.ends[0].finish_at(group, 11));
    let last = pair.ends[0].append(source, TOO_LATE).unwrap();
    assert_eq!(pair.ends[0].write_at(last, TOO_LATE, &[1], 0), None);
    pair.settle();
    let mut all = read(&mut pair.ends[1], reader);
    all.retain(|it| *it != Read::Lost);
    let whole = |key, len| [Read::Group(key), Read::Frame(vec![3; len]), Read::Finished];
    assert_eq!(
        all,
        Vec::from_iter([whole(6, 2), whole(10, 3)].into_iter().flatten())
    );
}

/// A write that is refused for its length doesn't end the group before it.
#[test]
fn a_refused_frame_starts_no_group() {
    let mut end = endpoint();
    let track = end.open_track().unwrap();
    let first = end.append(track, 0).unwrap();
    frame_at(&mut end, first, 0, 1);
    let next = end.append(track, 10).unwrap();
    assert_eq!(end.write_at(next, 10, &[1], u64::MAX), None);
    frame_at(&mut end, first, 10, 1);
}

/// A group is too old once the track's times say so, whatever the clock does, and also if nothing of it can be written. An OLD
/// names it if it was too old for the subscriber, and a DROP if its publisher keeps none for so long.
#[test]
fn a_group_gets_too_old_by_its_media() {
    for (publisher, subscriber, name) in [
        (None, Some(500), 5),
        (Some(500), None, 2),
        (Some(400), Some(500), 2),
    ] {
        let (mut pair, source, _, asked) =
            offered(timed(false, publisher), Start::Newest(subscriber));
        pair.settle();
        pair.is_stuck = true;
        let answers = pair.answers(asked);
        let first = pair.ends[0].append(source, 0).unwrap();
        frame_at(&mut pair.ends[0], first, 0, 5000);
        pair.settle();
        let at = pair.group(0);
        for (key, reset) in [(400, None), (499, None), (1200, Some(OLD))] {
            let group = pair.ends[0].append(source, key).unwrap();
            frame_at(&mut pair.ends[0], group, key, 1);
            if key == 400 {
                assert!(pair.ends[0].finish_at(first, 100));
            }
            if key == 1200 {
                pair.held = Some(answers);
            }
            pair.settle();
            assert_eq!(pair.lanes[at].reset, reset, "{key} {publisher:?}");
        }
        // The name also has the keys up to its end, as nobody heard of that.
        let said = &pair.lanes[answers].bytes;
        assert!(
            said.windows(4)
                .any(|it| it[0] == name && it[2..] == [0, 100]),
            "{said:?}"
        );
    }
}

/// Each group has an encoder of its own, also if they take turns, and one that goes gives its room back.
#[test]
fn groups_are_compressed_apart() {
    let mut end = Endpoint::new(1 << 20, 4096, 256);
    let track = end.open_track().unwrap();
    let reader = end.open_reader(track, Some(0)).unwrap();
    let text = b"the same words in each of the groups".repeat(9);
    let alone = packed(&text);
    for round in 0..20 {
        let groups = [0, 1].map(|it| end.begin(track, round * 2 + it).unwrap());
        for at in 0..2 {
            for group in groups {
                let slice = end.deflate(group, &text).unwrap();
                // The second knows the first, and no other group's.
                assert_eq!(slice == alone, at == 0);
                assert_eq!(slice.len() < alone.len(), at == 1);
                assert_eq!(end.write(group, &slice, 0), Some(slice.len()));
            }
        }
        for group in groups {
            if round % 2 == 0 {
                assert!(end.finish(group));
            } else {
                end.abort(group);
            }
            assert!(end.deflate(group, &text).is_none(), "it is over");
        }
    }
    let mut inflater = Inflater::new(1000);
    let mut frames = 0;
    loop {
        match end.poll(reader, 0) {
            Step::Chunk { left, .. } => match end.inflate(reader, left, &mut inflater) {
                Inflated::Frame(_) => {
                    let parts: Vec<_> = std::iter::from_fn(|| inflater.next_part()).collect();
                    assert_eq!(parts.concat(), text);
                    frames += 1;
                }
                it => assert!(it == Inflated::More),
            },
            Step::Wait => break,
            _ => {}
        }
    }
    assert!(frames >= 2);
}

/// Nothing over the limit is compressed, and the group goes on.
#[test]
#[cfg_attr(miri, ignore = "it fills 32 MiB")]
fn a_frame_can_be_too_large() {
    let mut end = endpoint();
    let track = end.open_track().unwrap();
    let group = end.begin(track, 0).unwrap();
    let frame = vec![0; MOST as usize + 1];
    assert!(end.deflate(group, &frame).is_none());
    let slice = end.deflate(group, b"hello").unwrap();
    assert_eq!(slice, packed(b"hello"));
}

/// A relay passes on what it got, and never inflates it.
#[test]
fn a_relay_passes_on_what_it_got() {
    let (mut pair, source, sink, _) = offered(timed(true, None), Start::Oldest);
    let (mut next, copy, last, _) = offered(timed(true, None), Start::Oldest);
    let frames: Vec<Vec<u8>> = (0..5).map(|it| vec![it; 700 * it as usize]).collect();
    let group = pair.ends[0].append(source, 3).unwrap();
    for (at, frame) in frames.iter().enumerate() {
        let slice = pair.ends[0].deflate(group, frame).unwrap();
        let taken = pair.ends[0].write_at(group, 3 + at as u64, &slice, 0);
        assert_eq!(taken, Some(slice.len()));
    }
    assert!(pair.ends[0].finish_at(group, 9));
    pair.settle();
    let reader = pair.ends[1].open_reader(sink, Some(0)).unwrap();
    let mut open = None;
    loop {
        match pair.ends[1].poll(reader, 0) {
            Step::Group(key) => open = Some(next.ends[0].append(copy, key).unwrap()),
            Step::Chunk { left, .. } => {
                let time = pair.ends[1].time(reader).unwrap();
                let bytes = pair.ends[1].chunk(reader).unwrap();
                let taken = next.ends[0].write_at(open.unwrap(), time, bytes, left);
                assert_eq!(taken, Some(bytes.len()));
            }
            Step::Finished(key) => {
                let end = pair.ends[1].ends_at(sink, key).unwrap();
                assert!(next.ends[0].finish_at(open.unwrap(), end));
            }
            Step::Wait => break,
            _ => {}
        }
    }
    next.settle();
    let reader = next.ends[1].open_reader(last, Some(0)).unwrap();
    let mut inflater = Inflater::new(1 << 20);
    let mut found = Vec::new();
    loop {
        match next.ends[1].poll(reader, 0) {
            Step::Chunk { left, .. } => match next.ends[1].inflate(reader, left, &mut inflater) {
                Inflated::Frame(_) => {
                    let parts: Vec<_> = std::iter::from_fn(|| inflater.next_part()).collect();
                    found.push((next.ends[1].time(reader).unwrap(), parts.concat()));
                }
                it => assert!(it == Inflated::More),
            },
            Step::Wait => break,
            _ => {}
        }
    }
    let wanted: Vec<_> = (3..).zip(frames).collect();
    assert_eq!(found, wanted);
    assert_eq!(next.ends[1].ends_at(last, 3), Some(9));
}

/// The headers of a compressed track come beside its payloads, and say how large each frame is inflated.
#[test]
fn headers_come_alone() {
    let (mut pair, source, sink, _) = offered(timed(true, None), Start::Oldest);
    let headers = pair.ends[1].open_headers().unwrap();
    let mut reader = pair.ends[1].open_headers_reader(headers, Some(0)).unwrap();
    let asked = pair.ends[1]
        .subscribe_headers("a", None, "v", Start::Oldest, None, 0, headers)
        .unwrap();
    pair.settle();
    assert_eq!(pair.ends[1].info(asked).unwrap().timescale, Some(1000));
    let group = pair.ends[0].append(source, 0).unwrap();
    for (time, len) in [(0, 0), (4, 5000), (4, 1), (7, 20)] {
        let slice = pair.ends[0].deflate(group, &vec![7; len]).unwrap();
        let taken = pair.ends[0].write_at(group, time, &slice, 0);
        assert_eq!(taken, Some(slice.len()));
    }
    assert!(pair.ends[0].finish_at(group, 11));
    pair.settle();
    let mut all = Vec::new();
    loop {
        match pair.ends[1].poll_headers(&mut reader, 0) {
            Head::Wait => break,
            Head::Frame { time, size } => all.push((time.unwrap(), size)),
            Head::Group(key) => assert_eq!(key, 0),
            Head::Finished(key) => {
                assert_eq!(pair.ends[1].headers_end_at(headers, key), Some(11));
            }
            Head::Cut(_) => panic!("cut"),
            // The keys that the group covers.
            Head::Lost => assert_eq!(all.len(), 4),
            Head::End => panic!("over"),
        }
    }
    assert_eq!(all, [(0, 0), (4, 5000), (4, 1), (7, 20)]);
    let payloads = pair.ends[1].open_reader(sink, Some(0)).unwrap();
    let whole = read(&mut pair.ends[1], payloads);
    assert_eq!(
        whole.len(),
        7,
        "a group, four frames, its end, and its other keys"
    );
    pair.ends[1].close_headers_reader(reader);
    pair.ends[1].close_headers(headers);
}

/// A frame that is written without a time has none, also after one that has one.
#[test]
fn a_time_is_of_one_frame() {
    let mut end = endpoint();
    let track = end.open_track().unwrap();
    let reader = end.open_reader(track, Some(0)).unwrap();
    let group = end.append(track, 0).unwrap();
    frame_at(&mut end, group, 0, 1);
    frame_at(&mut end, group, 4, 1);
    assert_eq!(end.write(group, b"x", 0), Some(1));
    let mut times = Vec::new();
    loop {
        match end.poll(reader, 0) {
            Step::Chunk { .. } => times.push(end.time(reader)),
            Step::Wait => break,
            _ => {}
        }
    }
    assert_eq!(times, [Some(0), Some(4), None]);
}

/// Two subscriptions bring one group, and the first one is over somewhere within it. The other one goes on in place, and a reader gets
/// every byte once, however the frames are on the wire.
#[test]
#[cfg_attr(miri, ignore = "every place of a stream takes too long")]
fn another_subscription_completes_a_group() {
    let infos = [
        Info::new(),
        timed(false, None),
        timed(true, None),
        Info {
            is_compressed: true,
            ..Info::new()
        },
    ];
    let frames = [vec![3; 70], vec![], vec![4], (0..200).collect::<Vec<u8>>()];
    for info in infos {
        for count in 0.. {
            let (mut pair, source, sink, first) = offered(info, Start::Oldest);
            let other = pair.ends[1]
                .subscribe("a", None, "v", Start::Oldest, None, 0, sink)
                .expect("a track takes several");
            pair.settle();
            let group = pair.ends[0].append(source, 3).unwrap();
            let mut all = Vec::new();
            for (at, frame) in frames.iter().enumerate() {
                let wire = match info.is_compressed {
                    true => pair.ends[0].deflate(group, frame).unwrap(),
                    false => frame.clone(),
                };
                let taken = match info.timescale {
                    Some(_) => pair.ends[0].write_at(group, 3 + at as u64, &wire, 0),
                    None => pair.ends[0].write(group, &wire, 0),
                };
                assert_eq!(taken, Some(wire.len()));
                all.push(Read::Frame(wire));
            }
            assert!(match info.timescale {
                Some(_) => pair.ends[0].finish_at(group, 9),
                None => pair.ends[0].finish(group),
            });
            while pair.drive(0) {}
            // Both are on their way, and only so much of the first one comes.
            let lane = pair.group(0);
            let name = pair.accept(lane).unwrap();
            let len = pair.lanes[lane].bytes.len();
            let bytes: Vec<u8> = pair.lanes[lane].bytes.drain(..count).collect();
            assert_eq!(pair.ends[1].recv(name, &bytes), count);
            pair.held = Some(lane);
            pair.settle();
            pair.ends[1].unsubscribe(first);
            pair.settle();
            let reader = pair.ends[1].open_reader(sink, Some(3)).unwrap();
            let mut found = read(&mut pair.ends[1], reader);
            // That no group starts between them.
            found.retain(|it| *it != Read::Lost);
            all.insert(0, Read::Group(3));
            all.push(Read::Finished);
            assert_eq!(found, all, "{info:?} {count}");
            assert!(!pair.is_complete(other));
            if count == len {
                break;
            }
        }
    }
}

/// The same for the headers alone.
#[test]
#[cfg_attr(miri, ignore = "every place of a stream takes too long")]
fn another_subscription_completes_headers() {
    for info in [Info::new(), timed(false, None), timed(true, None)] {
        for count in 0.. {
            let (mut pair, source, _, whole) = offered(info, Start::Oldest);
            pair.ends[1].unsubscribe(whole);
            pair.settle();
            let sink = pair.ends[1].open_headers().unwrap();
            let [first, other] = [0; 2].map(|_| {
                pair.ends[1]
                    .subscribe_headers("a", None, "v", Start::Oldest, None, 0, sink)
                    .expect("a track takes several")
            });
            pair.settle();
            let group = pair.ends[0].append(source, 3).unwrap();
            let sizes = [70, 0, 5000, 1];
            for (at, len) in sizes.into_iter().enumerate() {
                let frame = vec![7; len];
                let taken = match (info.timescale, info.is_compressed) {
                    (None, _) => pair.ends[0].write(group, &frame, 0),
                    (_, false) => pair.ends[0].write_at(group, 3 + at as u64, &frame, 0),
                    (_, true) => {
                        let slice = pair.ends[0].deflate(group, &frame).unwrap();
                        pair.ends[0].write_at(group, 3 + at as u64, &slice, 0)
                    }
                };
                assert!(taken.is_some());
            }
            assert!(match info.timescale {
                Some(_) => pair.ends[0].finish_at(group, 9),
                None => pair.ends[0].finish(group),
            });
            while pair.drive(0) {}
            let lane = pair.group(0);
            let name = pair.accept(lane).unwrap();
            let len = pair.lanes[lane].bytes.len();
            let bytes: Vec<u8> = pair.lanes[lane].bytes.drain(..count).collect();
            assert_eq!(pair.ends[1].recv(name, &bytes), count);
            pair.held = Some(lane);
            pair.settle();
            pair.ends[1].unsubscribe(first);
            pair.settle();
            let mut reader = pair.ends[1].open_headers_reader(sink, Some(3)).unwrap();
            let mut found = Vec::new();
            loop {
                match pair.ends[1].poll_headers(&mut reader, 0) {
                    Head::Frame { size, .. } => found.push(size),
                    Head::Finished(key) => break assert_eq!(key, 3),
                    Head::Group(_) | Head::Lost => {}
                    Head::Wait | Head::Cut(_) | Head::End => panic!("{info:?} {count}: {found:?}"),
                }
            }
            assert_eq!(found, sizes.map(|it| it as u64), "{info:?} {count}");
            pair.ends[1].close_headers_reader(reader);
            pair.ends[1].unsubscribe(other);
            pair.ends[1].close_headers(sink);
            if count == len {
                break;
            }
        }
    }
}
