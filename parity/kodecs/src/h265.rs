//! `generated/kodecs_h265/tests/said/mod.rs` again, over the real `kodecs-h265`.

use std::cell::RefCell;
use std::fmt::Write;
use std::io::Cursor;
use std::path::Path;

use kodecs::{Error, Nalu, NaluType, Parser, Pps, SliceHeader, Sps, Vps};
use kodecs_h265::ParseError;
use rand::RngExt;
use rand::rngs::StdRng;

use crate::Target;

#[path = "../../../generated/kodecs_h265/tests/said/mod.rs"]
mod said;

use said::MAX_BYTES;
use said::long::{self, PREFIX};

pub const TARGETS: &[Target] = &[
    Target {
        name: "mutated",
        real: |bytes| Some(stream(bytes).into_bytes()),
        ours: |bytes| Some(said::stream(bytes).into_bytes()),
        input: mutated,
        label: |_| LAST.take(),
        recorded: 0,
    },
    Target {
        name: "cut",
        real: |bytes| Some(cut_real(bytes).into_bytes()),
        ours: |bytes| Some(cut_ours(bytes).into_bytes()),
        input: cut,
        label: |_| LAST.take(),
        recorded: 0,
    },
    Target {
        name: "stream",
        real: |bytes| Some(stream(bytes).into_bytes()),
        ours: |bytes| Some(said::stream(bytes).into_bytes()),
        input: generated,
        label: |_| LAST.take(),
        recorded: 1,
    },
];

thread_local! {
    /// What the last unit was, for `label`.
    static LAST: RefCell<String> = const { RefCell::new(String::new()) };
}

fn fixtures(root: &Path) -> Vec<Vec<u8>> {
    let folder = root.join("kodecs-h265/tests/data");
    let mut paths: Vec<_> = std::fs::read_dir(folder)
        .expect("`snek` gets them")
        .map(|it| it.expect("an entry").path())
        .collect();
    paths.sort();
    assert_eq!(paths.len(), 7);
    paths
        .iter()
        .map(|it| std::fs::read(it).expect("a stream"))
        .collect()
}

/// The streams of kodecs' tests, which x265 and others encoded.
pub fn captures(root: &Path) -> Vec<(&'static str, Vec<u8>)> {
    let all = fixtures(root).into_iter().chain(edges());
    all.map(|it| ("stream", it)).collect()
}

// ---- What kodecs says

/// As ours, which has the same names.
fn error(error: Error) -> ParseError {
    match error {
        Error::Eof => ParseError::Eof,
        Error::Golomb => ParseError::Golomb,
        Error::Range { value, min, max } => ParseError::Range(value, min, max),
        Error::Fit(value) => ParseError::Fit(value),
        Error::Invalid(name) => ParseError::Invalid(name),
        Error::Unsupported(name) => ParseError::Unsupported(name),
        Error::NalType(kind) => ParseError::NalType(kind.value()),
        Error::MissingSps(id) => ParseError::MissingSps(id),
        Error::MissingPps(id) => ParseError::MissingPps(id),
        Error::Budget => ParseError::Budget,
        Error::Level => ParseError::Level,
        error => panic!("{error:?} isn't known"),
    }
}

/// Its text without its SPS, which a caller of ours asks the parser for.
fn said_pps(pps: &Pps) -> String {
    let bare = Pps {
        sps: Default::default(),
        ..pps.clone()
    };
    let text = format!("{bare:?}");
    let field = format!(", sps: {:?}", Sps::default());
    assert_eq!(text.matches(&field).count(), 1);
    text.replace(&field, "")
}

/// Notes what the last unit was.
fn note<T>(unit: &str, result: &Result<T, Error>) {
    let name = match result {
        Ok(_) => "fine".into(),
        Err(Error::Range { .. }) => "outside its range".into(),
        Err(Error::Fit(_)) => "too large for its field".into(),
        Err(error) => error.to_string(),
    };
    LAST.set(format!("{unit}: {name}"));
}

