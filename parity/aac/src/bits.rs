//! The parsers beside those of oxideav-aac.

use std::collections::BTreeMap;

use aac_bits_spike::{Config, Error, Signal, parse_adts, parse_config, spectral};
use oxideav_aac::adts::AdtsHeader;
use oxideav_aac::asc::{AudioSpecificConfig, FrameLength};
use oxideav_aac::ics_info::IcsInfo;
use oxideav_aac::section_data::{Section, SectionData};
use oxideav_aac::spectral_data::SpectralData;
use oxideav_core::bits::BitReader;
use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};

/// Compares `count` random inputs of each kind, and prints how many of each answer there were.
pub fn compare(count: u64) {
    for (name, seen) in [
        ("config", configs(count)),
        ("ADTS", headers(count)),
        ("spectral", sections(count)),
    ] {
        println!("{name}: {count} inputs agree: {seen:#?}");
    }
}

type Seen = BTreeMap<String, u64>;

fn count(seen: &mut Seen, kind: impl Into<String>) {
    *seen.entry(kind.into()).or_default() += 1;
}

/// Bits, highest first.
#[derive(Default)]
struct Bits(Vec<bool>);

impl Bits {
    fn put(&mut self, value: u32, count: u32) {
        self.0
            .extend((0..count).rev().map(|it| value >> it & 1 == 1));
    }

    fn bytes(&self) -> Vec<u8> {
        let byte = |it: &[bool]| {
            it.iter()
                .enumerate()
                .fold(0, |byte, (at, bit)| byte | u8::from(*bit) << (7 - at))
        };
        self.0.chunks(8).map(byte).collect()
    }
}

/// A config that is mostly well formed.
fn config(rng: &mut StdRng) -> Vec<u8> {
    let mut bits = Bits::default();
    let rate = |rng: &mut StdRng, bits: &mut Bits, index: u32| {
        bits.put(index, 4);
        if index == 15 {
            bits.put(
                *[0, 24_000, 44_100, 48_000, 96_001]
                    .get(rng.random_range(0..5))
                    .unwrap(),
                24,
            );
        }
    };
    let index: u32 = rng.random_range(0..16);
    // Mostly the rate that is twice the core's.
    let doubled = if rng.random_bool(0.8) {
        index.saturating_sub(3)
    } else {
        rng.random_range(0..16)
    };
    let channels = *[0, 1, 1, 1, 2, 2, rng.random_range(0..16)]
        .get(rng.random_range(0..7))
        .unwrap();
    let outer = *[2, 2, 2, 5, 29, rng.random_range(0..31)]
        .get(rng.random_range(0..6))
        .unwrap();
    bits.put(outer, 5);
    rate(rng, &mut bits, index);
    bits.put(channels, 4);
    if outer == 5 || outer == 29 {
        rate(rng, &mut bits, doubled);
        bits.put(
            if rng.random_bool(0.95) {
                2
            } else {
                rng.random_range(0..31)
            },
            5,
        );
    }
    let special = if rng.random_bool(0.9) {
        0
    } else {
        rng.random_range(0..8)
    };
    bits.put(special >> 1, 2);
    if special >> 1 & 1 == 1 {
        bits.put(rng.random_range(0..1 << 14), 14);
    }
    bits.put(special & 1, 1);
    if channels == 0 {
        program(rng, &mut bits);
    }
    if rng.random() {
        bits.put(if rng.random_bool(0.95) { 0x2b7 } else { 0x2b6 }, 11);
        bits.put(if rng.random_bool(0.9) { 5 } else { 22 }, 5);
        let is_present = rng.random_bool(0.8);
        bits.put(u32::from(is_present), 1);
        if is_present {
            rate(rng, &mut bits, doubled);
            if rng.random() {
                bits.put(if rng.random_bool(0.9) { 0x548 } else { 0x549 }, 11);
                // Without this bit, half of the time it is as MP4Box writes it.
                if rng.random() {
                    bits.put(rng.random_range(0..2), 1);
                }
            }
        }
    }
    let mut data = bits.bytes();
    match rng.random_range(0..10) {
        0 => data.truncate(rng.random_range(0..=data.len())),
        1 => {
            let at = rng.random_range(0..data.len());
            data[at] ^= 1 << rng.random_range(0..8);
        }
        _ => {}
    }
    data
}

