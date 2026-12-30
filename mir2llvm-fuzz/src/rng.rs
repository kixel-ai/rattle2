//! Numbers that depend only on a seed, so that a seed is all that a failure needs to run again.

/// SplitMix64, whose every seed is as good as any other.
#[derive(Clone, Debug)]
pub struct Rng(u64);

/// A number that looks random, and is always the same for this one.
pub fn mix(value: u64) -> u64 {
    let mut z = value.wrapping_add(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// The same for a name. A variable's first value comes from this, so it stays the same whatever else a reduction removes.
pub fn mix_name(seed: u64, name: &str) -> u64 {
    name.bytes()
        .fold(mix(seed), |all, it| mix(all ^ u64::from(it)))
}

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(mix(seed))
    }

    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        mix(self.0)
    }

    /// Less than this many, which isn't 0.
    pub fn below(&mut self, count: usize) -> usize {
        (self.next() % count as u64) as usize
    }

    /// From the first to the last of them.
    pub fn within(&mut self, first: usize, last: usize) -> usize {
        first + self.below(last - first + 1)
    }

    /// True once in this many times.
    pub fn one_in(&mut self, count: usize) -> bool {
        self.below(count) == 0
    }

    pub fn pick<T: Copy>(&mut self, from: &[T]) -> T {
        from[self.below(from.len())]
    }

    /// A number of this many bits, mostly one at which something changes.
    pub fn edge(&mut self, bits: u32) -> u128 {
        let all = u128::MAX >> (128 - bits);
        let top = 1u128 << (bits - 1);
        let any = u128::from(self.next()) << 64 | u128::from(self.next());
        let it = match self.below(10) {
            0 => 0,
            1 => 1,
            2 => all,
            3 => top,
            4 => top - 1,
            5 => top + 1,
            6 => 1 << self.below(bits as usize),
            7 => u128::from(self.next() % 256),
            _ => any,
        };
        it & all
    }
}
