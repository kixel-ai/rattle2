//! Tracks that published a little and went quiet, on a worker with few slabs for them.

use rattle_worker::{Engine, Reader};

const SLAB: u32 = 256 * 1024;
const SLABS: u32 = 256;
const DEPTH: u32 = 16;
const LARGE: usize = 60_000;
const SMALL: usize = 5;

fn track(engine: &mut Engine) -> u32 {
    engine.track(0).expect("a track")
}

/// Publishes groups whose bytes are all `byte`, and nobody may wait for them.
fn publish(engine: &mut Engine, track: u32, count: usize, len: usize, byte: u8) {
    let bytes = vec![byte; len];
    for _ in 0..count {
        assert!(engine.publish(track, &bytes).is_some());
    }
}

/// What the only reader with a group to send has.
fn take(engine: &mut Engine, reader: Reader) -> Option<Vec<u8>> {
    engine.poll()?;
    let bytes = engine.bytes(reader).map(<[u8]>::to_vec);
    assert!(engine.done(reader));
    bytes
}

/// https://github.com/kixel-ai/rattle2/issues/117: each track keeps 16 groups of 5 bytes, which lie between groups of 60 KB
/// that are long gone. Those of 400 tracks lie in all 256 slabs.
#[test]
fn a_new_track_has_room_after_400_quiet_ones() {
    let mut engine = Engine::new(0, 1, DEPTH, SLAB, SLABS);
    let mut quiet = Vec::new();
    for number in 0..400_usize {
        let track = track(&mut engine);
        let byte = u8::try_from(number % 251).expect("a byte");
        publish(&mut engine, track, 4, LARGE, 255);
        publish(&mut engine, track, 16, SMALL, byte);
        quiet.push((track, byte));
    }

    let busy = track(&mut engine);
    let reader = engine.open(busy).expect("a reader");
    for byte in 0..40 {
        publish(&mut engine, busy, 1, LARGE, byte);
        let got = take(&mut engine, reader).unwrap_or_else(|| panic!("group {byte} was lost"));
        assert!(got == vec![byte; LARGE], "group {byte} has other bytes");
    }
    assert_eq!(engine.taken(reader), Some(40));
    assert_eq!(engine.lost(reader), Some(0));
    engine.close(reader);

    // And no quiet one paid for it.
    for (track, byte) in quiet {
        let reader = engine.open(track).expect("a reader");
        assert_eq!(
            take(&mut engine, reader),
            Some(vec![byte; SMALL]),
            "{track}"
        );
        engine.close(reader);
    }
}
