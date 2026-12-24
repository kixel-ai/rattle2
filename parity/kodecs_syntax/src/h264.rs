//! `generated/kodecs_h264/tests/said/mod.rs` again, over the real `kodecs-h264`.

use std::fmt::Write;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

use kodecs::{Nalu, NaluHeader, NaluType, Parser, PicOrderCnt, Pps, Sps, SpsMetadata, Unit};
use rand::RngExt;
use rand::rngs::StdRng;

use crate::Target;

#[path = "../../../generated/kodecs_h264/tests/said/mod.rs"]
mod said;

use said::{MAX_BYTES, hash};

const ROOT: &str = ".tmp/kodecs-syntax";

pub const TARGETS: &[Target] = &[
    Target {
        name: "mutated",
        real: |bytes| Some(stream(bytes).into_bytes()),
        ours: |bytes| Some(said::stream(bytes).into_bytes()),
        input: mutated,
        label,
        recorded: 0,
    },
    Target {
        name: "stream",
        real: |bytes| Some(stream(bytes).into_bytes()),
        ours: |bytes| Some(said::stream(bytes).into_bytes()),
        input: generated,
        label,
        recorded: 1,
    },
];

// ---- What kodecs says

fn stream(bytes: &[u8]) -> String {
    let mut out = String::new();
    let mut parser = Parser::new(MAX_BYTES);
    let mut stream = bytes;
    loop {
        let mut rest = stream;
        if let Ok(Some(nal)) = Nalu::next(&mut rest, MAX_BYTES) {
            self::nal(&nal, rest.len(), &mut out);
        }
        let unit = parser.next(&mut stream);
        match &unit {
            // The caller asks our parser for the sets.
            Ok(Some(Unit::Slice {
                nal,
                header,
                sps,
                pps,
            })) => {
                assert_eq!(parser.sps(pps.sps_id), Some(sps));
                assert_eq!(parser.pps(header.pps_id), Some(pps));
                write!(
                    out,
                    "Ok(Some(Slice {{ nal: {nal:?}, header: {header:?} }}))"
                )
            }
            unit => write!(out, "{unit:?}"),
        }
        .expect("room");
        writeln!(out, " {} {}", stream.len(), parser.max_nal_bytes()).expect("room");
        if let Ok(None) = unit {
            return said::sorted(&out);
        }
        for sps in (0..=255).filter_map(|id| parser.sps(id)) {
            write!(out, "{} {:?} ", sps.id, sps.check_decoder_scope()).expect("room");
        }
        for pps in (0..=255).filter_map(|id| parser.pps(id)) {
            write!(out, "{} {:?} ", pps.id, pps.scaling).expect("room");
        }
    }
}

fn nal(nal: &Nalu, left: usize, out: &mut String) {
    let Nalu { header, payload } = nal;
    write!(
        out,
        "{header:?} {} {} {left} ",
        header.type_.value(),
        hash(payload)
    )
    .expect("room");
    let (rbsp, whole) = kodecs::unescape_prefix(payload);
    let whole = whole.is_ok();
    let mut escaped = Vec::new();
    kodecs::escape(&rbsp, &mut escaped);
    let all = kodecs::unescape(payload, 1000).map(|it| it.len());
    write!(out, "{} {whole} {} {all:?} ", hash(&rbsp), hash(&escaped)).expect("room");
    if header.type_ == NaluType::Sps {
        let unit = [&[0x67], *payload].concat();
        let (sps, metadata) = (
            Sps::parse(&unit, MAX_BYTES),
            SpsMetadata::parse(&unit, MAX_BYTES),
        );
        write!(out, "{sps:?} {metadata:?} ").expect("room");
    }
}

/// The type of the last unit and what the parser says of it, and which parts a slice or an SPS has.
fn label(said: &[u8]) -> String {
    let said = str::from_utf8(said).expect("text");
    let Some(line) = said.lines().rev().nth(1) else {
        return "nothing".into();
    };
    let type_ = line.split("type_: ").nth(1).map_or("", |it| {
        it.split([' ', '}', '(', ',']).next().expect("a first part")
    });
    let mut label = format!("{type_}:");
    if let Some(slice) = line.split("Ok(Some(Slice {").nth(1) {
        let kind = slice.split("slice_type: ").nth(1).expect("a type");
        label += kind.split(',').next().expect("a first part");
        for part in [
            "weights: Some",
            "marking: Some(Adaptive",
            "modification_l1: Some",
            "field_pic: true",
        ] {
            if slice.contains(part) {
                label += &format!(" {}", part.split(':').next().expect("a name"));
            }
        }
    } else {
        for part in [
            "Err(Eof)",
            "Err(NoStopBit)",
            "Err(Golomb)",
            "Err(Range)",
            "Err(Budget)",
            "Err(Level)",
            "Err(Unsupported)",
            "Err(Missing)",
            "Cycle",
            "scaling: Some",
            "nal_hrd: Some",
            "restriction: Some",
        ] {
            if line.contains(part) {
                label += &format!(" {part}");
            }
        }
    }
    label
}

