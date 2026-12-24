//! Sequence headers: some that real encoders wrote, random ones that say something of each field, and damaged ones.

use rand::RngExt;
use rand_pcg::Pcg64Mcg;

/// The first ones of small clips, by encoder: libaom 3 (4:2:0, 4:2:2 at 12 bits, 4:4:4, luma alone, a decoder model, sRGB and a
/// still picture), rav1e and SVT-AV1 (the default, 10 bits with film grain, and low delay). The last two are of moq-mux's tests.
pub const REAL: [&str; 13] = [
    "0a0a00000002afff9b5f2008",
    "0a0a400000032dffcdaf9622",
    "0a0d20000002afff9b5f2c08080440",
    "0a0a00000002afff9b5f2540",
    "0a1e040000000400000079780000000a530000035f915f90baaffff036be4010",
    "0a0d20000002afff9b5f2404340080",
    "0a0618157ffda008",
    "0a0d000000f957ffc4215102020214",
    "0a0b0000000cc4ff6712be4010",
    "0a0e0000000cc4ff6712be5408082430",
    "0a0b00000042abbfc3712be401",
    "0a0b00000024c4ffdf12be4010",
    "0a20240000000400000029780000000a530000035f915f90bc3cffbcdaf92021a004",
];

pub fn bytes(hex: &str) -> Vec<u8> {
    (0..hex.len() / 2)
        .map(|it| u8::from_str_radix(&hex[2 * it..2 * it + 2], 16).expect("hexadecimal"))
        .collect()
}

#[derive(Default)]
struct Writer {
    bytes: Vec<u8>,
    /// Bits left of the last byte.
    left: u32,
}

impl Writer {
    fn bits(&mut self, count: u32, value: u64) {
        for shift in (0..count).rev() {
            if self.left == 0 {
                self.bytes.push(0);
                self.left = 8;
            }
            self.left -= 1;
            *self.bytes.last_mut().expect("a byte") |= ((value >> shift & 1) as u8) << self.left;
        }
    }

    fn any(&mut self, random: &mut Pcg64Mcg, count: u32) -> u64 {
        let all = u64::MAX >> (64 - count);
        // The least and the most are often where a mistake is.
        let value = match random.random_range(0..8) {
            0 => 0,
            1 => all,
            _ => random.random::<u64>() & all,
        };
        self.bits(count, value);
        value
    }

    fn flag(&mut self, random: &mut Pcg64Mcg, chance: f64) -> bool {
        let is_set = random.random_bool(chance);
        self.bits(1, is_set.into());
        is_set
    }
}

fn unit_header(random: &mut Pcg64Mcg, w: &mut Writer) {
    w.bits(1, random.random_bool(0.01).into());
    if random.random_bool(0.9) {
        w.bits(4, 1);
    } else {
        w.any(random, 4);
    }
    let has_extension = w.flag(random, 0.2);
    let has_size = w.flag(random, 0.8);
    w.flag(random, 0.1);
    if has_extension {
        w.any(random, 8);
    }
    if has_size {
        // Any number of bytes, up to more than count.
        for _ in 0..[0, 0, 0, 1, 2, 6, 7, 8][random.random_range(0..8)] {
            w.bits(1, 1);
            w.any(random, 7);
        }
        w.bits(1, 0);
        w.any(random, 7);
    }
}

fn color(random: &mut Pcg64Mcg, w: &mut Writer, profile: u64) {
    let is_high = w.flag(random, 0.5);
    let is_12 = is_high && profile == 2 && w.flag(random, 0.5);
    let is_mono = profile != 1 && w.flag(random, 0.2);
    let mut is_srgb = false;
    if w.flag(random, 0.5) {
        if random.random_bool(0.4) {
            // sRGB, or all but one of its three.
            let mut all = [1, 13, 0];
            if random.random_bool(0.4) {
                all[random.random_range(0..3)] = random.random_range(0..20);
            }
            is_srgb = all == [1, 13, 0];
            all.iter().for_each(|it| w.bits(8, *it));
        } else {
            w.any(random, 24);
        }
    }
    if is_mono {
        w.flag(random, 0.5);
        return;
    }
    let mut is_420 = false;
    if !is_srgb {
        w.flag(random, 0.5);
        is_420 = profile == 0;
        if profile > 1 && is_12 {
            is_420 = w.flag(random, 0.6) && w.flag(random, 0.5);
        }
    }
    if is_420 {
        w.any(random, 2);
    }
    w.flag(random, 0.5);
}

