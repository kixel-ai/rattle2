//! The calls that `measure.ts` and `measure.py` time, from Rust, for what each takes without a binding.

use rattle2_moq::{Cache, Datagram, Group, GroupId, Kind, Message, TrackId, Version, read, write};
use std::hint::black_box;
use swole::bench;

const LITE07: Version = Version::Lite07;

/// A message, and what it is on the wire.
struct Input {
    message: Message,
    bytes: Vec<u8>,
}

fn input(message: Message) -> Input {
    let bytes = written(&message);
    Input { message, bytes }
}

fn group() -> Input {
    input(Message::Group(Group {
        subscribe: 3,
        key: 70_000,
        frame_start: 0,
    }))
}

fn datagram() -> Input {
    input(Message::Datagram(Datagram {
        subscribe: 3,
        sequence: None,
        timestamp: 90_000,
        payload: vec![7; 1200],
    }))
}

fn written(message: &Message) -> Vec<u8> {
    write(LITE07, message).expect("a message of lite-07")
}

#[bench(setup = group)]
fn read_group(it: &mut Input) -> bool {
    black_box(read(LITE07, Kind::Group, &it.bytes)).is_ok()
}

#[bench(setup = group)]
fn write_group(it: &mut Input) -> Vec<u8> {
    written(&it.message)
}

#[bench(setup = datagram)]
fn read_datagram(it: &mut Input) -> bool {
    black_box(read(LITE07, Kind::Datagram, &it.bytes)).is_ok()
}

#[bench(setup = datagram)]
fn write_datagram(it: &mut Input) -> Vec<u8> {
    written(&it.message)
}

struct Full {
    cache: Cache,
    track: TrackId,
    newest: GroupId,
    pushed: usize,
}

impl Full {
    fn push(&mut self) {
        self.pushed += 1;
        if self.pushed.is_multiple_of(50) {
            self.newest = self.cache.begin(self.track).expect("a group");
        }
        assert!(self.cache.push(self.newest, &[7; 1200]));
    }
}

/// So many frames that it evicts for each new one.
fn full() -> Full {
    let mut cache = Cache::new(65536, 64, 1 << 20);
    let track = cache.open().expect("a track");
    let newest = cache.begin(track).expect("a group");
    let mut full = Full {
        cache,
        track,
        newest,
        pushed: 0,
    };
    for _ in 0..2000 {
        full.push();
    }
    full
}

#[bench(setup = full)]
fn push_frame(it: &mut Full) {
    it.push();
}

#[bench(setup = full)]
fn read_frame(it: &mut Full) -> usize {
    black_box(it.cache.chunk(it.newest, 0)).map_or(0, <[u8]>::len)
}

fn main() {
    swole::main();
}
