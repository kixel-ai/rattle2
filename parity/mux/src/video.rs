//! Frames of each codec for `rattle/moq_mux_fmp4/src/codec_cases.rt`: made of real parameter sets and headers, and of random ones.

use rand::RngExt;
use rand_pcg::Pcg64Mcg;

use crate::inputs::{bytes, damage, pick};

/// As moq-mux's own tests have them, and all but the last at 64x64 to 1440x1080. Of H.264: with bitstream restrictions, fields,
/// aspects and colours.
const AVC_SETS: [&[u8]; 7] = [
    b"\x67\x64\x00\x28\xac\xd9\x40\x5a\x02\x27\xe5\xc3\x84\x00\x00\x03\x00\x04\x00\x00\x03\x00\xca\x3c\x60\xc6\x58",
    b"\x67\x64\x00\x0a\xac\xd9\x44\x7b\xff\x00\x07\x00\x05\x10\x00\x00\x03\x00\x10\x00\x00\x03\x03\x28\xf1\x22\x59\x60",
    b"\x67\x64\x00\x0a\xac\xe4\x10\x9b\x01\x10\x00\x00\x03\x00\x10\x00\x00\x03\x03\x28\xf1\x22\x51\x20",
    b"\x67\xf4\x00\x15\x91\x9d\x02\x82\x1f\x89\xc0\x44\x00\x00\x03\x00\x04\x00\x00\x03\x00\xca\x7c\x50\xaa\x80",
    b"\x67\x64\x00\x1e\xac\xe4\x10\x9b\x01\x10\x00\x00\x03\x00\x10\x00\x00\x03\x03\x2e\x04\x00\x00\x89\x54\x40\x00\x11\x2a\x8e\x4c\x30\x07\x8b\x16\x89",
    b"\x67\x64\x00\x1e\xac\xd9\x40\xb4\x3d\x90",
    b"\x67\x42\xc0\x0a\xda\x10\x9b\x01\x6a\x12\x20\x12\x80\x00\x00\x03\x00\x80\x00\x00\x19\x07\x89\x13\x50",
];
const AVC_PPS: &[u8] = b"\x68\xeb\xe3\xcb\x22\xc0";

const HEVC_VPS: &[u8] = b"\x40\x01\x0c\x01\xff\xff\x01\x60\x00\x00\x03\x00\x90\x00\x00\x03\x00\x00\x03\x00\x5d\x95\x98\x09";
/// The second is of another layer, whose layout differs, and the fourth has a VUI that its reader refuses.
const HEVC_SETS: [&[u8]; 7] = [
    b"\x42\x01\x01\x01\x60\x00\x00\x03\x00\x90\x00\x00\x03\x00\x00\x03\x00\x5d\xa0\x02\x80\x80\x2d\x16\x59\x59\xa4\x93\x2b\xc0\x5a\x02\x00\x00\x03\x00\x02\x00\x00\x03\x00\x3c\x10",
    b"\x42\x09\x0e\x85\x92\x4c\xae\x00\x50\x30",
    b"\x42\x01\x01\x04\x08\x00\x00\x03\x00\x9f\xa8\x00\x00\x03\x00\x00\x1e\xa0\x10\x20\x41\x65\xba\x92\x4c\xae\x01\x00\x00\x03\x03\xe8\x00\x00\x61\xa8\x14\x04",
    b"\x42\x01\x01\x01\x60\x00\x00\x03\x00\x00\x03\x00\x00\x03\x00\x00\x03\x00\x96\xa0\x03\xc0\x80\x11\x07\xcb\x8a\xad\x3b\xa2\x4b\xb9\x08\x00\x00\x03\x00\x20\x05\x26\x5c\x00\x33\x7f\x98\x01",
    b"\x42\x01\x01\x02\x20\x00\x00\x03\x00\x90\x00\x00\x03\x00\x00\x03\x00\x1e\xa0\x20\x81\x04\xd9\x65\x65\x4a\x4c\x2f\x01\x6a\x12\x20\x12\x08\x00\x00\x03\x00\x08\x00\x00\x03\x00\xc8\x40",
    b"\x42\x01\x01\x01\x60\x00\x00\x03\x00\x90\x00\x00\x03\x00\x00\x03\x00\x3c\xa0\x20\x81\x05\x96\x56\x59\x24\xca\xf0\x16\x80\x80\x00\x00\x03\x00\x80\x00\x00\x0c\xb0\x0a\x48\x2f\x00\x07\xa1\x20\x00\xf4\x24\x40",
    b"\x42\x01\x01\x01\x60\x00\x00\x03\x00\x90\x00\x00\x03\x00\x00\x03\x00\x78\xa0\x02\xd0\x80\x11\x07\xcb\x96\x5d\x29\x08\x46\x45\xd5\x0c\x38\x04\x00\x00\x03\x00\x04\x00\x00\x03\x00\x79\x80\x17\x79\x44\x00\x02\xdc\x6c\x00\x00\xf4\x24\x04",
];
const HEVC_PPS: [&[u8]; 2] = [
    b"\x44\x01\xc1\x72\xb4\x62\x40",
    b"\x44\x09\x48\x57\x2b\x02\x2a\x01\x40",
];

