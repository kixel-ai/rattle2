//! The range decoder of `kodecs-opus`, whose module is private, so this has its source.

use rand::RngExt;
use rand::rngs::StdRng;

use crate::Target;

#[expect(dead_code, unused_imports, reason = "its encoder")]
#[path = "../../../.tmp/kodecs_syntax/kodecs/kodecs-opus/src/safe/range/mod.rs"]
mod range;
#[path = "../../../generated/opus_range/tests/script/mod.rs"]
mod script;

use script::Range;

pub const TARGETS: &[Target] = &[Target {
    name: "range",
    real: |bytes| {
        let (script, frame) = script::parts(bytes);
        Some(encode(script::answers(script, range::Decoder::new(frame))))
    },
    ours: |bytes| {
        let (script, frame) = script::parts(bytes);
        let answers = script::answers(script, opus_range::Decoder::new(frame));
        // Rattle's own script says the same.
        assert_eq!(script::hash(&answers), opus_range::range_cases(bytes));
        Some(encode(answers))
    },
    input,
    label,
    recorded: 4,
}];

impl Range for range::Decoder<'_> {
    fn bit_logp(&mut self, logp: u32) -> bool {
        self.bit_logp(logp)
    }
    fn icdf(&mut self, table: &[u8], bits: u32) -> usize {
        self.icdf(table, bits)
    }
    fn uint(&mut self, total: u32) -> u32 {
        self.uint(total)
    }
    fn bits(&mut self, count: u32) -> u32 {
        self.bits(count)
    }
    fn symbol(&mut self, total: u32, parts: impl Fn(u32) -> (u32, u32)) -> u32 {
        let symbol = self.decode(total);
        let index = symbol.index();
        let (start, end) = parts(index);
        symbol.update(start..end);
        index
    }
    fn bin(&mut self, bits: u32) -> u32 {
        let symbol = self.decode_bin(bits);
        let index = symbol.index();
        symbol.update(index..index + 1);
        index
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

fn encode(answers: Vec<[u32; 4]>) -> Vec<u8> {
    answers
        .as_flattened()
        .iter()
        .flat_map(|it| it.to_le_bytes())
        .collect()
}

/// A few calls, and a frame that they often read past the end of.
fn input(rng: &mut StdRng) -> Vec<u8> {
    let calls = rng.random_range(0..=63);
    let mut bytes = vec![4 * calls];
    // Some scripts have calls of one kind only.
    let only = rng.random_bool(0.3).then(|| rng.random_range(0..9));
    for _ in 0..calls {
        bytes.push(only.unwrap_or_else(|| rng.random()));
        bytes.extend(rng.random::<[u8; 3]>());
    }
    let most = [2, 8, 40, 200][rng.random_range(0..4)];
    let len = rng.random_range(0..most);
    let zeros = [0.0, 0.0, 0.5, 1.0][rng.random_range(0..4)];
    let rare = [0, 0xff][rng.random_range(0..2)];
    bytes.extend((0..len).map(|_| {
        if rng.random_bool(zeros) {
            rare
        } else {
            rng.random()
        }
    }));
    bytes
}

/// How much was read, and the size of the last answer.
fn label(answers: &[u8]) -> String {
    let word = |at: usize| u32::from_le_bytes(answers[at..at + 4].try_into().expect("4 bytes"));
    let last = answers.len() - 16;
    let bytes = (word(last + 8) / 8).checked_ilog2();
    format!(
        "{bytes:?} bytes, {:?} bits",
        word(last).checked_ilog2().map(|it| it / 6)
    )
}