fn stream(bytes: &[u8]) -> String {
    let mut out = String::new();
    let mut parser = Parser::new(MAX_BYTES);
    let mut cursor = Cursor::new(bytes);
    let mut independent = None;
    LAST.set("no unit".into());
    loop {
        let nalu = match Nalu::next(&mut cursor, MAX_BYTES) {
            Ok(it) => it,
            Err(Error::NoStartCode) => break,
            Err(it) => {
                write!(out, "{:?}", error(it)).expect("room");
                break;
            }
        };
        unit(nalu, &mut parser, &mut independent, &mut out);
        let vps: Vec<_> = (0..=16)
            .filter(|id| parser.get_vps(*id).is_some())
            .collect();
        let sps: Vec<_> = (0..=16)
            .filter(|id| parser.get_sps(*id).is_some())
            .collect();
        let pps: Vec<_> = (0..=64)
            .filter(|id| parser.get_pps(*id).is_some())
            .collect();
        write!(out, " {vps:?} {sps:?} {pps:?}").expect("room");
        out.push('\n');
    }
    said::sorted(&out)
}

fn unit(nalu: Nalu, parser: &mut Parser, independent: &mut Option<SliceHeader>, out: &mut String) {
    let (header, data) = (nalu.header.clone(), nalu.as_ref());
    let (kind, layer) = (header.type_.value(), header.nuh_layer_id);
    let temporal_id = header.nuh_temporal_id();
    write!(out, "{kind} {layer} {temporal_id} {} ", said::hash(data)).expect("room");
    match header.type_ {
        NaluType::Vps => {
            let whole = Vps::parse(data, MAX_BYTES).map_err(error);
            let stored = parser.parse_vps(&nalu);
            note("VPS", &stored);
            write!(out, "{whole:?} {:?}", stored.map_err(error))
        }
        NaluType::Sps => {
            let whole = Sps::parse(data, MAX_BYTES).map_err(error);
            let short = Sps::parse_without_vui(data, MAX_BYTES).map_err(error);
            let stored = parser.parse_sps(&nalu);
            note("SPS", &stored);
            let stored = stored.map_err(error);
            let derived = stored.map(|it| (it.visible_rectangle(), it.max_dpb_size()));
            write!(out, "{whole:?} {short:?} {stored:?} {derived:?}")
        }
        NaluType::Pps => {
            let stored = parser.parse_pps(&nalu);
            note("PPS", &stored);
            match stored {
                Ok(it) => write!(out, "Ok({})", said_pps(it)),
                Err(it) => write!(out, "Err({:?})", error(it)),
            }
        }
        type_ if type_.is_slice() => {
            let slice = parser.parse_slice_header(nalu);
            note("slice", &slice);
            match slice {
                Ok(mut slice) => {
                    let header = slice.header.clone();
                    LAST.set(describe(&header));
                    write!(out, "{kind} Ok({header:?})").expect("room");
                    if !header.dependent_slice_segment_flag {
                        *independent = Some(header);
                    } else if let Some(from) = independent {
                        let whole = slice.replace_header(from.clone());
                        whole.expect("a dependent segment");
                        write!(out, " {:?}", slice.header).expect("room");
                    }
                    Ok(())
                }
                Err(it) => write!(out, "{kind} Err({:?})", error(it)),
            }
        }
        _ => {
            LAST.set("another unit".into());
            Ok(())
        }
    }
    .expect("room");
}