fn program(rng: &mut StdRng, bits: &mut Bits) {
    bits.put(rng.random_range(0..1 << 10), 10);
    let mut elements = 0;
    for _ in 0..3 {
        let count = if rng.random_bool(0.95) {
            rng.random_range(0..3)
        } else {
            rng.random_range(0..16)
        };
        elements += count;
        bits.put(count, 4);
    }
    let lfe = rng.random_range(0..3);
    let data = rng.random_range(0..3);
    let coupling = u32::from(rng.random_bool(0.1));
    bits.put(lfe, 2);
    bits.put(data, 3);
    bits.put(coupling, 4);
    for size in [4, 4, 3] {
        let is_there = rng.random_bool(0.3);
        bits.put(u32::from(is_there), 1);
        if is_there {
            bits.put(rng.random_range(0..1 << size), size);
        }
    }
    for _ in 0..elements {
        bits.put(rng.random_range(0..32), 5);
    }
    for _ in 0..4 * lfe + 4 * data + 5 * coupling {
        bits.put(rng.random_range(0..2), 1);
    }
    while !bits.0.len().is_multiple_of(8) {
        bits.put(0, 1);
    }
    let comment = rng.random_range(0..4);
    bits.put(comment, 8);
    bits.put(rng.random_range(0..1 << (8 * comment)), 8 * comment);
}

/// What ours should give, by what theirs read. It has every field of the syntax, and which of them to play is our choice.
fn expected(
    data: &[u8],
    it: &AudioSpecificConfig,
    end: u64,
) -> Result<(u32, u32, u8, Signal, Signal), &'static str> {
    let ga = &it.ga_body;
    if it.aot != 2 || ga.frame_length != FrameLength::Long1024 || ga.extension_flag {
        return Err("not LC");
    }
    let core = it.sample_rate;
    if core == 0 || core > 96_000 {
        return Err("rate");
    }
    let layout = match (&ga.pce, it.channel_configuration) {
        (Some(pce), _) if !pce.valid_cc_elements.is_empty() => return Err("coupling"),
        (Some(_), _) | (None, 1..=7) => it.channel_count(),
        (None, 11 | 12) => {
            if it.channel_configuration == 11 {
                7
            } else {
                8
            }
        }
        _ => return Err("channels"),
    };
    if layout == 0 || layout > 8 {
        return Err("channels");
    }
    // Theirs asks for 12 bits after the rate, and ours takes the 11 that MP4Box leaves.
    let is_short = it
        .trailing_sbr_probe
        .is_some_and(|it| it.sbr_present_flag && it.ps_present_flag.is_none())
        && 8 * data.len() as u64 - end == 11
        && (u32::from(data[data.len() - 2]) << 8 | u32::from(data[data.len() - 1])) & 0x7ff
            == 0x548;
    let is_lost = it.outer_aot == 2
        && it
            .trailing_sbr_probe
            .is_some_and(|it| it.extension_audio_object_type != 5);
    let extension = if is_lost {
        None
    } else {
        it.extension_sample_rate
    };
    if extension.is_some_and(|it| it == 0 || it > 96_000) {
        return Err("rate");
    }
    let sbr = match it.trailing_sbr_probe {
        _ if it.sbr_present && !is_lost => Signal::Present,
        Some(probe) if probe.extension_audio_object_type == 5 && !probe.sbr_present_flag => {
            Signal::Absent
        }
        _ if core > 24_000 => Signal::Absent,
        _ => Signal::Possible,
    };
    let rate = match sbr {
        Signal::Absent => core,
        _ => extension.unwrap_or(2 * core),
    };
    if rate != core && rate != 2 * core {
        return Err("rate");
    }
    let denied = it
        .trailing_sbr_probe
        .is_some_and(|it| it.ps_present_flag == Some(false));
    let ps = if it.ps_present || is_short {
        if layout != 1 {
            return Err("parametric stereo");
        }
        Signal::Present
    } else if matches!(sbr, Signal::Absent) || denied || layout != 1 {
        Signal::Absent
    } else {
        Signal::Possible
    };
    let channels = if matches!(ps, Signal::Absent) {
        layout as u8
    } else {
        2
    };
    Ok((core, rate, channels, sbr, ps))
}