// ---- Streams

fn read_all(folder: &str) -> Vec<Vec<u8>> {
    let mut paths: Vec<_> = std::fs::read_dir(Path::new(ROOT).join(folder))
        .expect("`fetch.sh` downloads them")
        .map(|it| it.expect("an entry").path())
        .collect();
    paths.sort();
    paths
        .iter()
        .map(|it| std::fs::read(it).expect("a stream"))
        .collect()
}

/// The streams of kodecs' tests, which x264 and others encoded.
fn fixtures() -> Vec<Vec<u8>> {
    let folder = "kodecs-h264/tests/data";
    let all: Vec<_> = read_all(folder)
        .into_iter()
        .filter(|it| it.starts_with(&[0, 0]))
        .collect();
    assert_eq!(all.len(), 16);
    all
}

/// Each fixture, cut after some units, and what kodecs' fuzzer found before.
pub fn captures() -> Vec<(&'static str, Vec<u8>)> {
    let found =
        ["split", "stream"].map(|it| read_all(&format!("kodecs-h264/fuzz/regressions/{it}")));
    let streams = fixtures().into_iter().map(|mut it| {
        it.truncate(6000);
        it
    });
    streams
        .chain(found.into_iter().flatten())
        .map(|it| ("stream", it))
        .collect()
}

/// The conformance streams of ITU-T H.264.1, which `fetch.sh conformance` downloads.
pub fn streams() {
    let all = read_all("target/streams");
    let bytes: usize = all.iter().map(Vec::len).sum();
    let [next, slices, refused] = [const { AtomicUsize::new(0) }; 3];
    std::thread::scope(|scope| {
        for _ in 0..8 {
            scope.spawn(|| {
                while let Some(it) = all.get(next.fetch_add(1, Relaxed)) {
                    crate::run::compare(&TARGETS[0], it);
                    let said = stream(it);
                    slices.fetch_add(said.matches("Ok(Some(Slice {").count(), Relaxed);
                    refused.fetch_add(said.matches("Err(").count(), Relaxed);
                }
            });
        }
    });
    let [slices, refused] = [slices, refused].map(AtomicUsize::into_inner);
    println!(
        "{} streams of {bytes} bytes agree, with {slices} slices and {refused} errors",
        all.len()
    );
}

fn mutated(rng: &mut StdRng) -> Vec<u8> {
    thread_local! {
        static FIXTURES: Vec<Vec<u8>> = fixtures();
    }
    let mut bytes = FIXTURES.with(|all| {
        let it = &all[rng.random_range(0..all.len())];
        it[..rng.random_range(0..it.len().min(8000))].to_vec()
    });
    let starts: Vec<_> = (0..bytes.len().saturating_sub(3))
        .filter(|at| bytes[*at..].starts_with(&[0, 0, 1]))
        .collect();
    if starts.is_empty() {
        return bytes;
    }
    for _ in 0..rng.random_range(0..4) {
        // What we read is at the start of a unit.
        let start = starts[rng.random_range(0..starts.len())] + 3;
        let at = (start + rng.random_range(0..40)).min(bytes.len() - 1);
        match rng.random_range(0..4) {
            0 => bytes[at] = rng.random(),
            1 => bytes[at] ^= 1 << rng.random_range(0..8),
            2 => bytes.insert(at, rng.random()),
            _ => {
                bytes.remove(at);
            }
        }
    }
    bytes
}

/// Writes syntax whose values are mostly, but not always, in their ranges.
struct Writer<'a> {
    rng: &'a mut StdRng,
    bytes: Vec<u8>,
    count: usize,
    /// How likely a value is wrong.
    wrong: f64,
}

