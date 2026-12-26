//! What 1024 spectral lines cost in each book, beside oxideav-aac's decoder. The bits are random, so a codeword comes as often as its
//! length says that it does in a stream that the book is good for.

use std::fmt;

use crate::bits::section;
use aac_bits_spike::spectral;
use oxideav_aac::ics_info::IcsInfo;
use oxideav_aac::section_data::SectionData;
use oxideav_aac::spectral_data::SpectralData;
use oxideav_core::bits::BitReader;
use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};

#[derive(Clone, Copy)]
pub struct Case {
    pub book: u8,
    pub is_port: bool,
}

impl fmt::Display for Case {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "book{}/{}",
            self.book,
            if self.is_port { "port" } else { "oxideav" }
        )
    }
}

pub fn cases() -> Vec<Case> {
    // The ways to write a number: signed fours, fours with signs, signed pairs, pairs with signs, and escapes.
    [1, 3, 5, 7, 9, 11]
        .into_iter()
        .flat_map(|book| [true, false].map(|is_port| Case { book, is_port }))
        .collect()
}

pub struct Work {
    case: Case,
    data: Vec<u8>,
    lines: Vec<i16>,
    info: IcsInfo,
    section: SectionData,
}

pub fn work(case: Case) -> Work {
    let (info, section) = section(case.book, 49);
    // The first random bits that have no bad escape.
    for seed in 0.. {
        let mut rng = StdRng::seed_from_u64(seed);
        let data: Vec<u8> = (0..3000).map(|_| rng.random()).collect();
        let mut lines = vec![0; 1024];
        if spectral(&data, 0, case.book, &mut lines).is_ok() {
            return Work {
                case,
                data,
                lines,
                info,
                section,
            };
        }
    }
    unreachable!()
}

/// Does the work of one frame, and gives a number that depends on it.
pub fn run(it: &mut Work) -> i32 {
    if it.case.is_port {
        spectral(&it.data, 0, it.case.book, &mut it.lines).unwrap();
        i32::from(it.lines[5])
    } else {
        SpectralData::parse(&mut BitReader::new(&it.data), &it.info, &it.section, 4)
            .unwrap()
            .x_quant[0][5]
    }
}