/// Of one slice without a start code, as a stream can't have all that is wrong in a unit.
fn cut_real(unit: &[u8]) -> String {
    thread_local! {
        static SETS: Parser = {
            let mut parser = Parser::new(MAX_BYTES);
            let sets = long::sets();
            let mut cursor = Cursor::new(&sets[..]);
            let mut next = || Nalu::next(&mut cursor, MAX_BYTES).expect("a unit");
            parser.parse_sps(&next()).expect("an SPS");
            parser.parse_pps(&next()).expect("a PPS");
            parser
        };
    }
    let mut out = String::new();
    match Nalu::new(unit, MAX_BYTES) {
        Ok(nalu) => SETS.with(|sets| self::unit(nalu, &mut sets.clone(), &mut None, &mut out)),
        Err(it) => write!(out, "{:?}", error(it)).expect("room"),
    }
    said::sorted(&out)
}

fn cut_ours(unit: &[u8]) -> String {
    use kodecs_h265::{Nalu, Parser, Units};
    let sets = long::sets();
    let mut parser = Parser::new(MAX_BYTES);
    let mut units = Units::new(&sets);
    let mut next = || units.next(MAX_BYTES).expect("a unit").expect("another");
    parser.parse_sps(&next()).expect("an SPS");
    parser.parse_pps(&next()).expect("a PPS");
    let mut out = String::new();
    match Nalu::new(unit, MAX_BYTES) {
        Ok(nalu) => said::unit(&nalu, &mut parser, &mut None, &mut out),
        Err(it) => write!(out, "{it:?}").expect("room"),
    }
    said::sorted(&out)
}

/// What a slice uses, so that each combination counts as a kind of answer.
fn describe(header: &SliceHeader) -> String {
    let mut all = format!("slice: {:?}", header.type_);
    let weights = &header.pred_weight_table;
    let modified = &header.ref_pic_list_modification;
    for (name, used) in [
        ("dependent", header.dependent_slice_segment_flag),
        (
            "long-term",
            header.num_long_term_sps + header.num_long_term_pics > 0,
        ),
        (
            "predicted set",
            header
                .short_term_ref_pic_set
                .inter_ref_pic_set_prediction_flag,
        ),
        (
            "weights",
            (weights.luma_weight_l0_flag.contains(&true))
                || weights.chroma_weight_l0_flag.contains(&true),
        ),
        (
            "ordered",
            !modified.list_entry_l0.is_empty() || !modified.list_entry_l1.is_empty(),
        ),
        ("entry points", header.num_entry_point_offsets > 0),
    ] {
        if used {
            all += ", ";
            all += name;
        }
    }
    all
}

// ---- Inputs

/// A slice whose header ends near where our parser cuts what it unescapes, with bytes there that are part of escapes, or wrong.
fn cut(rng: &mut StdRng) -> Vec<u8> {
    let limit = PREFIX << rng.random_range(0..3);
    let length = match rng.random_range(0..4) {
        0 => rng.random_range(20..limit + 50),
        _ => rng.random_range(limit - 6..limit + 6),
    };
    let mut bytes = long::header_of(length).0;
    let mut run = |bytes: &mut Vec<u8>, count: usize| {
        while bytes.len() < count {
            match rng.random_range(0..40) {
                0 => bytes.push(rng.random()),
                1 => bytes.push(rng.random_range(0..5)),
                _ => bytes.extend([0, 0, 3]),
            }
        }
    };
    let most = bytes.len().max(limit) + 700;
    run(&mut bytes, most);
    let mut unit = vec![19 << 1, 1];
    unit.extend(bytes);
    for _ in 0..rng.random_range(0..4) {
        let at = 2 + limit - 5 + rng.random_range(0..10);
        unit[at] = [0, 0, 0, 1, 2, 3, 3, 4, 0x80, 0xff][rng.random_range(0..10)];
    }
    let end = rng.random_range(limit - 5..=unit.len());
    if rng.random() {
        unit.truncate(end);
    }
    unit
}

