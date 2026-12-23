//! `rattle/kodecs_rtmp_wire/src/cases.rt` again, over the real `kodecs-rtmp`.

use std::collections::HashMap;
use std::path::Path;

use bytes::Bytes;
use kodecs_rtmp::amf0::{
    Amf0DeserializationError, Amf0Value, Properties, Value, Values, serialize,
};
use kodecs_rtmp::chunk_io::{ChunkDeserializationError, ChunkDeserializer, ChunkSerializer};
use kodecs_rtmp::handshake::{Handshake, HandshakeInProgress, HandshakeStep, PeerType};
use kodecs_rtmp::messages::MessagePayload;
use kodecs_rtmp::time::RtmpTimestamp;
use rand::rngs::StdRng;
use rand::{Rng, RngExt, SeedableRng};

use crate::Target;

pub const TARGETS: &[Target] = &[
    Target {
        name: "amf0",
        real: |bytes| Some(amf0(bytes)),
        ours: |bytes| Some(kodecs_rtmp_wire::amf0(bytes).bytes().to_vec()),
        input: amf0_input,
        label: |answer| {
            match answer[0] {
                1 => "values",
                200 => "too deep",
                201 => "unknown marker",
                202 => "too short",
                _ => "not UTF-8",
            }
            .into()
        },
        recorded: 25,
    },
    Target {
        name: "encoded",
        real: encoded,
        // The real one orders an object by the hashes of its names, so this compares only what is left to compare.
        ours: |bytes| {
            let ours = kodecs_rtmp_wire::amf0_encoded(bytes)?;
            canonical(ours.bytes())
        },
        input: amf0_input,
        label: |_| "values".into(),
        recorded: 0,
    },
    Target {
        name: "handshake",
        real: handshake,
        ours: |bytes| Some(kodecs_rtmp_wire::handshake(bytes)?.bytes().to_vec()),
        input: handshake_input,
        label: |answer| {
            match answer {
                // Two whole packets of ours, so it answered. Only a signed answer isn't what the peer sent.
                [.., 1, _, _, _, _] | [.., 1] if answer.len() == 2 * 1536 + 7 => {
                    "complete, nothing left"
                }
                [.., 2] => "refused",
                _ if answer.len() < 2 * 1536 => "in packet 1",
                _ => "in packet 2, or complete",
            }
            .into()
        },
        recorded: 6,
    },
    Target {
        name: "chunks",
        real: |bytes| Some(chunks(bytes)),
        ours: |bytes| Some(kodecs_rtmp_wire::chunks(bytes).bytes().to_vec()),
        input: chunks_input,
        label: |answer| {
            match answer {
                [.., 200, _, _, _, _, 205] => "no previous chunk",
                [.., 201, 205] => "too many streams",
                [.., 202, 205] => "too many bytes",
                [.., 204, _, _, _, _, 205] => "inconsistent",
                [_, _, _, _] => "no message",
                _ => "messages",
            }
            .into()
        },
        recorded: 25,
    },
    Target {
        name: "serializer",
        real: |bytes| Some(serializer(bytes)),
        ours: |bytes| Some(kodecs_rtmp_wire::serializer(bytes).bytes().to_vec()),
        input: |rng| {
            let count = 8 * rng.random_range(0..24);
            random(rng, count)
        },
        label: |answer| {
            match answer {
                [.., 200, _, _, _, _, 205] => "no previous chunk",
                [.., 204, _, _, _, _, 205] => "inconsistent",
                _ => "messages",
            }
            .into()
        },
        recorded: 60,
    },
];

/// What real programs sent, after the handshake.
pub fn captures(root: &Path) -> Vec<(&'static str, Vec<u8>)> {
    let folder = root.join("kodecs-rtmp/src/fuzz/captures");
    let mut paths: Vec<_> = std::fs::read_dir(folder)
        .expect("a folder")
        .map(|it| it.expect("a file").path())
        .filter(|it| it.extension().is_some_and(|it| it == "bin"))
        .collect();
    paths.sort();
    let mut all = Vec::new();
    for path in paths {
        let bytes = std::fs::read(path).expect("a file");
        for split in [0, 1] {
            let mut input = vec![split];
            input.extend_from_slice(&bytes[1 + 2 * 1536..]);
            all.push(("chunks", input));
        }
    }
    all.extend(edges().into_iter().map(|it| ("chunks", it)));
    all
}