/// Whole temporal units of libaom: one at 320x240 whose sequence says 640x480, and one with a decoder model.
const AV1_RESIZED: &[u8] = b"\x12\x00\x0a\x0b\x00\x00\x00\x24\xc4\xff\xdf\x12\xbe\x40\x10\x32\x0c\x12\x01\x3f\x77\xc0\x4f\xc0\x3b\xd0\xb4\x00\x82";
const AV1_MODELLED: &[u8] = b"\x12\x00\x0a\x20\x24\x00\x00\x00\x04\x00\x00\x00\x29\x78\x00\x00\x00\x0a\x53\x00\x00\x03\x5f\x91\x5f\x90\xbc\x3c\xff\xbc\xda\xf9\x20\x21\xa0\x04\x32\x10\x10\x01\x00\x40\x01\x18\x41\x83\x8e\x39\x82\x4b\x82\x80\xb4\x5c";

#[derive(Default)]
struct Bits(Vec<bool>);

impl Bits {
    fn put(&mut self, count: u32, value: u64) {
        self.0
            .extend((0..count).rev().map(|at| at < 64 && value >> at & 1 == 1));
    }

    fn golomb(&mut self, value: u32) {
        let coded = u64::from(value) + 1;
        let size = coded.ilog2();
        self.put(size, 0);
        self.put(size + 1, coded);
    }

    /// Ends it, behind this header, and escapes what looks like a start code.
    fn unit(mut self, header: &[u8]) -> Vec<u8> {
        self.0.push(true);
        let mut unit = header.to_vec();
        let mut zeros = 0;
        for byte in self.0.chunks(8) {
            let byte = byte
                .iter()
                .enumerate()
                .fold(0, |byte, (at, &it)| byte | u8::from(it) << (7 - at));
            if zeros >= 2 && byte <= 3 {
                unit.push(3);
                zeros = 0;
            }
            unit.push(byte);
            zeros = if byte == 0 { zeros + 1 } else { 0 };
        }
        unit
    }
}

/// Mostly a usual side in blocks.
fn blocks(random: &mut Pcg64Mcg) -> u32 {
    match random.random_range(0..12) {
        0 => 0,
        1 => random.random_range(0..5000),
        2 => random.random_range(0..200_000),
        _ => random.random_range(1..130),
    }
}

fn crop(random: &mut Pcg64Mcg, bits: &mut Bits) {
    let is_cropped = random.random_bool(0.6);
    bits.put(1, is_cropped.into());
    if is_cropped {
        for _ in 0..4 {
            let most = pick(random, &[1, 2, 5, 9, 40, 100_000]);
            bits.golomb(random.random_range(0..most));
        }
    }
}

