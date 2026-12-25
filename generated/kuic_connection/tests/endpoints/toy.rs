//! Reads and writes the packets of `Connection::insecure`, whose keys are numbers that anyone knows. It is written apart from the port.

pub const INITIAL: u8 = 0;
pub const HANDSHAKE: u8 = 1;
pub const DATA: u8 = 2;

const TAG: usize = 16;

/// A packet as its frames, with the header that they came in or are to go in.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Packet {
    pub level: u8,
    pub from_client: bool,
    pub number: u64,
    /// How many times the keys of 1-RTT changed.
    pub phase: u64,
    pub to: Vec<u8>,
    /// Only a long header has it.
    pub from: Vec<u8>,
    pub token: Vec<u8>,
    pub payload: Vec<u8>,
}

/// One frame: its type, and all behind that.
pub type Frame = (u64, Vec<u8>);

fn step(sum: u64, word: u64) -> u64 {
    (sum ^ word).wrapping_mul(0x100_0000_01b3)
}

/// The keys of Initial packets, from the ID that the client's first one went to.
fn initial(first: &[u8]) -> u64 {
    let secret = first.iter().fold(0x811c_9dc5_u32, |secret, &byte| {
        (secret ^ u32::from(byte)).wrapping_mul(0x0100_0193)
    });
    secret.into()
}

fn mask(number_at: usize, packet: &[u8]) -> u8 {
    packet[number_at + 4] ^ packet[number_at + 4 + 15].rotate_left(3)
}

pub fn varint(number: u64) -> Vec<u8> {
    match number {
        0..64 => vec![number as u8],
        64..16384 => (number as u16 | 0x4000).to_be_bytes().to_vec(),
        _ => (number as u32 | 0x8000_0000).to_be_bytes().to_vec(),
    }
}

/// Takes a number off the front.
pub fn take(bytes: &mut &[u8]) -> u64 {
    let len = 1 << (bytes[0] >> 6);
    let mut number = u64::from(take_bytes(bytes, 1)[0] & 0x3f);
    for _ in 1..len {
        number = number << 8 | u64::from(take_bytes(bytes, 1)[0]);
    }
    number
}

fn take_bytes<'a>(bytes: &mut &'a [u8], len: usize) -> &'a [u8] {
    let (first, rest) = bytes.split_at(len);
    *bytes = rest;
    first
}

fn take_prefixed(bytes: &mut &[u8]) -> Vec<u8> {
    let len = take(bytes) as usize;
    take_bytes(bytes, len).to_vec()
}

impl Packet {
    fn secret(&self, first: &[u8]) -> u64 {
        let secret = match self.level {
            INITIAL => initial(first),
            HANDSHAKE => 1 << 32,
            _ => (2 << 32) + self.phase,
        };
        secret.wrapping_mul(2) + u64::from(!self.from_client)
    }

    fn tag(&self, first: &[u8], bytes: &[u8]) -> [u8; TAG] {
        let start = [self.secret(first), 0, self.number]
            .into_iter()
            .fold(0xcbf2_9ce4_8422_2325, step);
        let sum = bytes
            .iter()
            .fold(start, |sum, &byte| step(sum, byte.into()));
        u128::from(sum).to_le_bytes()
    }

    /// The bytes that its sender would send. `first` is the ID that the client's first Initial went to.
    pub fn seal(&self, first: &[u8]) -> Vec<u8> {
        let mut payload = self.payload.clone();
        payload.resize(payload.len().max(4), 0);
        let number = (self.number as u16).to_be_bytes();
        let mut out;
        if self.level == DATA {
            out = vec![0x41 | (self.phase as u8 & 1) << 2];
            out.extend(&self.to);
        } else {
            out = vec![if self.level == INITIAL { 0xc1 } else { 0xe1 }, 0, 0, 0, 1];
            for id in [&self.to, &self.from] {
                out.push(id.len() as u8);
                out.extend(id);
            }
            if self.level == INITIAL {
                out.extend(varint(self.token.len() as u64));
                out.extend(&self.token);
            }
            out.extend(varint((number.len() + payload.len() + TAG) as u64));
        }
        let number_at = out.len();
        out.extend(number);
        out.extend(payload);
        out.extend(self.tag(first, &out));
        let mask = mask(number_at, &out);
        out[number_at] ^= mask.rotate_left(1);
        out[number_at + 1] ^= mask.rotate_left(2);
        out[0] ^= mask & if self.level == DATA { 0x1f } else { 0x0f };
        out
    }

    pub fn frames(&self) -> Vec<Frame> {
        frames(&self.payload)
    }

    pub fn has(&self, kind: u64) -> bool {
        self.frames().iter().any(|it| it.0 == kind)
    }