impl Writer<'_> {
    fn bits(&mut self, count: u32, value: u32) {
        for i in (0..count).rev() {
            if self.count.is_multiple_of(8) {
                self.bytes.push(0);
            }
            *self.bytes.last_mut().expect("a byte") |=
                ((value >> i & 1) as u8) << (7 - self.count % 8);
            self.count += 1;
        }
    }

    fn random(&mut self, count: u32) {
        let value = self.rng.random();
        self.bits(count, value);
    }

    fn flag(&mut self, likely: f64) -> bool {
        let it = self.rng.random_bool(likely);
        self.bits(1, it.into());
        it
    }

    fn code(&mut self, value: u32) {
        let length = (value + 1).ilog2();
        self.bits(length, 0);
        self.bits(length + 1, value + 1);
    }

    /// Up to `max`, and most often small.
    fn upto(&mut self, max: u32) -> u32 {
        let value = if self.rng.random_bool(self.wrong) {
            [
                max.saturating_add(1).min(u32::MAX - 1),
                self.rng.random_range(0..u32::MAX),
            ][self.rng.random_range(0..2)]
        } else if self.rng.random_bool(0.6) {
            self.rng.random_range(0..=max.min(2))
        } else if self.rng.random_bool(0.1) {
            max
        } else {
            self.rng.random_range(0..=max)
        };
        self.code(value);
        value
    }

    fn signed(&mut self, min: i32, max: i32) {
        let value = if self.rng.random_bool(self.wrong) {
            [min - 1, max + 1][self.rng.random_range(0..2)]
        } else if self.rng.random_bool(0.5) {
            self.rng.random_range(min.max(-2)..=max.min(2))
        } else {
            self.rng.random_range(min..=max)
        };
        self.code(if value > 0 {
            2 * value as u32 - 1
        } else {
            2 * value.unsigned_abs()
        });
    }

    /// As a unit with a start code.
    fn unit(mut self, header: u8) -> Vec<u8> {
        if !self.rng.random_bool(self.wrong) {
            self.bits(1, 1);
        }
        let mut out = [vec![0; self.rng.random_range(2..4)], vec![1, header]].concat();
        kodecs::escape(&self.bytes, &mut out);
        out
    }
}

fn lists(w: &mut Writer, count: usize) {
    for i in 0..count {
        if !w.flag(0.4) {
            continue;
        }
        let (mut last, mut j) = (8, 0);
        while j < if i < 6 { 16 } else { 64 } {
            let next: i32 = if w.rng.random_bool(0.05) {
                0
            } else {
                w.rng.random_range(1..256)
            };
            let delta = (next - last + 128).rem_euclid(256) - 128;
            w.code(if delta > 0 {
                2 * delta as u32 - 1
            } else {
                2 * delta.unsigned_abs()
            });
            if next == 0 {
                break;
            }
            (last, j) = (next, j + 1);
        }
    }
}

fn hrd(w: &mut Writer, lengths: u32) {
    let count = w.upto(31);
    w.random(8);
    for _ in 0..=count.min(40) {
        w.upto(100_000);
        w.upto(100_000);
        w.flag(0.5);
    }
    w.bits(20, lengths);
}

fn vui(w: &mut Writer, refs: u32) {
    if w.flag(0.4) {
        let idc = [1, 2, 16, 255][w.rng.random_range(0..4)];
        w.bits(8, idc);
        if idc == 255 {
            w.random(32);
        }
    }
    if w.flag(0.3) {
        w.flag(0.5);
    }
    if w.flag(0.4) {
        w.random(4);
        if w.flag(0.5) {
            w.random(24);
        }
    }
    if w.flag(0.3) {
        w.upto(5);
        w.upto(5);
    }
    if w.flag(0.4) {
        for _ in 0..2 {
            let zero = w.rng.random_bool(w.wrong);
            w.bits(32, if zero { 0 } else { 1001 });
        }
        w.flag(0.5);
    }
    let lengths = w.rng.random_range(0..1 << 20);
    let nal = w.flag(0.3);
    let other = u32::from(w.rng.random_bool(w.wrong));
    if nal {
        hrd(w, lengths);
    }
    let vcl = w.flag(0.3);
    if vcl {
        hrd(w, lengths ^ other);
    }
    if nal || vcl {
        w.flag(0.1);
    }
    w.flag(0.5);
    if w.flag(0.5) {
        w.flag(0.5);
        for _ in 0..4 {
            w.upto(16);
        }
        let most = w.rng.random_range(refs.min(16)..=16);
        w.upto(most);
        w.code(most);
    }
}