fn mutated(rng: &mut StdRng) -> Vec<u8> {
    thread_local! {
        static FIXTURES: Vec<Vec<u8>> = fixtures(Path::new(".tmp/kodecs/kodecs"));
    }
    let mut bytes = FIXTURES.with(|all| all[rng.random_range(0..all.len())].clone());
    // Most of what we read is at the start of a stream, and of a unit.
    let mut starts: Vec<_> = (0..bytes.len() - 3)
        .filter(|at| bytes[*at..].starts_with(&[0, 0, 1]))
        .collect();
    starts.truncate(8);
    for _ in 0..rng.random_range(0..4) {
        let start = starts[rng.random_range(0..starts.len())] + 3;
        let at = (start + rng.random_range(0..60)).min(bytes.len() - 1);
        match rng.random_range(0..4) {
            0 => bytes[at] = rng.random(),
            1 => bytes[at] ^= 1 << rng.random_range(0..8),
            2 => bytes.insert(at, rng.random()),
            _ => {
                bytes.remove(at);
            }
        }
    }
    let end = rng.random_range(0..4 * bytes.len());
    bytes.truncate(end);
    bytes
}

#[derive(Default)]
struct Bits {
    bytes: Vec<u8>,
    count: usize,
}

impl Bits {
    fn bits(&mut self, count: u32, value: u32) {
        for i in (0..count).rev() {
            if self.count % 8 == 0 {
                self.bytes.push(0);
            }
            *self.bytes.last_mut().expect("a byte") |=
                ((value >> i & 1) as u8) << (7 - self.count % 8);
            self.count += 1;
        }
    }

    fn code(&mut self, value: u32) {
        let length = (value + 1).ilog2();
        self.bits(length, 0);
        self.bits(length + 1, value + 1);
    }

    /// Bits that are more often 1, so that they have more flags and shorter codes.
    fn random(&mut self, rng: &mut StdRng, count: usize) {
        let ones = [0.5, 0.65, 0.8, 0.9][rng.random_range(0..4)];
        for _ in 0..count {
            self.bits(1, rng.random_bool(ones).into());
        }
    }

    /// The first `count` bits.
    fn first(&self, count: usize) -> Bits {
        let mut it = Bits {
            bytes: self.bytes[..count.div_ceil(8)].to_vec(),
            count,
        };
        if count % 8 != 0 {
            *it.bytes.last_mut().expect("a byte") &= 0xff << (8 - count % 8);
        }
        it
    }

    /// As a unit with a start code. With `damage`, a few have no escape where one belongs, or another layer.
    fn unit(&self, kind: u8, damage: Option<&mut StdRng>) -> Vec<u8> {
        let mut bits = self.first(self.count);
        bits.bits(1, 1);
        let mut out = vec![0, 0, 1, kind << 1, 1];
        let mut unescaped = usize::MAX;
        if let Some(rng) = damage
            && rng.random_ratio(1, 100)
        {
            if rng.random() {
                out[4] = rng.random();
            } else {
                unescaped = rng.random_range(0..3);
            }
        }
        let mut zeros = 0;
        for byte in bits.bytes {
            if zeros == 2 && byte <= 3 {
                if unescaped != 0 {
                    out.push(3);
                }
                unescaped = unescaped.wrapping_sub(1);
                zeros = 0;
            }
            out.push(byte);
            zeros = if byte == 0 { zeros + 1 } else { 0 };
        }
        out
    }
}

/// A stream, and what the real parser knows after it.
struct Stream {
    out: Vec<u8>,
    parser: Parser,
}

impl Stream {
    fn read(parser: &mut Parser, unit: &[u8]) -> Result<(), Error> {
        let nalu = Nalu::new(&unit[3..], MAX_BYTES)?;
        match nalu.header.type_ {
            NaluType::Vps => parser.parse_vps(&nalu).map(drop),
            NaluType::Sps => parser.parse_sps(&nalu).map(drop),
            NaluType::Pps => parser.parse_pps(&nalu).map(drop),
            _ => parser.parse_slice_header(nalu).map(drop),
        }
    }