    /// The numbers that its ACK has.
    pub fn acked(&self) -> Vec<u64> {
        let mut all = Vec::new();
        for (_, body) in self.frames().iter().filter(|it| matches!(it.0, 2 | 3)) {
            let mut body = &body[..];
            let mut largest = take(&mut body);
            let _delay = take(&mut body);
            let more = take(&mut body);
            let mut len = take(&mut body);
            all.extend(largest - len..=largest);
            for _ in 0..more {
                largest = largest - len - take(&mut body) - 2;
                len = take(&mut body);
                all.extend(largest - len..=largest);
            }
        }
        all
    }
}

/// Opens all packets of a datagram, or panics. Its numbers have to be small, and IDs of 1-RTT to have 8 bytes.
pub fn open(mut bytes: &[u8], from_client: bool, first: &[u8]) -> Vec<Packet> {
    let mut all = Vec::new();
    while !bytes.is_empty() {
        let mut rest = bytes;
        let flags = take_bytes(&mut rest, 1)[0];
        let mut it = Packet {
            from_client,
            level: DATA,
            ..Packet::default()
        };
        let len;
        if flags & 0x80 == 0 {
            it.to = take_bytes(&mut rest, 8).to_vec();
            len = rest.len();
        } else {
            it.level = match flags >> 4 & 3 {
                0 => INITIAL,
                2 => HANDSHAKE,
                other => panic!("a packet of type {other}"),
            };
            assert_eq!(take_bytes(&mut rest, 4), [0, 0, 0, 1]);
            it.to = take_prefixed(&mut rest);
            it.from = take_prefixed(&mut rest);
            if it.level == INITIAL {
                it.token = take_prefixed(&mut rest);
            }
            len = take(&mut rest) as usize;
        }
        let number_at = bytes.len() - rest.len();
        let (packet, later) = bytes.split_at(number_at + len);
        bytes = later;
        let mut packet = packet.to_vec();
        let mask = mask(number_at, &packet);
        packet[0] ^= mask & if it.level == DATA { 0x1f } else { 0x0f };
        let payload_at = number_at + usize::from(packet[0] & 3) + 1;
        for at in number_at..payload_at {
            packet[at] ^= mask.rotate_left((at - number_at) as u32 + 1);
            it.number = it.number << 8 | u64::from(packet[at]);
        }
        let (packet, tag) = packet.split_at(packet.len() - TAG);
        // The bit only says whether it's odd.
        if it.level == DATA {
            it.phase = u64::from(packet[0] >> 2 & 1);
        }
        assert_eq!(it.tag(first, packet), tag, "no key opens it");
        it.payload = packet[payload_at..].to_vec();
        all.push(it);
    }
    all
}

/// Takes frames apart, without PADDING.
pub fn frames(mut bytes: &[u8]) -> Vec<Frame> {
    let mut all = Vec::new();
    while !bytes.is_empty() {
        let kind = take(&mut bytes);
        let mut rest = bytes;
        let mut numbers = |count: u64| (0..count).for_each(|_| _ = take(&mut rest));
        match kind {
            0 => continue,
            0x01 | 0x1e | 0x1f => {}
            0x02 | 0x03 => {
                numbers(2);
                let more = take(&mut rest);
                (0..=2 * more).for_each(|_| _ = take(&mut rest));
                if kind == 3 {
                    (0..3).for_each(|_| _ = take(&mut rest));
                }
            }
            0x04 => numbers(3),
            0x24 | 0xaf => numbers(4),
            0x05 | 0x11 | 0x15 => numbers(2),
            0x10 | 0x12 | 0x13 | 0x14 | 0x16 | 0x17 | 0x19 => numbers(1),
            0x06 => {
                numbers(1);
                take_prefixed(&mut rest);
            }
            0x07 | 0x31 => _ = take_prefixed(&mut rest),
            0x08..=0x0f => {
                numbers(1 + (kind >> 2 & 1));
                if kind & 2 == 0 {
                    rest = &[];
                } else {
                    take_prefixed(&mut rest);
                }
            }
            0x18 => {
                numbers(2);
                let len = take_bytes(&mut rest, 1)[0];
                take_bytes(&mut rest, usize::from(len) + 16);
            }
            0x1a | 0x1b => _ = take_bytes(&mut rest, 8),
            0x1c | 0x1d => {
                numbers(1 + u64::from(kind == 0x1c));
                take_prefixed(&mut rest);
            }
            0x30 => rest = &[],
            0x9f81a6 => {
                numbers(1);
                take_bytes(&mut rest, 6);
            }
            0x9f81a7 => {
                numbers(1);
                take_bytes(&mut rest, 18);
            }
            other => panic!("a frame of type {other:#x}"),
        }
        let (body, later) = bytes.split_at(bytes.len() - rest.len());
        all.push((kind, body.to_vec()));
        bytes = later;
    }
    all
}