/// Streams right at a limit and just past it, which random ones hardly meet.
fn edges() -> Vec<Vec<u8>> {
    const LONGEST: u32 = 0xff_ffff;
    fn full(csid: u8, length: u32, kind: u8, data: &[u8]) -> Vec<u8> {
        let length = length.to_be_bytes();
        [
            &[
                csid, 0, 0, 0, length[1], length[2], length[3], kind, 1, 0, 0, 0,
            ],
            data,
        ]
        .concat()
    }
    // All chunks after it have 1 byte.
    let start = [&[0][..], &full(2, 4, 1, &1_u32.to_be_bytes())].concat();
    let open = |csids: std::ops::Range<u8>| -> Vec<u8> {
        csids
            .flat_map(|csid| full(csid, LONGEST, 9, &[csid]))
            .collect()
    };
    let abort = [&full(2, 4, 2, &[0])[..], &[0xc2, 0, 0xc2, 0, 0xc2, 3]].concat();
    let short = full(3, 3, 9, &[1]);
    vec![
        // 4 of the longest messages are all that we keep.
        [&start[..], &open(3..7)].concat(),
        [&start[..], &open(3..8)].concat(),
        // One that ends makes room for another.
        [&start[..], &open(3..7), &abort, &open(7..8)].concat(),
        [&start[..], &open(3..7), &abort, &open(7..9)].concat(),
        // A header in the middle of a message that changes nothing, its length, or its kind.
        [&start[..], &short, &[0x43, 0, 0, 0, 0, 0, 3, 9, 2, 0xc3, 3]].concat(),
        [&start[..], &short, &[0x43, 0, 0, 0, 0, 0, 2, 9, 2]].concat(),
        [&start[..], &short, &[0x43, 0, 0, 0, 0, 0, 4, 9, 2]].concat(),
        [&start[..], &short, &[0x43, 0, 0, 0, 0, 0, 3, 8, 2]].concat(),
    ]
}

fn put(out: &mut Vec<u8>, number: u32) {
    out.extend_from_slice(&number.to_le_bytes());
}

fn put_bytes(out: &mut Vec<u8>, bytes: &[u8]) {
    put(out, bytes.len() as u32);
    out.extend_from_slice(bytes);
}

struct Pieces<'a> {
    rest: &'a [u8],
    seed: u32,
}

impl<'a> Pieces<'a> {
    fn next(&mut self) -> &'a [u8] {
        let mut count = self.rest.len();
        if self.seed != 0 {
            self.seed = self.seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            let most = if self.seed >> 30 == 0 { 8 } else { 2048 };
            count = count.min(1 + ((self.seed >> 8) % most) as usize);
        }
        let (piece, rest) = self.rest.split_at(count);
        self.rest = rest;
        piece
    }
}

fn split_byte(bytes: &[u8]) -> (u8, &[u8]) {
    bytes
        .split_first()
        .map_or((0, bytes), |(first, rest)| (*first, rest))
}

// ---- AMF0

fn amf0(bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    match Values::decode(bytes) {
        Ok(values) => {
            out.push(1);
            put_values(values, &mut out);
        }
        Err(Amf0DeserializationError::MaxDepthExceeded) => out.push(200),
        Err(Amf0DeserializationError::UnknownMarker { marker }) => {
            out.extend_from_slice(&[201, marker]);
        }
        Err(Amf0DeserializationError::UnexpectedEof) => out.push(202),
        Err(Amf0DeserializationError::StringParseError(_)) => out.push(203),
        Err(error) => panic!("{error} is new"),
    }
    out
}

fn put_values(values: Values<'_>, out: &mut Vec<u8>) {
    put(out, values.len() as u32);
    for value in values {
        put_value(value, out);
    }
}

fn put_properties(properties: Properties<'_>, out: &mut Vec<u8>) {
    for (name, value) in properties {
        out.push(1);
        put_bytes(out, name.as_bytes());
        put_value(value, out);
    }
    out.push(0);
    if let Some((name, _)) = { properties }.next() {
        out.push(properties.get(name).map_or(255, tag));
    }
}

fn tag(value: Value<'_>) -> u8 {
    match value {
        Value::Number(_) => 0,
        Value::Boolean(false) => 1,
        Value::Boolean(true) => 2,
        Value::Utf8String(_) => 3,
        Value::Object(_) => 4,
        Value::StrictArray(_) => 5,
        Value::Null => 6,
        Value::Undefined => 7,
    }
}

