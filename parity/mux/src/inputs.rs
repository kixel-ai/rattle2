//! Random inputs that are mostly good, so that they get past the first check.

use rand::{Rng, RngExt};
use rand_pcg::Pcg64Mcg;

/// What a sample's flags may be. The last three each say that it is no sync sample.
const FLAGS: [u32; 5] = [0, 0x0200_0000, 0x0101_0000, 0x0001_0000, 0x0100_0000];

fn bytes(random: &mut Pcg64Mcg, count: usize) -> Vec<u8> {
    let mut all = vec![0; count];
    random.fill_bytes(&mut all);
    all
}

fn pick<T: Copy>(random: &mut Pcg64Mcg, all: &[T]) -> T {
    all[random.random_range(0..all.len())]
}

/// Changes, repeats or cuts off a few bytes.
fn damage(random: &mut Pcg64Mcg, data: &mut Vec<u8>) {
    for _ in 0..random.random_range(1..4) {
        if data.is_empty() {
            return;
        }
        let at = random.random_range(0..data.len());
        match random.random_range(0..6) {
            0 => data[at] = random.random(),
            1 => data[at] = pick(random, &[0, 1, 7, 8, 9, 16, 127, 128, 255]),
            2 => data[at] ^= 1 << random.random_range(0..8),
            3 => data.truncate(at),
            4 => {
                let end = (at + random.random_range(1..9)).min(data.len());
                let part = data[at..end].to_vec();
                data.splice(at..at, part);
            }
            _ => {
                let end = (at + random.random_range(1..9)).min(data.len());
                data.drain(at..end);
            }
        }
    }
}

fn unit(random: &mut Pcg64Mcg) -> Vec<u8> {
    let mut unit = Vec::new();
    if random.random_bool(0.9) {
        // Parameter sets, delimiters, slices and SEI of both codecs.
        let headers = [
            0x67, 0x68, 0x09, 0x65, 0x41, 0x06, 0x40, 0x42, 0x44, 0x46, 0x26, 0x02, 0x4e,
        ];
        unit.push(pick(random, &headers));
    }
    if random.random_bool(0.2) {
        // SEI messages, some with a long type.
        for _ in 0..random.random_range(0..3) {
            unit.extend(vec![255; pick(random, &[0, 0, 0, 1, 2])]);
            let size = random.random_range(0..6);
            unit.extend([random.random_range(0..7), size]);
            unit.extend(bytes(random, size.into()));
        }
        unit.push(0x80);
        return unit;
    }
    for _ in 0..random.random_range(0..10) {
        unit.push(match random.random_range(0..3) {
            0 => random.random(),
            1 => 0,
            _ => random.random_range(0..5),
        });
    }
    unit
}

pub fn annexb(random: &mut Pcg64Mcg) -> Vec<u8> {
    let size = random.random_range(0..6);
    let mut data = vec![size, random.random(), random.random()];
    let is_prefixed = random.random_bool(0.4);
    let mut body = Vec::new();
    for _ in 0..random.random_range(0..6) {
        let unit = unit(random);
        if is_prefixed {
            let len = (unit.len() as u32).to_be_bytes();
            body.extend_from_slice(&len[4 - usize::from(size.clamp(1, 4))..]);
        } else {
            body.extend_from_slice(pick(random, &[&[0, 0, 1][..], &[0, 0, 0, 1]]));
        }
        body.extend(unit);
    }
    if random.random_bool(0.2) {
        damage(random, &mut body);
    }
    if random.random_bool(0.3) {
        // What `from_length_prefixed` takes for the parameter sets.
        let mut sets = vec![0, 0, 0, 1];
        sets.extend(unit(random));
        data[2] = sets.len() as u8;
        sets.append(&mut body);
        body = sets;
    }
    data.append(&mut body);
    data
}

pub fn av1(random: &mut Pcg64Mcg) -> Vec<u8> {
    let mut data = bytes(random, 4);
    if random.random_bool(0.5) {
        // All of it at once.
        data[1] = 255;
        data[2] = 0;
    }
    let mut body = Vec::new();
    if random.random_bool(0.05) {
        body.extend([0x81, 4, 12, 0]);
    }
    let count = if random.random_bool(0.03) {
        40
    } else {
        random.random_range(0..9)
    };
    for _ in 0..count {
        let kind: u8 = if count == 40 {
            pick(random, &[5, 5, 5, 1, 2, 15])
        } else {
            pick(random, &[1, 1, 2, 2, 3, 4, 5, 6, 6, 6, 7, 8, 0, 9, 15])
        };
        let has_extension = random.random_bool(0.2);
        let has_size = random.random_bool(0.95);
        body.push(kind << 3 | u8::from(has_extension) << 2 | u8::from(has_size) << 1);
        if has_extension {
            body.push(random.random());
        }
        let size: u32 = random.random_range(0..12);
        if has_size {
            // A size may have more bytes than it needs.
            let mut left = pick(random, &[1, 1, 1, 1, 2, 7, 8, 9]);
            let mut rest = if random.random_bool(0.01) {
                random.random::<u64>() >> random.random_range(8..40)
            } else {
                size.into()
            };
            while left > 1 || rest > 127 {
                body.push(rest as u8 | 128);
                rest >>= 7;
                left = (left - 1).max(1);
            }
            body.push(rest as u8);
        }
        body.extend(bytes(random, size as usize));
    }
    if random.random_bool(0.2) {
        damage(random, &mut body);
    }
    data.append(&mut body);
    data
}