/// An SPS of H.264 without a VUI.
fn avc_sps(random: &mut Pcg64Mcg) -> Vec<u8> {
    let mut bits = Bits::default();
    let profile = pick(random, &[66, 77, 100, 110, 122, 244]);
    bits.put(8, profile);
    bits.put(8, pick(random, &[0, 0, 0x10, 0xc0]));
    bits.put(8, pick(random, &[10, 30, 40, 51]));
    bits.golomb(pick(random, &[0, 0, 0, 1, 31, 32]));
    if profile >= 100 {
        let chroma = random.random_range(0..4);
        bits.golomb(chroma);
        if chroma == 3 {
            bits.put(1, random.random_range(0..2));
        }
        bits.golomb(0);
        bits.golomb(0);
        bits.put(2, 0);
    }
    bits.golomb(random.random_range(0..13));
    bits.golomb(2);
    bits.golomb(random.random_range(0..17));
    bits.put(1, 0);
    bits.golomb(blocks(random));
    bits.golomb(blocks(random));
    let has_fields = random.random_bool(0.3);
    bits.put(1, (!has_fields).into());
    if has_fields {
        bits.put(1, random.random_range(0..2));
    }
    bits.put(1, 1);
    crop(random, &mut bits);
    bits.put(1, 0);
    bits.unit(b"\x67")
}

/// An SPS of H.265 without a VUI.
fn hevc_sps(random: &mut Pcg64Mcg) -> Vec<u8> {
    let mut bits = Bits::default();
    let layers = random.random_range(0..3);
    bits.put(4, 0);
    bits.put(3, layers);
    bits.put(1, 1);
    bits.put(8, pick(random, &[1, 2, 0x21, 4]));
    bits.put(32, 0x6000_0000);
    bits.put(48, 0x9000_0000_0000);
    bits.put(8, 93);
    if layers > 0 {
        let has: Vec<(u64, u64)> = (0..layers)
            .map(|_| (random.random_range(0..2), random.random_range(0..2)))
            .collect();
        for &(profile, level) in &has {
            bits.put(1, profile);
            bits.put(1, level);
        }
        bits.put(2 * (8 - layers as u32), 0);
        for (profile, level) in has {
            bits.put(88 * profile as u32, 0);
            bits.put(8 * level as u32, 93);
        }
    }
    bits.golomb(pick(random, &[0, 0, 0, 1, 15]));
    let chroma = random.random_range(0..4);
    bits.golomb(chroma);
    if chroma == 3 {
        bits.put(1, random.random_range(0..2));
    }
    for _ in 0..2 {
        // Mostly whole blocks.
        let side = blocks(random) * 8;
        bits.golomb(side + u32::from(random.random_bool(0.05)));
    }
    crop(random, &mut bits);
    bits.golomb(0);
    bits.golomb(0);
    bits.golomb(4);
    bits.put(1, 1);
    for value in [4, 2, 5, 0, 3, 0, 3, 0, 0] {
        bits.golomb(value);
    }
    bits.put(4, 0b0110);
    bits.golomb(0);
    bits.put(5, 0b0110_0);
    bits.unit(b"\x42\x01")
}

pub fn sps(random: &mut Pcg64Mcg, is_h265: bool) -> Vec<u8> {
    match (random.random_bool(0.6), is_h265) {
        (true, false) => avc_sps(random),
        (true, true) => hevc_sps(random),
        (false, false) => pick(random, &AVC_SETS).to_vec(),
        (false, true) => pick(random, &HEVC_SETS).to_vec(),
    }
}

/// One with its own number or another, and mostly the same bytes.
fn pps(random: &mut Pcg64Mcg, is_h265: bool) -> Vec<u8> {
    let mut unit = if is_h265 {
        pick(random, &HEVC_PPS).to_vec()
    } else {
        AVC_PPS.to_vec()
    };
    if random.random_bool(0.4) {
        let at = if is_h265 { 2 } else { 1 };
        unit[at] = pick(random, &[0x80, 0x40, 0x60, 0x20, 0x01, 0xc0]);
    }
    if random.random_bool(0.2) {
        unit.push(random.random());
    }
    unit
}

fn vps(random: &mut Pcg64Mcg) -> Vec<u8> {
    let mut unit = HEVC_VPS.to_vec();
    if random.random_bool(0.2) {
        unit[2] = random.random();
    }
    unit
}

