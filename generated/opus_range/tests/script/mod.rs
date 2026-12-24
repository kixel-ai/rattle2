//! `rattle/opus_range/src/cases.rt` again, over the safe functions, and in `parity/kodecs_syntax` over those of `kodecs-opus`.

/// What both decoders can do.
pub trait Range {
    fn bit_logp(&mut self, logp: u32) -> bool;
    fn icdf(&mut self, table: &[u8], bits: u32) -> usize;
    fn uint(&mut self, total: u32) -> u32;
    fn bits(&mut self, count: u32) -> u32;
    /// The next symbol of `total`, of which this then takes the parts that `parts` says.
    fn symbol(&mut self, total: u32, parts: impl Fn(u32) -> (u32, u32)) -> u32;
    fn bin(&mut self, bits: u32) -> u32;
    fn len(&self) -> usize;
    fn truncate(&mut self, len: usize);
    fn skip_to_end(&mut self);
    /// The range, and how much was read, in bits and in eighths of one.
    fn state(&self) -> [u32; 3];
}

impl Range for opus_range::Decoder<'_> {
    fn bit_logp(&mut self, logp: u32) -> bool {
        self.bit_logp(logp)
    }
    fn icdf(&mut self, table: &[u8], bits: u32) -> usize {
        self.icdf(table, bits).expect("it ends in 0")
    }
    fn uint(&mut self, total: u32) -> u32 {
        self.uint(total).expect("it is over 1")
    }
    fn bits(&mut self, count: u32) -> u32 {
        self.bits(count).expect("it is up to 25")
    }
    fn symbol(&mut self, total: u32, parts: impl Fn(u32) -> (u32, u32)) -> u32 {
        let symbol = self.decode(total).expect("it is below the range");
        let (start, end) = parts(symbol.index());
        assert!(self.update(symbol, start, end));
        symbol.index()
    }
    fn bin(&mut self, bits: u32) -> u32 {
        let symbol = self.decode_bin(bits).expect("it is below the range");
        assert!(self.update(symbol, symbol.index(), symbol.index() + 1));
        symbol.index()
    }
    fn len(&self) -> usize {
        self.len()
    }
    fn truncate(&mut self, len: usize) {
        self.truncate(len);
    }
    fn skip_to_end(&mut self) {
        self.skip_to_end();
    }
    fn state(&self) -> [u32; 3] {
        [self.range(), self.tell(), self.tell_frac()]
    }
}

const TABLES: [[u8; 8]; 4] = [
    [224, 192, 160, 128, 96, 64, 32, 0],
    [255, 254, 3, 2, 1, 0, 0, 0],
    [120, 0, 0, 0, 0, 0, 0, 0],
    [64, 63, 40, 16, 7, 3, 1, 0],
];

/// The calls, 4 bytes for each, and the frame after them.
pub fn parts(bytes: &[u8]) -> (&[u8], &[u8]) {
    let Some((count, rest)) = bytes.split_first() else {
        return (&[], &[]);
    };
    rest.split_at(usize::from(*count).min(rest.len()))
}

/// All answers, and what each call left.
pub fn answers(script: &[u8], mut decoder: impl Range) -> Vec<[u32; 4]> {
    let answer = |decoder: &_, answer| {
        let [range, tell, tell_frac] = Range::state(decoder);
        [answer, range, tell, tell_frac]
    };
    let mut all = vec![answer(&decoder, 0)];
    for it in script.as_chunks::<4>().0 {
        let number = u32::from_le_bytes([it[1], it[2], it[3], 0]);
        let given = match it[0] % 9 {
            0 => decoder.bit_logp(number % 20).into(),
            1 => decoder.icdf(&TABLES[(number % 4) as usize], 8) as u32,
            2 => decoder.uint(number + 2),
            3 => decoder.bits(number % 26),
            4 => {
                let (total, around) = (number % 32768 + 1, number / 256);
                decoder.symbol(total, |index| {
                    let start = index.saturating_sub(around % 7);
                    (start, (index + 1 + around % 5).min(total))
                })
            }
            5 => decoder.bin(number % 16),
            6 => {
                decoder.truncate(decoder.len().saturating_sub((number % 4) as usize));
                decoder.len() as u32
            }
            7 if number.is_multiple_of(16) && decoder.len() > 0 => {
                decoder.skip_to_end();
                0
            }
            _ => decoder.uint(number * 256 + 255),
        };
        all.push(answer(&decoder, given));
    }
    all
}

/// FNV-1a, of a word at a time as in `cases.rt`.
pub fn hash(answers: &[[u32; 4]]) -> u64 {
    fnv(answers.iter().flatten().copied())
}

pub fn fnv(all: impl Iterator<Item = impl Into<u64>>) -> u64 {
    all.fold(0xcbf2_9ce4_8422_2325, |hash, it| {
        (hash ^ it.into()).wrapping_mul(0x100_0000_01b3)
    })
}