    /// Adds a unit that is mostly one that the real parser takes.
    fn add(&mut self, rng: &mut StdRng, kind: u8, make: fn(&mut StdRng, u8) -> Bits) {
        let mut bits = make(rng, kind);
        for _ in 0..rng.random_range(0..40) {
            let fits = |count: usize| {
                Self::read(
                    &mut self.parser.clone(),
                    &bits.first(count).unit(kind, None),
                )
            };
            // Bits are left after a set. The more we keep, the later it fails.
            let is_long = |error: &Error| {
                matches!(
                    error,
                    Error::Invalid("rbsp_stop_one_bit" | "data after rbsp_trailing_bits")
                )
            };
            let found = match fits(bits.count) {
                Ok(()) => Some(bits.count),
                Err(error) if is_long(&error) => {
                    let (mut short, mut long) = (0, bits.count);
                    while long - short > 1 {
                        let middle = (short + long) / 2;
                        match fits(middle) {
                            Err(error) if !is_long(&error) => short = middle,
                            _ => long = middle,
                        }
                    }
                    fits(long).is_ok().then_some(long)
                }
                Err(_) => None,
            };
            if let Some(count) = found {
                bits = bits.first(count);
                break;
            }
            bits = make(rng, kind);
        }
        let unit = bits.unit(kind, Some(rng));
        let _ = Self::read(&mut self.parser, &unit);
        self.out.extend(unit);
    }
}

/// Streams right at a limit and just past it, which random ones hardly meet.
fn edges() -> Vec<Vec<u8>> {
    // Of 512 by 512 samples in 32 by 32 blocks, with 3 long-term pictures.
    let mut sps = Bits::default();
    sps.bits(8, 1);
    for _ in 0..11 {
        sps.bits(8, 0);
    }
    sps.bits(8, 186);
    for code in [0, 0, 512, 512] {
        sps.code(code);
    }
    sps.bits(1, 0);
    for code in [0, 0, 0] {
        sps.code(code);
    }
    sps.bits(1, 0);
    for code in [5, 0, 0, 0, 1, 0, 0, 0, 0] {
        sps.code(code);
    }
    sps.bits(4, 0);
    sps.code(0);
    sps.bits(1, 1);
    sps.code(3);
    sps.bits(3 * 5, 0b00011_00100_00111);
    sps.bits(4, 0);
    let sps = sps.unit(33, None);

    let pps = |tiles: Option<(&[u32], bool, &[u32])>| {
        let mut bits = Bits::default();
        bits.code(0);
        bits.code(0);
        bits.bits(7, 0);
        for _ in 0..3 {
            bits.code(0);
        }
        bits.bits(3, 0);
        bits.code(0);
        bits.code(0);
        bits.bits(4, 0);
        bits.bits(1, tiles.is_some().into());
        bits.bits(1, 0);
        if let Some((counts, uniform, sizes)) = tiles {
            counts.iter().for_each(|it| bits.code(*it));
            bits.bits(1, uniform.into());
            sizes.iter().for_each(|it| bits.code(*it));
            bits.bits(1, 0);
        }
        bits.bits(4, 0);
        bits.code(0);
        bits.bits(2, 0);
        bits.unit(34, None)
    };
    let tiles: [(&[u32], bool, &[u32]); 10] = [
        (&[0, 21], true, &[]),
        (&[0, 22], true, &[]),
        (&[19, 0], true, &[]),
        (&[20, 0], true, &[]),
        (&[1, 0], false, &[30]),
        (&[1, 0], false, &[31]),
        (&[0, 2], false, &[0, 29]),
        (&[0, 2], false, &[0, 30]),
        (&[0, 2], false, &[29, 0]),
        (&[0, 21], false, &[0; 21]),
    ];
    let mut all: Vec<_> = tiles
        .into_iter()
        .map(|it| [&sps[..], &pps(Some(it))].concat())
        .collect();
    // The number of a long-term picture, of which there are 3.
    for index in 0..4 {
        let mut slice = Bits::default();
        slice.bits(1, 1);
        slice.code(0);
        slice.code(1);
        slice.bits(4, 5);
        slice.bits(1, 0);
        for code in [0, 0, 1, 0] {
            slice.code(code);
        }
        slice.bits(2, index);
        slice.bits(1, 0);
        // No other count, no fewer candidates for a merge, and the same quality.
        slice.bits(1, 0);
        slice.code(0);
        slice.code(0);
        slice.bits(8, 0x80);
        slice.bits(32, 0x1234_5678);
        all.push([&sps[..], &pps(None), &slice.unit(1, None)].concat());
    }
    // The longest codes, and one that is longer.
    for zeros in [30, 31, 32, 33] {
        let mut bits = Bits::default();
        bits.bits(zeros.min(32), 0);
        bits.bits(zeros - zeros.min(32), 0);
        bits.bits(32, u32::MAX);
        bits.bits(32, u32::MAX);
        all.push(bits.unit(34, None));
    }
    // Slices that need more than the first prefix, or whose data starts long after it.
    let sets = long::sets();
    let zeros = [0, 0, 3].repeat(PREFIX / 2);
    for length in [PREFIX - 1, PREFIX, PREFIX + 1, 3 * PREFIX] {
        for end in [&[1][..], &[2], &[4], &[3, 0x80]] {
            let header = long::header_of(length).0;
            let slice = [&[0, 0, 1, 19 << 1, 1], &header[..], &zeros, end].concat();
            all.push([&sets[..], &slice].concat());
        }
    }
    // An escape that ends a unit, with and without another after it.
    all.push(vec![0, 0, 1, 34 << 1, 1, 0xff, 0, 0, 3]);
    all.push(vec![
        0,
        0,
        1,
        34 << 1,
        1,
        0xff,
        0,
        0,
        3,
        0,
        0,
        1,
        34 << 1,
        1,
        0xff,
    ]);
    all
}