fn one_unit(random: &mut Pcg64Mcg, is_h265: bool) -> Vec<u8> {
    let mut unit = match random.random_range(0..12) {
        0..3 => sps(random, is_h265),
        3 | 4 => pps(random, is_h265),
        5 if is_h265 => vps(random),
        // A delimiter, SEI and slices, or anything.
        6 => pick(random, &[&b"\x09\xf0"[..], b"\x46\x01\x50"]).to_vec(),
        7 => pick(
            random,
            &[&b"\x06\x05\x01\xaa\x80"[..], b"\x4e\x01\x05\x01\xaa\x80"],
        )
        .to_vec(),
        8 => {
            let count = random.random_range(0..6);
            bytes(random, count)
        }
        _ if is_h265 => pick(
            random,
            &[&b"\x26\x01\xaf"[..], b"\x02\x01\xd0", b"\x28\x01"],
        )
        .to_vec(),
        _ => pick(random, &[&b"\x65\x88\x80"[..], b"\x41\x9a", b"\x61"]).to_vec(),
    };
    if is_h265 && unit.len() > 1 && random.random_bool(0.1) {
        // Another layer.
        unit[1] = pick(random, &[0x08, 0x09, 0x11, 0xf9]);
        unit[0] |= u8::from(random.random_bool(0.3));
    }
    if random.random_bool(0.03) {
        damage(random, &mut unit);
    }
    unit
}

/// The units of an access unit, mostly a delimiter, parameter sets and slices.
fn units(random: &mut Pcg64Mcg, is_h265: bool) -> Vec<Vec<u8>> {
    let mut all = Vec::new();
    if random.random_bool(0.3) {
        let count = random.random_range(0..7);
        return (0..count).map(|_| one_unit(random, is_h265)).collect();
    }
    if random.random_bool(0.4) {
        all.push(if is_h265 {
            b"\x46\x01\x50".to_vec()
        } else {
            b"\x09\xf0".to_vec()
        });
    }
    if random.random_bool(0.6) {
        if is_h265 {
            all.push(vps(random));
        }
        for _ in 0..pick(random, &[1, 1, 1, 2]) {
            all.push(sps(random, is_h265));
        }
        all.push(pps(random, is_h265));
    }
    all.push(if is_h265 {
        b"\x26\x01\xaf\x10".to_vec()
    } else {
        b"\x65\x88\x80\x10".to_vec()
    });
    all
}

/// Behind start codes, or lengths of so many bytes.
fn frame(random: &mut Pcg64Mcg, units: &[Vec<u8>], prefix: Option<usize>) -> Vec<u8> {
    let mut data = Vec::new();
    for unit in units {
        match prefix {
            Some(size) => data.extend(&(unit.len() as u32).to_be_bytes()[4 - size..]),
            None => data.extend(pick(random, &[&b"\0\0\x01"[..], b"\0\0\0\x01"])),
        }
        data.extend(unit);
    }
    if random.random_bool(0.04) {
        damage(random, &mut data);
    }
    data
}

/// An `avcC` or `hvcC` whose lengths have this many bytes.
fn record(random: &mut Pcg64Mcg, is_h265: bool, size: usize) -> Vec<u8> {
    let counted = |out: &mut Vec<u8>, unit: Vec<u8>| {
        out.extend((unit.len() as u16).to_be_bytes());
        out.extend(unit);
    };
    let last = size as u8 - 1;
    let few = |random: &mut Pcg64Mcg| pick(random, &[0, 1, 1, 1, 1, 2]);
    let mut out;
    if is_h265 {
        out = b"\x01\x01\x60\0\0\0\x90\0\0\0\0\0\x5d\xf0\0\xfc\xfd\xf8\xf8\0\0".to_vec();
        out.extend([0x0c | last, 3]);
        for kind in [32, 33, 34] {
            let count = few(random);
            out.extend([0x80 | kind, 0, count]);
            for _ in 0..count {
                let unit = match kind {
                    32 => vps(random),
                    33 => sps(random, true),
                    _ => pps(random, true),
                };
                counted(&mut out, unit);
            }
        }
    } else {
        out = vec![1, 100, 0, 40, 0xfc | last];
        let count = few(random);
        out.push(0xe0 | count);
        for _ in 0..count {
            counted(&mut out, sps(random, false));
        }
        out.push(1);
        counted(&mut out, pps(random, false));
        if random.random_bool(0.5) {
            out.extend([0xfd, 0xf8, 0xf8, 0]);
        }
    }
    if random.random_bool(0.08) {
        damage(random, &mut out);
    }
    out
}