fn put_value(value: Value<'_>, out: &mut Vec<u8>) {
    out.push(tag(value));
    match value {
        Value::Number(value) => out.extend_from_slice(&value.to_bits().to_le_bytes()),
        Value::Utf8String(text) => put_bytes(out, text.as_bytes()),
        Value::Object(properties) => put_properties(properties, out),
        Value::StrictArray(values) => put_values(values, out),
        Value::Boolean(_) | Value::Null | Value::Undefined => {}
    }
}

fn owned(value: Value<'_>) -> Amf0Value {
    match value {
        Value::Number(value) => Amf0Value::Number(value),
        Value::Boolean(value) => Amf0Value::Boolean(value),
        Value::Utf8String(text) => Amf0Value::Utf8String(text.to_owned()),
        Value::Object(properties) => Amf0Value::Object(
            properties
                .map(|(name, value)| (name.to_owned(), owned(value)))
                .collect::<HashMap<_, _>>(),
        ),
        Value::StrictArray(values) => Amf0Value::StrictArray(values.map(owned).collect()),
        Value::Null => Amf0Value::Null,
        Value::Undefined => Amf0Value::Undefined,
    }
}

/// The values of these bytes, with the names of each object in order and once.
fn canonical(bytes: &[u8]) -> Option<Vec<u8>> {
    fn sorted(value: &Amf0Value, out: &mut Vec<u8>) {
        match value {
            Amf0Value::Object(properties) => {
                out.push(1);
                let mut properties: Vec<_> = properties.iter().collect();
                properties.sort_by_key(|it| it.0);
                put(out, properties.len() as u32);
                for (name, value) in properties {
                    put_bytes(out, name.as_bytes());
                    sorted(value, out);
                }
            }
            Amf0Value::StrictArray(values) => {
                out.push(2);
                put(out, values.len() as u32);
                values.iter().for_each(|it| sorted(it, out));
            }
            leaf => {
                out.push(3);
                out.extend(serialize(&vec![leaf.clone()]).expect("it was read"));
            }
        }
    }
    let mut out = Vec::new();
    for value in Values::decode(bytes).ok()? {
        sorted(&owned(value), &mut out);
    }
    Some(out)
}

fn encoded(bytes: &[u8]) -> Option<Vec<u8>> {
    let values: Vec<_> = Values::decode(bytes).ok()?.map(owned).collect();
    let real = serialize(&values).expect("it was read");
    // Where nothing has an order to choose, the bytes themselves have to be the same.
    if is_ordered(
        &Values::decode(bytes)
            .expect("it was read")
            .collect::<Vec<_>>(),
    ) {
        let ours = kodecs_rtmp_wire::amf0_encoded(bytes).expect("the real one wrote it");
        assert_eq!(real, ours.bytes(), "encoded {bytes:02x?}");
    }
    canonical(&real)
}