/// Mostly 0, as other sets then find it.
fn id(rng: &mut StdRng) -> u32 {
    if rng.random_ratio(1, 12) {
        rng.random_range(0..3)
    } else {
        0
    }
}

fn profile(rng: &mut StdRng, bits: &mut Bits, sub_layers: u32) {
    bits.bits(8, rng.random());
    bits.random(rng, 32);
    for _ in 0..6 {
        bits.bits(8, rng.random());
    }
    let level = [30, 93, 120, 186, 186, 186, 255, 7][rng.random_range(0..8)];
    bits.bits(8, level);
    if sub_layers > 0 {
        bits.bits(16, 0);
    }
}

/// `sub_layer_ordering_info`, with room for many pictures.
fn ordering(rng: &mut StdRng, bits: &mut Bits, sub_layers: u32) {
    let present = rng.random_bool(0.5);
    bits.bits(1, present.into());
    let pictures = rng.random_range(3..16);
    for _ in 0..if present { sub_layers + 1 } else { 1 } {
        bits.code(pictures);
        bits.code(2);
        bits.code(rng.random_range(0..5));
    }
}

fn vps(rng: &mut StdRng, _: u8) -> Bits {
    let mut bits = Bits::default();
    let sub_layers = rng.random_range(0..3);
    bits.bits(4, id(rng));
    bits.bits(2, 3);
    bits.bits(6, 0);
    bits.bits(3, sub_layers);
    bits.bits(1, 1);
    bits.bits(16, 0xffff);
    profile(rng, &mut bits, sub_layers);
    ordering(rng, &mut bits, sub_layers);
    bits.bits(6, rng.random_range(0..4));
    let count = rng.random_range(0..500);
    bits.random(rng, count);
    bits
}