/// A temporal unit of AV1, maybe without its sequence header, or an `av1C`.
fn av1(random: &mut Pcg64Mcg, is_record: bool) -> Vec<u8> {
    let whole = pick(random, &[AV1_RESIZED, AV1_MODELLED]);
    let split = 4 + usize::from(whole[3]);
    let mut data = match (is_record, random.random_range(0..6)) {
        (true, 0) => b"\x81\0\0\0".to_vec(),
        (true, _) => [&b"\x81\x04\x0c\0"[..], &whole[2..split]].concat(),
        (false, 0 | 1) => [&whole[..2], &whole[split..]].concat(),
        (false, 2) => whole[split..].to_vec(),
        _ => whole.to_vec(),
    };
    if random.random_bool(0.5) && !data.is_empty() {
        // Flags of the headers.
        let first = if is_record { 4 } else { 2 };
        let at = random.random_range(first.min(data.len() - 1)..data.len());
        data[at] ^= 1 << random.random_range(0..8);
    }
    if random.random_bool(0.1) {
        damage(random, &mut data);
    }
    data
}

fn vp8(random: &mut Pcg64Mcg) -> Vec<u8> {
    let mut data = vec![random.random::<u8>() & 0xfe, 0, 0, 0x9d, 0x01, 0x2a];
    if random.random_bool(0.2) {
        data[0] |= 1;
    }
    let count = random.random_range(3..7);
    data.extend(bytes(random, count));
    if random.random_bool(0.2) {
        damage(random, &mut data);
    }
    data
}

fn vp9(random: &mut Pcg64Mcg) -> Vec<u8> {
    let mut bits = Bits::default();
    bits.put(2, 2);
    let profile = random.random_range(0..4);
    bits.put(1, profile & 1);
    bits.put(1, profile >> 1);
    if profile == 3 {
        bits.put(1, random.random_bool(0.1).into());
    }
    // Shows a frame that exists, isn't a keyframe, is shown, and resists errors.
    bits.put(1, random.random_bool(0.05).into());
    bits.put(1, random.random_bool(0.1).into());
    bits.put(2, random.random_range(0..4));
    bits.put(24, 0x49_8342);
    if profile >= 2 {
        bits.put(1, random.random_range(0..2));
    }
    let space = random.random_range(0..8);
    bits.put(3, space);
    if space != 7 {
        bits.put(1, 0);
        if profile & 1 == 1 {
            bits.put(3, random.random_range(0..8));
        }
    } else if profile & 1 == 1 {
        bits.put(1, random.random_bool(0.1).into());
    }
    bits.put(32, random.random());
    let mut data = bits.unit(&[]);
    if random.random_bool(0.1) {
        damage(random, &mut data);
    }
    data
}

/// A frame of a codec by its number.
fn any_frame(random: &mut Pcg64Mcg, codec: u8, prefix: Option<usize>) -> Vec<u8> {
    if random.random_bool(0.02) {
        let count = random.random_range(0..30);
        return bytes(random, count);
    }
    match codec {
        0 | 1 => {
            let units = units(random, codec == 1);
            frame(random, &units, prefix)
        }
        2 => av1(random, false),
        3 => vp8(random),
        _ => vp9(random),
    }
}

fn any_record(random: &mut Pcg64Mcg, codec: u8, size: usize) -> Vec<u8> {
    match codec {
        0 | 1 => record(random, codec == 1, size),
        2 => av1(random, true),
        _ => {
            let count = random.random_range(0..5);
            bytes(random, count)
        }
    }
}

pub fn put(script: &mut Vec<u8>, bytes: &[u8]) {
    script.extend((bytes.len() as u16).to_be_bytes());
    script.extend(bytes);
}

/// Frames whose parameter sets go to a record or stay.
pub fn sets(random: &mut Pcg64Mcg) -> Vec<u8> {
    let options = random.random();
    let mut script = vec![options];
    for _ in 0..random.random_range(1..7) {
        script.push(random.random());
        let frame = any_frame(random, options % 2, None);
        put(&mut script, &frame);
    }
    script
}