fn is_ordered(values: &[Value<'_>]) -> bool {
    values.iter().all(|value| match value {
        Value::Object(properties) => {
            let values: Vec<_> = properties.map(|it| it.1).collect();
            values.len() < 2 && is_ordered(&values)
        }
        Value::StrictArray(values) => is_ordered(&values.collect::<Vec<_>>()),
        _ => true,
    })
}

fn random(rng: &mut StdRng, count: usize) -> Vec<u8> {
    let mut bytes = vec![0; count];
    rng.fill_bytes(&mut bytes);
    bytes
}

fn amf0_value(rng: &mut StdRng, depth: usize, out: &mut Vec<u8>) {
    // One in some values is a chain that is about as deep as is allowed.
    if depth == 0 && rng.random_ratio(1, 40) {
        for _ in 0..rng.random_range(62..=66) {
            match rng.random_range(0..3) {
                0 => out.extend_from_slice(&[10, 0, 0, 0, 1]),
                1 => out.extend_from_slice(&[3, 0, 1, b'a']),
                _ => out.extend_from_slice(&[8, 0, 0, 0, 9, 0, 1, b'a']),
            }
        }
        out.push(5);
        let ends = rng.random_range(0..70);
        out.extend([0, 0, 9].repeat(ends));
        return;
    }
    let name = |rng: &mut StdRng, out: &mut Vec<u8>| {
        let text = ["", "a", "b", "app", "tcUrl", "\u{e9}"][rng.random_range(0..6)];
        out.extend_from_slice(&(text.len() as u16).to_be_bytes());
        out.extend_from_slice(text.as_bytes());
    };
    let containers = if depth < 4 { 11 } else { 7 };
    match rng.random_range(0..containers) {
        0 => {
            out.push(0);
            out.extend(random(rng, 8));
        }
        1 => out.extend_from_slice(&[1, rng.random_range(0..3)]),
        2 | 3 => {
            out.push(2);
            name(rng, out);
        }
        4 => out.push(5),
        5 => out.push(6),
        // Rarely a marker that nobody knows.
        6 => out.push(if rng.random_ratio(1, 20) {
            rng.random()
        } else {
            5
        }),
        7 | 8 => {
            let count = rng.random_range(0..5_u32);
            out.push(10);
            out.extend_from_slice(&count.to_be_bytes());
            (0..count).for_each(|_| amf0_value(rng, depth + 1, out));
        }
        kind => {
            out.push(if kind == 9 { 3 } else { 8 });
            if kind == 10 {
                out.extend(random(rng, 4));
            }
            for _ in 0..rng.random_range(0..5) {
                name(rng, out);
                amf0_value(rng, depth + 1, out);
            }
            out.extend_from_slice(&[0, 0, 9]);
        }
    }
}

fn amf0_input(rng: &mut StdRng) -> Vec<u8> {
    let mut out = Vec::new();
    for _ in 0..rng.random_range(1..4) {
        amf0_value(rng, 0, &mut out);
    }
    mutate(rng, &mut out, 0);
    out
}

/// Half of the time, changes a few bytes after the first `keep`, or how many there are.
fn mutate(rng: &mut StdRng, bytes: &mut Vec<u8>, keep: usize) {
    if bytes.len() <= keep || rng.random() {
        return;
    }
    for _ in 0..rng.random_range(1..4) {
        let at = rng.random_range(keep..=bytes.len());
        match rng.random_range(0..4) {
            0 => bytes.truncate(at),
            1 => bytes.insert(at, rng.random()),
            2 if at < bytes.len() => bytes[at] = rng.random(),
            _ if at < bytes.len() => bytes[at] ^= 1 << rng.random_range(0..8),
            _ => {}
        }
    }
}

// ---- The handshake

fn seed_of(bytes: &[u8]) -> u64 {
    u64::from_le_bytes(bytes.try_into().expect("8 bytes"))
}

/// The random bytes that the real one takes from its generator with this seed: a packet 1 without its first 8, and a
/// packet 2.
fn random_of(seed: u64) -> Vec<u8> {
    let mut rng = StdRng::seed_from_u64(seed);
    let mut bytes = vec![0; 2 * 1536 - 8];
    let (first, second) = bytes.split_at_mut(1536 - 8);
    rng.fill_bytes(first);
    rng.fill_bytes(second);
    bytes
}

const HANDSHAKE: usize = 2 + 8 + 2 * 1536 - 8;

fn handshake(bytes: &[u8]) -> Option<Vec<u8>> {
    let (flags, rest) = split_byte(bytes);
    let (split, rest) = split_byte(rest);
    let (seed, rest) = rest.split_at_checked(8)?;
    let (random, rest) = rest.split_at_checked(2 * 1536 - 8)?;
    let seed = seed_of(seed);
    if random_of(seed) != random {
        // The real one can't be given random bytes, so such an input is only for the interpreter.
        return None;
    }
    let peer = if flags % 2 == 0 {
        PeerType::Server
    } else {
        PeerType::Client
    };
    enum State {
        Initial(Handshake),
        Next(HandshakeInProgress),
    }
    let mut state = State::Initial(Handshake::with_seed(peer, seed));
    let mut out = Vec::new();
    if flags / 2 % 2 == 1 {
        let State::Initial(first) = state else {
            unreachable!()
        };
        let (next, sent) = first.generate_outbound_p0_and_p1();
        out.extend(sent);
        state = State::Next(HandshakeInProgress::WaitingForP0(next));
    }
    let mut pieces = Pieces {
        rest,
        seed: u32::from(split),
    };
    loop {
        let piece = pieces.next();
        let step = match state {
            State::Initial(it) => it.process_bytes(piece),
            State::Next(it) => it.process_bytes(piece),
        };
        match step {
            Ok(HandshakeStep::InProgress {
                handshake,
                response_bytes,
            }) => {
                out.extend(response_bytes);
                out.push(0);
                state = State::Next(handshake);
            }
            Ok(HandshakeStep::Completed {
                response_bytes,
                remaining_bytes,
            }) => {
                out.extend(response_bytes);
                out.push(1);
                put_bytes(&mut out, &remaining_bytes);
                break;
            }
            Err(_) => {
                out.push(2);
                break;
            }
        }
        if pieces.rest.is_empty() {
            break;
        }
    }
    Some(out)
}

fn handshake_input(rng: &mut StdRng) -> Vec<u8> {
    let mut out = vec![rng.random_range(0..4), rng.random()];
    if rng.random_ratio(1, 4) {
        out[1] = 0;
    }
    let seed: u64 = rng.random();
    out.extend_from_slice(&seed.to_le_bytes());
    out.extend(random_of(seed));
    // The peer is mostly a real one of the other side. If it is of ours, its digest has the wrong key.
    let peer = if (out[0] % 2 == 0) == rng.random_ratio(7, 8) {
        PeerType::Client
    } else {
        PeerType::Server
    };
    let (_, sent) = Handshake::with_seed(peer, rng.random()).generate_outbound_p0_and_p1();
    if rng.random_ratio(1, 6) {
        // As the first version of the handshake, which has no digest.
        out.push(3);
        out.extend(random(rng, 1536));
    } else {
        out.extend(sent);
    }
    let more = rng.random_range(0..1600);
    out.extend(random(rng, more));
    if rng.random_ratio(1, 4) {
        mutate(rng, &mut out, HANDSHAKE);
    }
    out
}

// ---- Chunks

fn chunks(bytes: &[u8]) -> Vec<u8> {
    let (seed, rest) = split_byte(bytes);
    let mut out = Vec::new();
    decode_chunks(rest, seed, &mut out);
    out
}

fn decode_chunks(bytes: &[u8], seed: u8, out: &mut Vec<u8>) {
    let mut decoder = ChunkDeserializer::new();
    let mut pieces = Pieces {
        rest: bytes,
        seed: u32::from(seed),
    };
    loop {
        let mut piece = pieces.next();
        loop {
            match decoder.get_next_message(piece) {
                Ok(Some(message)) => {
                    out.push(1);
                    put(out, message.timestamp.value);
                    put(out, message.message_stream_id);
                    out.push(message.type_id);
                    put_bytes(out, &message.data);
                    if let Ok(number) = <[u8; 4]>::try_from(&message.data[..]) {
                        let number = u32::from_be_bytes(number);
                        match message.type_id {
                            1 => out.push(u8::from(
                                decoder.set_max_chunk_size(number as usize).is_ok(),
                            )),
                            2 => decoder.abort(number),
                            _ => {}
                        }
                    }
                }
                Ok(None) => break,
                Err(error) => {
                    put_chunk_error(error, out);
                    if let Err(error) = decoder.get_next_message(&[]) {
                        put_chunk_error(error, out);
                    }
                    return;
                }
            }
            piece = &[];
        }
        if pieces.rest.is_empty() {
            break;
        }
    }
    put(out, decoder.get_max_chunk_size() as u32);
}

fn put_chunk_error(error: ChunkDeserializationError, out: &mut Vec<u8>) {
    use ChunkDeserializationError as Error;
    match error {
        Error::NoPreviousChunkOnStream { csid } => {
            out.push(200);
            put(out, csid);
        }
        Error::ChunkStreamLimit => out.push(201),
        Error::AssemblyLimit => out.push(202),
        Error::InputLimit => out.push(203),
        Error::InconsistentMessage { csid } => {
            out.push(204);
            put(out, csid);
        }
        Error::Poisoned => out.push(205),
        error => panic!("{error} is new"),
    }
}

/// Chunks as a peer may write them: many chunk streams at once, and each form of a header.
fn chunks_input(rng: &mut StdRng) -> Vec<u8> {
    const STREAMS: [u32; 9] = [2, 3, 4, 63, 64, 65, 319, 320, 65599];
    struct Open {
        length: usize,
        left: usize,
        extended: Option<u32>,
    }
    let mut out = vec![if rng.random() { 0 } else { rng.random() }];
    let mut open: HashMap<u32, Open> = HashMap::new();
    let mut max_chunk = 128;
    let many = rng.random_ratio(1, 30);
    let steps = if many {
        rng.random_range(250..262)
    } else {
        rng.random_range(1..24)
    };
    for step in 0..steps {
        let csid = if many {
            2 + step
        } else {
            let most = rng.random_range(1..=STREAMS.len());
            STREAMS[rng.random_range(0..most)]
        };
        let last = open.get(&csid);
        let continues = last.is_some_and(|it| it.left > 0);
        // Mostly what is allowed.
        let format = if continues && !rng.random_ratio(1, 60) {
            3
        } else if last.is_some() || rng.random_ratio(1, 100) {
            rng.random_range(0..4)
        } else {
            0
        };
        match csid {
            2..=63 => out.push(format << 6 | csid as u8),
            64..=319 => out.extend_from_slice(&[format << 6, (csid - 64) as u8]),
            _ => {
                out.push(format << 6 | 1);
                out.extend_from_slice(&((csid - 64) as u16).to_le_bytes());
            }
        }
        let mut length = last.map_or(0, |it| it.length);
        let mut extended = last.and_then(|it| it.extended);
        let mut kind = 9;
        let mut promised = None;
        if format < 3 {
            let time: u32 = [0, 1, 40, 0xff_fffe, 0xff_ffff][rng.random_range(0..5)];
            extended = (time == 0xff_ffff)
                .then(|| [0, 5, 0xff_ffff, 0x100_0000, u32::MAX][rng.random_range(0..5)]);
            out.extend_from_slice(&time.to_be_bytes()[1..]);
        }
        if format < 2 {
            kind = if many {
                9
            } else {
                [1, 2, 3, 8, 9, 20][rng.random_range(0..6)]
            };
            length = match kind {
                1 | 2 => 4,
                _ if many => 0,
                _ => [0, 1, 127, 128, 129, 300, 700][rng.random_range(0..7)],
            };
            if !many && rng.random_ratio(1, 60) {
                // Four of these are all that we keep.
                promised = Some(0xff_ffff);
            }
            let sent = promised.unwrap_or(length as u32);
            out.extend_from_slice(&sent.to_be_bytes()[1..]);
            out.push(kind);
        }
        if format < 1 {
            out.extend_from_slice(&rng.random_range(0..3_u32).to_le_bytes());
        }
        if let Some(time) = extended {
            out.extend_from_slice(&time.to_be_bytes());
        }
        let left = if continues { open[&csid].left } else { length };
        let left = promised.map_or(left, |it| it as usize);
        let count = left.min(max_chunk);
        if (kind == 1 || kind == 2) && length == 4 && format < 2 && promised.is_none() {
            let number = if kind == 2 {
                let csid = STREAMS[rng.random_range(0..3)];
                if let Some(it) = open.get_mut(&csid) {
                    it.left = 0;
                }
                csid
            } else {
                let size =
                    [0, 1, 7, 128, 130, 4096, 0x7fff_ffff, 0x8000_0000][rng.random_range(0..8)];
                if (1..0x8000_0000).contains(&size) {
                    max_chunk = size as usize;
                }
                size
            };
            // With a chunk size below 4 it doesn't fit, and then the rest is wrong, which is as good.
            out.extend_from_slice(&number.to_be_bytes());
            open.insert(
                csid,
                Open {
                    length,
                    left: 0,
                    extended,
                },
            );
            continue;
        }
        let count = count.min(20_000);
        out.extend(random(rng, count));
        open.insert(
            csid,
            Open {
                length,
                left: left - count,
                extended,
            },
        );
    }
    if rng.random_ratio(1, 3) {
        mutate(rng, &mut out, 1);
    }
    out
}

fn serializer(bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut wire = Vec::new();
    let mut encoder = ChunkSerializer::new();
    let mut timestamp = 0_u32;
    for step in bytes.chunks_exact(8) {
        let &[what, options, stream, low, high, time, scale, fill] = step else {
            unreachable!()
        };
        timestamp = timestamp.wrapping_add(u32::from(time).rotate_right(u32::from(scale % 32)));
        let size = u32::from(low) + u32::from(high) * 256;
        if what % 16 == 0 {
            let size = size | u32::from(options / 128) << 31;
            let packet = encoder.set_max_chunk_size(size, RtmpTimestamp::new(timestamp));
            out.push(u8::from(packet.is_ok()));
            if let Ok(packet) = packet {
                wire.extend(packet.bytes);
            }
            continue;
        }
        let kind = match what / 16 {
            0..=3 => 9,
            4..=7 => 8,
            8 | 9 => 20,
            10 => 18,
            11 => 5,
            kind => kind + 1,
        };
        let data: Vec<u8> = (0..size % 1024)
            .map(|i| (u32::from(fill) + i * 7) as u8)
            .collect();
        let message = MessagePayload {
            timestamp: RtmpTimestamp::new(timestamp),
            type_id: kind,
            message_stream_id: u32::from(stream % 3),
            data: Bytes::from(data),
        };
        let packet = encoder.serialize(&message, options % 8 == 0, options / 8 % 4 == 0);
        wire.extend(packet.expect("it is short").bytes);
        out.push(1);
    }
    put_bytes(&mut out, &wire);
    decode_chunks(&wire, 0, &mut out);
    out
}