fn sps(w: &mut Writer) {
    let profiles = [
        66, 77, 88, 100, 100, 110, 122, 244, 44, 83, 86, 118, 128, 134, 135, 138, 139, 1,
    ];
    let profile = profiles[w.rng.random_range(0..profiles.len())];
    w.bits(8, profile);
    w.random(8);
    let levels = [
        9, 10, 11, 11, 12, 13, 20, 21, 22, 30, 31, 32, 40, 41, 42, 50, 51, 52, 60, 61, 62, 7,
    ];
    let level = levels[w.rng.random_range(0..levels.len())];
    w.bits(8, level);
    let id = if w.rng.random_bool(0.9) { 0 } else { 2 };
    w.upto(id);
    if ![66, 77, 88, 1].contains(&profile) {
        let chroma = w.upto(3);
        if chroma == 3 {
            w.flag(0.3);
        }
        w.upto(6);
        w.upto(6);
        w.flag(0.1);
        if w.flag(0.2) {
            lists(w, if chroma == 3 { 12 } else { 8 });
        }
    }
    w.upto(12);
    match w.upto(2) {
        0 => drop(w.upto(12)),
        1 => {
            w.flag(0.3);
            w.signed(-1000, 1000);
            w.signed(-1000, 1000);
            for _ in 0..w.upto(255).min(300) {
                w.signed(-1000, 1000);
            }
        }
        _ => {}
    }
    let refs = w.upto(16);
    w.flag(0.5);
    // Few levels have more than 100 by 100.
    for _ in 0..2 {
        let most = [11, 11, 40, 100, 1054][w.rng.random_range(0..5)];
        w.upto(most);
    }
    if !w.flag(0.6) {
        w.flag(0.5);
    }
    w.flag(0.5);
    if w.flag(0.3) {
        for _ in 0..4 {
            w.upto(6);
        }
    }
    if w.flag(0.4) {
        vui(w, refs);
    }
}

fn pps(w: &mut Writer, parser: &Parser) {
    let id = if w.rng.random_bool(0.9) { 1 } else { 255 };
    w.upto(id);
    let most = if w.rng.random_bool(0.9) { 0 } else { 2 };
    let sps = w.upto(most);
    let sps = parser.sps(sps.min(255) as u8);
    let depth = sps.map_or(0, |it| 6 * (i32::from(it.bit_depth_luma) - 8));
    w.flag(0.5);
    w.flag(0.5);
    w.code(0);
    w.upto(31);
    w.upto(31);
    w.flag(0.5);
    let bipred = w.rng.random_range(0..3);
    w.bits(2, bipred);
    w.signed(-26 - depth, 25);
    w.signed(-26, 25);
    w.signed(-12, 12);
    w.flag(0.5);
    w.flag(0.5);
    w.flag(0.2);
    if w.rng.random_bool(0.5) {
        let large = w.flag(0.5);
        if w.flag(0.5) {
            let chroma_444 = sps.is_some_and(|it| it.chroma_format_idc == 3);
            lists(
                w,
                if !large {
                    6
                } else if chroma_444 {
                    12
                } else {
                    8
                },
            );
        }
        w.signed(-12, 12);
    }
}

/// `pred_weight_table()`'s weights of one list.
fn weights(w: &mut Writer, count: u32, chroma: bool) {
    for _ in 0..count {
        if w.flag(0.4) {
            w.signed(-128, 127);
            w.signed(-128, 127);
        }
        if chroma && w.flag(0.4) {
            for _ in 0..4 {
                w.signed(-128, 127);
            }
        }
    }
}