/// More sets than an `avcC` can have, and than any stream has: each number of an SPS, and then of a PPS.
pub fn crowds() -> Vec<Vec<u8>> {
    let frame = |header: &[u8], count: u32, rest: &[u8]| {
        let mut frame = Vec::new();
        for number in 0..count {
            let mut bits = Bits::default();
            bits.golomb(number);
            let mut unit = bits.unit(header);
            unit.extend(rest);
            frame.extend([0, 0, 1]);
            frame.extend(unit);
        }
        frame
    };
    let mut all = Vec::new();
    for options in 0..4 {
        for (sequences, pictures) in [(31, 1), (32, 1), (1, 255), (1, 256), (32, 256)] {
            let mut script = vec![options];
            let (sps, pps): (&[u8], &[u8]) = if options % 2 == 1 {
                (HEVC_SETS[0], b"\x44\x01")
            } else {
                (b"\x67\x64\x00\x28", b"\x68")
            };
            for units in [
                frame(sps, sequences, b"\x80"),
                frame(pps, pictures, b"\x80"),
            ] {
                script.push(1);
                put(&mut script, &units);
            }
            all.push(script);
        }
    }
    all
}

/// A codec, what its catalog says, a record, and how long the prefixes in its frames are if it has one.
fn video(random: &mut Pcg64Mcg) -> (u8, Vec<u8>, Option<usize>) {
    let codec = pick(random, &[0, 0, 1, 1, 2, 3, 4, 5]);
    let options: u8 = random.random();
    let size = pick(random, &[4, 4, 4, 2, 1, 3]);
    let mut script = vec![codec, options];
    let mut record = any_record(random, codec, size);
    if options / 2 % 2 == 0 && random.random_bool(0.5) {
        record.clear();
    }
    put(&mut script, &record);
    let is_prefixed = options / 2 % 2 == 1 && !record.is_empty();
    (codec, script, is_prefixed.then_some(size))
}

pub fn sizes(random: &mut Pcg64Mcg) -> Vec<u8> {
    let (codec, mut script, prefix) = video(random);
    script.extend(any_frame(random, codec, prefix));
    script
}

pub fn muxer(random: &mut Pcg64Mcg) -> Vec<u8> {
    let (codec, mut script, prefix) = video(random);
    for _ in 0..random.random_range(1..5) {
        script.push(random.random());
        let frame = any_frame(random, codec, prefix);
        put(&mut script, &frame);
    }
    script
}

/// One answer of `put_answer` or `put_bytes`: how long its bytes are, that there are none, or an error.
fn answer(rest: &mut &[u8]) -> Result<Option<usize>, u8> {
    let (first, after) = rest.split_first().expect("an answer");
    *rest = after;
    match first {
        0 => Ok(None),
        1 => {
            let (size, after) = rest.split_at(8);
            let size = u64::from_le_bytes(size.try_into().expect("8 bytes")) as usize;
            *rest = &after[size..];
            Ok(Some(size))
        }
        _ => {
            let error = rest[0];
            *rest = &rest[1..];
            Err(error)
        }
    }
}

/// What came of a script: the last error of one, and else what it got.
pub fn outcome(name: &str, whole: &[u8]) -> String {
    match name {
        "sizes" => match whole {
            [2, error, ..] | [.., 2 | 3, error] => format!("error {error}"),
            [0, 0] => "no size".into(),
            [1, ..] => "a declared size".into(),
            _ => "a frame's size".into(),
        },
        "sets" => {
            let (mut rest, mut has_record, mut has_sample, mut error) = (whole, false, false, None);
            while !rest.is_empty() {
                match answer(&mut rest) {
                    Ok(it) => has_sample |= it.is_some(),
                    Err(it) => error = Some(it),
                }
                has_record |= answer(&mut rest) != Ok(None);
            }
            match error {
                Some(error) => format!("error {error}"),
                None => format!("sample {has_sample}, record {has_record}"),
            }
        }
        _ => match whole {
            [0] => "waits".into(),
            [error] => format!("error {error}"),
            _ if whole.windows(4).any(|it| it == b"moov") => "an init segment".into(),
            [.., 2, error @ 1..=255] => format!("no init segment, error {error}"),
            _ => "waits".into(),
        },
    }
}