pub fn times(random: &mut Pcg64Mcg) -> Vec<u8> {
    let count = random.random_range(20..130);
    bytes(random, count)
}

fn atom(random: &mut Pcg64Mcg, kind: &[u8; 4], body: &[u8], is_last: bool) -> Vec<u8> {
    let len = body.len() as u32;
    let mut all = Vec::new();
    match random.random_range(0..12) {
        0 if is_last => {
            all.extend([0; 4]);
            all.extend(kind);
        }
        1 | 2 => {
            all.extend([0, 0, 0, 1]);
            all.extend(kind);
            all.extend((u64::from(len) + 16).to_be_bytes());
        }
        _ => {
            all.extend((len + 8).to_be_bytes());
            all.extend(kind);
        }
    }
    all.extend(body);
    all
}

fn junk(random: &mut Pcg64Mcg) -> Vec<u8> {
    let count = random.random_range(0..9);
    let body = bytes(random, count);
    atom(random, b"zzzz", &body, false)
}

fn tfhd(random: &mut Pcg64Mcg) -> Vec<u8> {
    let mut flags: u32 = 0x02_0000;
    for bit in [1, 3, 4, 5] {
        if random.random_bool(0.4) {
            flags |= 1 << bit;
        }
    }
    if random.random_bool(0.03) {
        flags |= 1;
    }
    let mut body = flags.to_be_bytes().to_vec();
    body.extend([0, 0, 0, 1]);
    if flags & 1 != 0 {
        body.extend([0; 8]);
    }
    if flags & 2 != 0 {
        body.extend([0, 0, 0, 1]);
    }
    if flags & 8 != 0 {
        body.extend(random.random_range(0..40_u32).to_be_bytes());
    }
    if flags & 16 != 0 {
        body.extend(random.random_range(1..6_u32).to_be_bytes());
    }
    if flags & 32 != 0 {
        body.extend(pick(random, &FLAGS).to_be_bytes());
    }
    body
}

fn tfdt(random: &mut Pcg64Mcg) -> Vec<u8> {
    let time = pick(random, &[0, 0, 90_000, 5_000_000_000, u64::MAX, 1 << 61]);
    if random.random_bool(0.5) {
        [&[1, 0, 0, 0][..], &time.to_be_bytes()].concat()
    } else {
        [[0; 4], (time as u32).to_be_bytes()].concat()
    }
}

/// A run, and where in it its data offset goes.
fn trun(random: &mut Pcg64Mcg, has_offset: bool) -> (Vec<u8>, Option<usize>) {
    let version: u32 = random.random_range(0..2);
    let mut flags = version << 24 | u32::from(has_offset);
    for bit in [2, 8, 9, 10, 11] {
        if random.random_bool(0.4) {
            flags |= 1 << bit;
        }
    }
    let count: u32 = if flags & 0xf00 == 0 && random.random_bool(0.02) {
        pick(random, &[4000, 5000, 131_073, u32::MAX])
    } else {
        random.random_range(0..5)
    };
    let mut body = flags.to_be_bytes().to_vec();
    body.extend(count.to_be_bytes());
    let place = has_offset.then_some(body.len());
    if has_offset {
        body.extend([0; 4]);
    }
    if flags & 4 != 0 {
        body.extend(pick(random, &FLAGS).to_be_bytes());
    }
    for index in 0..if flags & 0xf00 == 0 { 0 } else { count } {
        if flags & 0x100 != 0 {
            let small = random.random_range(1..40);
            body.extend(pick(random, &[small, small, small, 0, u32::MAX]).to_be_bytes());
        }
        if flags & 0x200 != 0 {
            let small = random.random_range(1..6_u32);
            body.extend(pick(random, &[small, small, small, small, 0]).to_be_bytes());
        }
        // The run has the first sample's flags already.
        if flags & 0x400 != 0 && !(index == 0 && flags & 4 != 0) {
            body.extend(pick(random, &FLAGS).to_be_bytes());
        }
        if flags & 0x800 != 0 {
            let small = random.random_range(0..90);
            body.extend(
                pick(random, &[small, small, small, 0_u32.wrapping_sub(small)]).to_be_bytes(),
            );
        }
    }
    (body, place)
}

