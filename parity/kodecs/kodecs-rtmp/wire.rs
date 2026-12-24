//! The cases of `rattle/kodecs_rtmp_wire/src/cases.rt` that need what is private to `kodecs-rtmp`, over the real one.
//! `../patch.sh` makes this a module of that crate.

use bytes::{Bytes, BytesMut};
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

use crate::chunk_io::{ChunkDeserializationError, ChunkDeserializer, ChunkSerializer};
use crate::handshake::{Handshake, HandshakeInProgress, HandshakeStep, PeerType};
use crate::messages::MessagePayload;
use crate::time::RtmpTimestamp;

pub fn put(out: &mut Vec<u8>, number: u32) {
    out.extend_from_slice(&number.to_le_bytes());
}

pub fn put_bytes(out: &mut Vec<u8>, bytes: &[u8]) {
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

pub fn split_byte(bytes: &[u8]) -> (u8, &[u8]) {
    bytes
        .split_first()
        .map_or((0, bytes), |(first, rest)| (*first, rest))
}

// ---- The handshake

fn seed_of(bytes: &[u8]) -> u64 {
    u64::from_le_bytes(bytes.try_into().expect("8 bytes"))
}

/// The random bytes that the real one takes from its generator with this seed: a packet 1 without its first 8, and a
/// packet 2.
pub fn random_of(seed: u64) -> Vec<u8> {
    let mut rng = StdRng::seed_from_u64(seed);
    let mut bytes = vec![0; 2 * 1536 - 8];
    let (first, second) = bytes.split_at_mut(1536 - 8);
    rng.fill_bytes(first);
    rng.fill_bytes(second);
    bytes
}

pub fn handshake(bytes: &[u8]) -> Option<Vec<u8>> {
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

/// The first packets of a client, or of a server.
pub fn opening(is_client: bool, seed: u64) -> Vec<u8> {
    let peer = if is_client {
        PeerType::Client
    } else {
        PeerType::Server
    };
    Handshake::with_seed(peer, seed)
        .generate_outbound_p0_and_p1()
        .1
}

// ---- Chunks

pub fn chunks(bytes: &[u8]) -> Vec<u8> {
    let (seed, rest) = split_byte(bytes);
    let mut out = Vec::new();
    decode_chunks(rest, seed, &mut out);
    out
}

fn decode_chunks(bytes: &[u8], seed: u8, out: &mut Vec<u8>) {
    let mut decoder = ChunkDeserializer::new();
    let mut max_chunk = 128;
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
                            1 => {
                                let is_set = decoder.set_max_chunk_size(number as usize).is_ok();
                                if is_set {
                                    max_chunk = number;
                                }
                                out.push(u8::from(is_set));
                            }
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
    put(out, max_chunk);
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

pub fn serializer(bytes: &[u8]) -> Vec<u8> {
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
                wire.extend(packet);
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
        // It has a function of its own for appending, which never writes the longer header.
        if options % 8 != 0 && options / 8 % 2 == 0 {
            let mut appended = BytesMut::from(&wire[..]);
            let result = encoder.serialize_into(&mut appended, &message);
            result.expect("it is short");
            wire = appended.into();
        } else {
            wire.extend(
                encoder
                    .serialize(&message, options % 8 == 0)
                    .expect("it is short"),
            );
        }
        out.push(1);
    }
    put_bytes(&mut out, &wire);
    decode_chunks(&wire, 0, &mut out);
    out
}
