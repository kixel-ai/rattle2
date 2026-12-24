//! The calls that `measure.ts` and `measure.py` time, from Rust, for what each takes without a binding.

use rattle2_moq::auth::Claims;
use rattle2_moq::mux::{Defaults, Timescale, Timestamp, Track, annexb_units, fragment_frames};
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
    write(LITE07, message.clone()).expect("a message of lite-07")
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

fn sized(kind: &[u8; 4], body: &[u8]) -> Vec<u8> {
    let size = 8 + body.len() as u32;
    [&size.to_be_bytes(), &kind[..], body].concat()
}

fn words<const N: usize>(all: [u32; N]) -> Vec<u8> {
    all.iter().flat_map(|it| it.to_be_bytes()).collect()
}

fn moof(offset: u32) -> Vec<u8> {
    let track = [
        sized(b"tfhd", &words([0x0002_0000, 1])),
        sized(b"tfdt", &words([0, 90_000])),
        sized(b"trun", &words([0x701, 1, offset, 3000, 1200, 0x0200_0000])),
    ];
    let header = sized(b"mfhd", &words([0, 1]));
    sized(b"moof", &[header, sized(b"traf", &track.concat())].concat())
}

/// A fragment with one sample.
fn fragment() -> (Vec<u8>, Timescale) {
    let start = moof(moof(0).len() as u32 + 8);
    let scale = Timescale::new(90_000).expect("a timescale");
    ([start, sized(b"mdat", &[7; 1200])].concat(), scale)
}

#[bench(setup = fragment)]
fn read_fragment(it: &mut (Vec<u8>, Timescale)) -> usize {
    let track = Track::new(it.1, true, Defaults::new(0, 0, 0));
    fragment_frames(&it.0, None, track).expect("a sample").len()
}

fn unit() -> Vec<u8> {
    [&[0, 0, 0, 1, 0x65][..], &[7; 1195]].concat()
}

#[bench(setup = unit)]
#[expect(clippy::ptr_arg, reason = "it is what `setup` gives")]
fn find_unit(it: &mut Vec<u8>) -> usize {
    annexb_units(it, true).all.len()
}

fn scale() -> Timescale {
    Timescale::new(90_000).expect("a timescale")
}

#[bench(setup = scale)]
fn rescale_time(it: &mut Timescale) -> Option<u64> {
    Timestamp::new(black_box(90_000), *it)?.ticks(*it)
}

fn claims() -> Claims {
    Claims {
        root: "customer/room".into(),
        publish: vec!["camera".into()],
        subscribe: vec![String::new()],
    }
}

#[bench(setup = claims)]
fn authorize_path(it: &mut Claims) -> bool {
    it.clone().authorize(black_box("customer/room")).is_ok()
}

fn main() {
    swole::main();
}