fn sps(rng: &mut StdRng, _: u8) -> Bits {
    let mut bits = Bits::default();
    let sub_layers = rng.random_range(0..3);
    bits.bits(4, 0);
    bits.bits(3, sub_layers);
    bits.bits(1, 1);
    profile(rng, &mut bits, sub_layers);
    bits.code(id(rng));
    let chroma = rng.random_range(0..4);
    bits.code(chroma);
    if chroma == 3 {
        bits.bits(1, rng.random_ratio(1, 4).into());
    }
    for _ in 0..2 {
        let most = [4, 30, 263][rng.random_range(0..3)];
        bits.code(
            64 * rng.random_range(1..=most)
                + 8 * rng.random_range(0..8) * u32::from(rng.random_ratio(1, 4)),
        );
    }
    let window = rng.random_bool(0.5);
    bits.bits(1, window.into());
    if window {
        for _ in 0..4 {
            bits.code(rng.random_range(0..20));
        }
    }
    bits.code(rng.random_range(0..9));
    bits.code(rng.random_range(0..9));
    bits.code(rng.random_range(0..13));
    ordering(rng, &mut bits, sub_layers);
    let min_coding = rng.random_range(0..4);
    bits.code(min_coding);
    bits.code(rng.random_range(0..=3 - min_coding));
    if rng.random_bool(0.5) {
        // No scaling lists and no PCM, which often fail.
        bits.code(0);
        bits.code(0);
        bits.code(0);
        bits.code(0);
        bits.bits(1, 0);
        bits.bits(2, 3);
        bits.bits(1, 0);
        bits.code(rng.random_range(0..5));
    }
    let count = if rng.random_bool(0.1) {
        9000
    } else {
        rng.random_range(200..1500)
    };
    bits.random(rng, count);
    bits
}

fn pps(rng: &mut StdRng, _: u8) -> Bits {
    let mut bits = Bits::default();
    bits.code(id(rng));
    bits.code(id(rng));
    bits.random(rng, 7);
    bits.code(rng.random_range(0..15));
    bits.code(rng.random_range(0..15));
    // The offsets of the quantisation parameters.
    bits.code(rng.random_range(0..20));
    bits.bits(2, rng.random_range(0..4));
    let delta = rng.random_bool(0.5);
    bits.bits(1, delta.into());
    if delta {
        bits.code(0);
    }
    bits.code(rng.random_range(0..25));
    bits.code(rng.random_range(0..25));
    bits.bits(4, rng.random_range(0..16));
    let tiles = rng.random_bool(0.4);
    bits.bits(1, tiles.into());
    bits.bits(1, rng.random_range(0..2));
    if tiles {
        for _ in 0..2 {
            let most = [4, 23, 400][rng.random_range(0..20_usize).saturating_sub(17)];
            bits.code(rng.random_range(0..most));
        }
    }
    let count = if rng.random_bool(0.1) {
        9000
    } else {
        rng.random_range(50..800)
    };
    bits.random(rng, count);
    bits
}

fn slice(rng: &mut StdRng, kind: u8) -> Bits {
    let mut bits = Bits::default();
    bits.bits(1, rng.random_bool(0.6).into());
    if kind >= 16 {
        bits.bits(1, rng.random_range(0..2));
    }
    bits.code(id(rng));
    let count = rng.random_range(100..2000);
    bits.random(rng, count);
    bits
}

fn generated(rng: &mut StdRng) -> Vec<u8> {
    let mut stream = Stream {
        out: Vec::new(),
        parser: Parser::new(MAX_BYTES),
    };
    let last = rng.random_range(0..12);
    if last == 0 {
        stream.add(rng, 32, vps);
        return stream.out;
    }
    stream.add(rng, 33, sps);
    if last == 1 {
        return stream.out;
    }
    stream.add(rng, 34, pps);
    if last == 2 {
        return stream.out;
    }
    for _ in 0..rng.random_range(1..4) {
        match rng.random_range(0..12) {
            0 => stream.add(rng, 33, sps),
            1 => stream.add(rng, 34, pps),
            _ => {}
        }
        let kind = [0, 1, 1, 1, 1, 19, 20, 21][rng.random_range(0..8)];
        stream.add(rng, kind, slice);
    }
    stream.out
}