fn slice(w: &mut Writer, nal: NaluHeader, sps: &Sps, pps: &Pps) {
    let idr = nal.type_ == NaluType::SliceIdr;
    let first = if w.rng.random_bool(0.5) {
        0
    } else {
        sps.width_mbs * sps.height_mbs - 1
    };
    w.upto(first);
    let kind = if idr {
        [2, 4, 7, 9][w.rng.random_range(0..4)]
    } else {
        w.rng.random_range(0..10)
    };
    w.code(kind);
    let (p, b, switching) = (
        kind % 5 == 0 || kind % 5 == 3,
        kind % 5 == 1,
        matches!(kind % 5, 3 | 4),
    );
    w.code(pps.id.into());
    if sps.separate_colour_plane {
        let plane = w.rng.random_range(0..3);
        w.bits(2, plane);
    }
    let number = if idr { 0 } else { w.rng.random() };
    w.bits(sps.log2_max_frame_num.into(), number);
    let field = !sps.frame_mbs_only && w.flag(0.5);
    if field {
        w.flag(0.5);
    }
    if idr {
        w.upto(65535);
    }
    let bottom = pps.bottom_field_pic_order_in_frame_present && !field;
    match &sps.pic_order_cnt {
        PicOrderCnt::Lsb { log2_max_lsb } => {
            w.random((*log2_max_lsb).into());
            if bottom {
                w.signed(-100, 100);
            }
        }
        PicOrderCnt::Cycle {
            delta_always_zero: false,
            ..
        } => {
            w.signed(-100, 100);
            if bottom {
                w.signed(-100, 100);
            }
        }
        _ => {}
    }
    if pps.redundant_pic_cnt_present {
        w.upto(127);
    }
    if b {
        w.flag(0.5);
    }
    let mut active = [
        u32::from(pps.num_ref_idx_l0_default_active),
        u32::from(pps.num_ref_idx_l1_default_active),
    ];
    if p || b {
        if w.flag(0.6) {
            for it in &mut active[..if b { 2 } else { 1 }] {
                *it = w.upto(if field { 31 } else { 15 }).min(40) + 1;
            }
        }
        for it in &active[..if b { 2 } else { 1 }] {
            if w.flag(0.4) {
                for _ in 0..w.rng.random_range(0..=*it) {
                    let op = w.rng.random_range(0..3);
                    w.code(op);
                    w.upto(15);
                }
                w.code(3);
            }
        }
    }
    if (p && pps.weighted_pred) || (b && pps.weighted_bipred_idc == 1) {
        let chroma = sps.chroma_array_type() != 0;
        w.upto(7);
        if chroma {
            w.upto(7);
        }
        weights(w, active[0], chroma);
        weights(w, if b { active[1] } else { 0 }, chroma);
    }
    if nal.ref_idc != 0 {
        marking(w, idr, sps.max_num_ref_frames.into());
    }
    if pps.entropy_coding_mode && (p || b) {
        w.upto(2);
    }
    let depth = 6 * (i32::from(sps.bit_depth_luma) - 8);
    w.signed(-depth - pps.pic_init_qp, 51 - pps.pic_init_qp);
    if switching {
        if p {
            w.flag(0.5);
        }
        w.signed(-pps.pic_init_qs, 51 - pps.pic_init_qs);
    }
    if pps.deblocking_filter_control_present && w.upto(2) != 1 {
        w.signed(-6, 6);
        w.signed(-6, 6);
    }
    if !w.rng.random_bool(w.wrong) {
        let data = w.rng.random_range(1..40);
        w.random(data.min(32));
    }
}

fn marking(w: &mut Writer, idr: bool, refs: u32) {
    if idr {
        w.random(2);
        return;
    }
    if !w.flag(0.6) {
        return;
    }
    let most = [2, 2, 2 * refs + 4, 4 * refs + 4][w.rng.random_range(0..4)];
    for _ in 0..w.rng.random_range(0..=most) {
        let op = if w.rng.random_bool(0.8) {
            w.rng.random_range(1..4)
        } else {
            w.rng.random_range(4..7)
        };
        w.code(op);
        match op {
            3 => {
                w.upto(15);
                w.upto(refs.saturating_sub(1));
            }
            1 | 2 => drop(w.upto(15)),
            4 => drop(w.upto(refs)),
            6 => drop(w.upto(refs.saturating_sub(1))),
            _ => {}
        }
    }
    w.code(0);
}

/// A few units, each written for the sets that the real parser has by then.
fn generated(rng: &mut StdRng) -> Vec<u8> {
    let wrong = [0.0, 0.0, 0.002, 0.02][rng.random_range(0..4)];
    let mut parser = Parser::new(MAX_BYTES);
    let mut stream = Vec::new();
    let count = rng.random_range(1..6);
    let mut done = 0;
    // One more try for each unit that the parser refuses, but only now and then.
    while done < count {
        let ref_idc = rng.random_range(0..4);
        let mut w = Writer {
            rng,
            bytes: Vec::new(),
            count: 0,
            wrong,
        };
        let mut id = (0..=255).filter(|id| parser.pps(*id).is_some());
        let sets = id
            .next_back()
            .and_then(|id| parser.pps(id))
            .and_then(|it| Some((parser.sps(it.sps_id)?, it)));
        let header = match (sets, w.rng.random_range(0..20)) {
            (_, 0) => {
                let bits = w.rng.random_range(0..32);
                w.random(bits);
                w.rng.random()
            }
            (Some((sps, pps)), 4..) => {
                let kind = [1, 1, 1, 2, 5][w.rng.random_range(0..5)];
                slice(
                    &mut w,
                    NaluHeader {
                        ref_idc,
                        type_: NaluType::new(kind),
                    },
                    sps,
                    pps,
                );
                ref_idc << 5 | kind
            }
            (_, 1..10) if parser.sps(0).is_some() => {
                pps(&mut w, &parser);
                0x68
            }
            _ => {
                sps(&mut w);
                0x67
            }
        };
        let unit = w.unit(header);
        let taken = parser.next(&mut &unit[..]).is_ok();
        if taken || rng.random_bool(0.1) {
            done += 1;
            stream.extend(unit);
        }
    }
    stream
}
