//! Compares the translation with short Rust that doesn't share anything with it, and with what the ports that it might replace give.

use rbsp::find;

/// Whether to take few inputs, as Miri does and a build without optimizations. `snek test` sets the variable.
const IS_SMOKE: bool = cfg!(miri) || option_env!("SNEK_SMOKE").is_some();

/// SplitMix64.
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut it = self.0;
        it = (it ^ (it >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        it = (it ^ (it >> 27)).wrapping_mul(0x94d049bb133111eb);
        it ^ (it >> 31)
    }

    fn below(&mut self, end: u64) -> u64 {
        self.next() % end
    }
}

#[test]
fn start_codes_of_every_place() {
    let mut random = Random(1);
    for round in 0..if IS_SMOKE { 200 } else { 100_000 } {
        // From only 0 and 1, where codes are common, to bytes where they are rare.
        let kinds = [2, 3, 8, 256][round % 4];
        // In a block of its own, so that a sanitizer sees a read past the end.
        let bytes: Box<[u8]> = (0..random.below(200))
            .map(|_| random.below(kinds) as u8)
            .collect();
        let expected = bytes.windows(3).position(|it| it == [0, 0, 1]);
        assert_eq!(find(&bytes), expected, "{bytes:x?}");
        assert_eq!(memchr::memmem::find(&bytes, &[0, 0, 1]), expected);
    }
}