fn sequence(random: &mut Pcg64Mcg) -> Vec<u8> {
    let mut w = Writer::default();
    unit_header(random, &mut w);
    let profile = if random.random_bool(0.95) {
        random.random_range(0..3)
    } else {
        random.random_range(0..8)
    };
    w.bits(3, profile);
    let is_still = w.flag(random, 0.3);
    let is_reduced = w.flag(random, if is_still { 0.5 } else { 0.01 });
    if is_reduced {
        w.any(random, 5);
    } else {
        let mut delay_bits = None;
        if w.flag(random, 0.5) {
            w.any(random, 32);
            w.any(random, 32);
            if w.flag(random, 0.5) {
                let zeros = match random.random_range(0..20) {
                    0 => 32,
                    1 => random.random_range(33..70),
                    2..5 => 31,
                    _ => random.random_range(0..31),
                };
                (0..zeros).for_each(|_| w.bits(1, 0));
                w.bits(1, 1);
                if zeros > 0 {
                    w.any(random, zeros.min(32));
                }
            }
            if w.flag(random, 0.6) {
                delay_bits = Some(w.any(random, 5) as u32 + 1);
                w.any(random, 32);
                w.any(random, 5);
                w.any(random, 5);
            }
        }
        let has_display_delay = w.flag(random, 0.4);
        let count = if random.random_bool(0.8) {
            random.random_range(0..4)
        } else {
            random.random_range(0..32)
        };
        w.bits(5, count);
        for _ in 0..=count {
            w.any(random, 12);
            let level = if random.random_bool(0.3) {
                random.random_range(6..10)
            } else {
                random.random_range(0..32)
            };
            w.bits(5, level);
            if level > 7 {
                w.flag(random, 0.5);
            }
            if let Some(bits) = delay_bits
                && w.flag(random, 0.7)
            {
                w.any(random, bits);
                w.any(random, bits);
                w.flag(random, 0.5);
            }
            if has_display_delay && w.flag(random, 0.7) {
                w.any(random, 4);
            }
        }
    }
    let [width, height] = [(); 2].map(|()| w.any(random, 4) as u32 + 1);
    w.any(random, width);
    w.any(random, height);
    if !is_reduced && w.flag(random, 0.3) {
        w.any(random, 7);
    }
    w.any(random, 3);
    if !is_reduced {
        w.any(random, 4);
        let has_order_hint = w.flag(random, 0.6);
        if has_order_hint {
            w.any(random, 2);
        }
        if w.flag(random, 0.5) || w.flag(random, 0.5) {
            // Each frame chooses the tools, or all have them. Then so with vectors.
            if !w.flag(random, 0.5) {
                w.flag(random, 0.5);
            }
        }
        if has_order_hint {
            w.any(random, 3);
        }
    }
    w.any(random, 3);
    color(random, &mut w, profile);
    w.flag(random, 0.5);
    w.bytes
}

pub fn any(random: &mut Pcg64Mcg) -> Vec<u8> {
    let mut unit = match random.random_range(0..20) {
        0 => (0..random.random_range(0..60))
            .map(|_| random.random())
            .collect(),
        1..4 => bytes(REAL[random.random_range(0..REAL.len())]),
        _ => sequence(random),
    };
    if random.random_bool(0.3) && !unit.is_empty() {
        for _ in 0..random.random_range(1..4) {
            let at = random.random_range(0..unit.len());
            unit[at] ^= 1 << random.random_range(0..8);
        }
    }
    if random.random_bool(0.1) {
        unit.truncate(random.random_range(0..=unit.len()));
    }
    if random.random_bool(0.1) {
        unit.push(random.random());
    }
    unit
}