fn configs(inputs: u64) -> Seen {
    let mut rng = StdRng::seed_from_u64(1);
    let mut seen = Seen::new();
    for _ in 0..inputs {
        let data = config(&mut rng);
        let ours = parse_config(&data);
        let theirs = AudioSpecificConfig::parse(&data);
        let Ok((theirs, end)) = &theirs else {
            // Theirs fails on an extension that it doesn't know, which ours passes over, as the standard has it.
            let is_known =
                ours.is_err() || !matches!(theirs, Err(oxideav_aac::Error::UnsupportedAot(_)));
            assert!(is_known, "{data:02x?}: {ours:?}, and theirs {theirs:?}");
            count(
                &mut seen,
                if ours.is_ok() {
                    format!("only ours reads it: {:?}", theirs.unwrap_err())
                } else {
                    "refused".into()
                },
            );
            continue;
        };
        match (expected(&data, theirs, *end), ours) {
            (Err(why), Err(_)) => count(&mut seen, format!("ours doesn't play it: {why}")),
            (Ok((core_rate, rate, channels, sbr, ps)), Ok(it)) => {
                let same = (it.core_rate, it.rate, it.channels) == (core_rate, rate, channels);
                assert!(
                    same && said(it.sbr) == said(sbr) && said(it.ps) == said(ps),
                    "{data:02x?}: {it:?}, and theirs {theirs:?}"
                );
                laid_out(&data, &it, theirs);
                count(
                    &mut seen,
                    format!("{channels} channels, SBR {}, PS {}", said(sbr), said(ps)),
                );
            }
            (expected, ours) => {
                panic!("{data:02x?}: {ours:?}, not {expected:?}, and theirs {theirs:?}")
            }
        }
    }
    seen
}

fn said(signal: Signal) -> &'static str {
    match signal {
        Signal::Absent => "absent",
        Signal::Present => "present",
        Signal::Possible => "possible",
    }
}

fn laid_out(data: &[u8], ours: &Config, theirs: &AudioSpecificConfig) {
    let Some(pce) = &theirs.ga_body.pce else {
        return;
    };
    let channels = [&pce.front_elements, &pce.side_elements, &pce.back_elements]
        .map(|it| it.iter().map(|it| 1 + u8::from(it.is_cpe)).sum::<u8>());
    let layout = ours.layout;
    let lfe = pce.lfe_element_tag_selects.len() as u8;
    assert_eq!(
        ([layout.front, layout.side, layout.back], layout.lfe),
        (channels, lfe),
        "{data:02x?}"
    );
}

fn headers(inputs: u64) -> Seen {
    let mut rng = StdRng::seed_from_u64(2);
    let mut seen = Seen::new();
    for _ in 0..inputs {
        let mut data: [u8; 16] = rng.random();
        if rng.random_bool(0.95) {
            // The sync, no layer, and LC at any rate.
            data[0] = 0xff;
            data[1] = data[1] & 9 | 0xf0;
            data[2] = data[2] & 0x3f | 0x40;
        }
        if rng.random() {
            // A frame of few bytes.
            data[3] &= !3;
            data[4] = 0;
        }
        let data = &data[..rng.random_range(0..=16)];
        let ours = parse_adts(data);
        match (AdtsHeader::parse(data), ours) {
            (Err(_), Err(_)) => count(&mut seen, "refused"),
            (Ok((theirs, size)), ours) => {
                let more = theirs.number_of_raw_data_blocks_in_frame - 1;
                // Theirs leaves the positions of the blocks to its decoder.
                let size = size + if size == 9 { 2 * usize::from(more) } else { 0 };
                let error = if theirs.profile != 1 {
                    Some("another profile")
                } else if usize::from(theirs.aac_frame_length) < size {
                    Some("a frame shorter than its header")
                } else if data.len() < size {
                    Some("positions that aren't there")
                } else {
                    None
                };
                let Ok(ours) = ours else {
                    count(
                        &mut seen,
                        format!("ours refuses {}", error.expect("a reason")),
                    );
                    continue;
                };
                assert_eq!(error, None, "{data:02x?}");
                let read = (
                    ours.core_rate,
                    ours.channels,
                    ours.frame_bytes,
                    usize::from(ours.header_bytes),
                    ours.blocks,
                );
                let theirs = (
                    theirs.sample_rate(),
                    theirs.channel_configuration,
                    theirs.aac_frame_length,
                    size,
                    more + 1,
                );
                assert_eq!(read, theirs, "{data:02x?}");
                count(&mut seen, format!("{} blocks", ours.blocks));
            }
            (theirs, ours) => panic!("{data:02x?}: {ours:?}, and theirs {theirs:?}"),
        }
    }
    seen
}