pub fn fmp4(random: &mut Pcg64Mcg) -> Vec<u8> {
    // The scale is 1000 to 32000 mostly, and the time a small number.
    let options: u8 = random.random();
    let mut data = vec![options];
    if random.random_bool(0.9) {
        data.push(random.random::<u8>() / 8 * 8 + 2);
    } else {
        data.extend([7, 0, 0, 0, 0, 0, 1, 0x5f, 0x90]);
    }
    data.extend([random.random_range(0..6), random.random()]);
    if options / 4 % 2 == 1 {
        if random.random_bool(0.9) {
            data.extend([6, random.random(), random.random()]);
        } else {
            data.push(random.random::<u8>() / 8 * 8 + 4);
        }
        data.push(random.random::<u8>() / 8 * 8 + 2);
    }
    data.append(&mut fragment(random));
    data
}

/// A `moof` and its `mdat`, with other boxes now and then.
fn fragment(random: &mut Pcg64Mcg) -> Vec<u8> {
    let mut moof = atom(random, b"mfhd", &[0, 0, 0, 0, 0, 0, 0, 1], false);
    let mut places = Vec::new();
    for _ in 0..pick(random, &[1, 1, 1, 1, 2, 0]) {
        let mut traf = Vec::new();
        let tfhd = tfhd(random);
        traf.extend(atom(random, b"tfhd", &tfhd, false));
        if random.random_bool(0.97) {
            let tfdt = tfdt(random);
            traf.extend(atom(random, b"tfdt", &tfdt, false));
        }
        let mut inner = Vec::new();
        for index in 0..pick(random, &[1, 1, 1, 2, 3, 0]) {
            let has_offset = random.random_bool(if index == 0 { 0.8 } else { 0.2 });
            let (run, place) = trun(random, has_offset);
            let atom = atom(random, b"trun", &run, false);
            if let Some(place) = place {
                inner.push(traf.len() + atom.len() - run.len() + place);
            }
            traf.extend(atom);
        }
        if random.random_bool(0.1) {
            traf.extend(junk(random));
        }
        let atom = atom(random, b"traf", &traf, false);
        let start = moof.len() + atom.len() - traf.len();
        places.extend(inner.into_iter().map(|it| start + it));
        moof.extend(atom);
    }
    let moof_len = moof.len();
    let mut moof = atom(random, b"moof", &moof, false);
    let start = moof.len() - moof_len;
    let between = if random.random_bool(0.1) {
        junk(random)
    } else {
        Vec::new()
    };
    let count = random.random_range(0..60);
    let media = bytes(random, count);
    let mdat = atom(random, b"mdat", &media, true);
    let ahead = (moof.len() + between.len() + mdat.len() - media.len()) as i32;
    for (index, it) in (0..).zip(places) {
        // Mostly where the last run ended, or a bit off.
        let offset =
            ahead + index * random.random_range(0..25) - i32::from(random.random_bool(0.02));
        moof[start + it..start + it + 4].copy_from_slice(&offset.to_be_bytes());
    }
    let mut body = Vec::new();
    if random.random_bool(0.2) {
        body.extend(junk(random));
    }
    let mut parts = vec![moof, between, mdat];
    match random.random_range(0..60) {
        0 => parts.swap(0, 2),
        1 => drop(parts.remove(0)),
        2 => drop(parts.pop()),
        _ => {}
    }
    body.extend(parts.concat());
    if random.random_bool(0.05) {
        body.extend(bytes(random, 5));
    }
    if random.random_bool(0.15) {
        damage(random, &mut body);
        // moq-mux also reads these, and may refuse them. To the port they are like any box that it doesn't know.
        if body.windows(4).any(|it| {
            matches!(
                it,
                b"moov" | b"trak" | b"tref" | b"trex" | b"mfra" | b"tfra"
            )
        }) {
            return fragment(random);
        }
    }
    body
}

/// A script for frames. Most of the choices are its bytes' own.
pub fn writer(random: &mut Pcg64Mcg) -> Vec<u8> {
    let count = random.random_range(20..120);
    bytes(random, count)
}

pub fn remux(random: &mut Pcg64Mcg) -> Vec<u8> {
    // No scale of its own, nor cadence, so that the fragment starts at the same place.
    let options = random.random::<u8>() & 0b1100_1111 | 0b0010_1000;
    let mut data = vec![options, random.random(), random.random_range(0..15)];
    data.extend(bytes(random, 9));
    data.append(&mut fragment(random));
    data
}