/// A frame of one section, whose lines stop at that band.
pub fn section(book: u8, bands: u8) -> (IcsInfo, SectionData) {
    // One long window at 44.1 kHz.
    let bits = [bands >> 2, bands << 6];
    let info = IcsInfo::parse(&mut BitReader::new(&bits), 2, 4, false).expect("side info");
    assert_eq!(info.max_sfb, bands);
    let all = SectionData {
        sections: vec![vec![Section {
            codebook: book,
            start: 0,
            end: bands,
        }]],
        sfb_cb: vec![vec![book; bands.into()]],
    };
    (info, all)
}

fn sections(inputs: u64) -> Seen {
    let mut rng = StdRng::seed_from_u64(3);
    let mut seen = Seen::new();
    for _ in 0..inputs {
        let book = rng.random_range(1..=11);
        let bands = rng.random_range(1..=49);
        let (info, all) = section(book, bands);
        let size = if rng.random_bool(0.7) {
            rng.random_range(500..1500)
        } else {
            rng.random_range(0..200)
        };
        let mut data: Vec<u8> = (0..size).map(|_| rng.random()).collect();
        // More ones or zeros than others, for the long codes and the escapes.
        match rng.random_range(0..4) {
            0 => data.iter_mut().for_each(|it| *it |= rng.random::<u8>()),
            1 => data.iter_mut().for_each(|it| *it &= rng.random::<u8>()),
            _ => {}
        }
        let first = rng.random_range(0..=8 * data.len().min(9)) as u32;
        let mut reader = BitReader::new(&data);
        reader.skip(first).expect("inside");
        let theirs = SpectralData::parse(&mut reader, &info, &all, 4);
        let lines = oxideav_aac::spectral_data::sect_sfb_offset(&info, 4).unwrap()[0]
            [usize::from(bands)] as usize;
        let mut ours = vec![0; lines];
        match (theirs, spectral(&data, first, book, &mut ours)) {
            (Ok(theirs), Ok(end)) => {
                assert_eq!(
                    u64::from(end),
                    reader.bit_position(),
                    "book {book}, bit {first} of {data:02x?}"
                );
                let same = theirs.x_quant[0].iter().copied().eq(ours
                    .iter()
                    .map(|it| i32::from(*it))
                    .chain([0].into_iter().cycle())
                    .take(theirs.x_quant[0].len()));
                assert!(same, "book {book}, bit {first} of {data:02x?}");
                count(&mut seen, format!("book {book:2}: all lines"));
            }
            // Theirs also reads the escapes that only streams of AAC-LD have, and ours none above what LC may.
            (Ok(theirs), Err(Error::Invalid))
                if theirs.x_quant[0].iter().any(|it| it.abs() > 8191) =>
            {
                count(&mut seen, format!("book {book:2}: an escape above 8191"));
            }
            (Err(_), Err(error)) => {
                let why = if matches!(error, Error::Truncated) {
                    "too few bits"
                } else {
                    "a bad escape"
                };
                count(&mut seen, format!("book {book:2}: {why}"));
            }
            (theirs, ours) => panic!(
                "book {book}, bit {first} of {data:02x?}: {ours:?}, and theirs {:?}",
                theirs.map(|_| ())
            ),
        }
    }
    seen
}
