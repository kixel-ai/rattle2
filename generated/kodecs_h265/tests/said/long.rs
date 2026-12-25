//! Slices whose headers are as long as a test wants, to end near where the parser cuts what it unescapes.

/// The parser first unescapes so many bytes of a slice, and then twice as many each time.
pub const PREFIX: usize = 256;

#[derive(Default)]
struct Bits {
    bytes: Vec<u8>,
    count: usize,
}

impl Bits {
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

    fn codes(&mut self, values: &[u32]) {
        for value in values {
            let length = (value + 1).ilog2();
            self.bits(length, 0);
            self.bits(length + 1, value + 1);
        }
    }
}

/// With an escape wherever one belongs.
pub fn escape(bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut zeros = 0;
    for byte in bytes {
        if zeros == 2 && *byte <= 3 {
            out.push(3);
            zeros = 0;
        }
        out.push(*byte);
        zeros = if *byte == 0 { zeros + 1 } else { 0 };
    }
    out
}

/// An SPS of 128 by 256 blocks and a PPS, each with its start code. Slices then have entry points and an extension.
pub fn sets() -> Vec<u8> {
    let mut sps = Bits::default();
    sps.bits(8, 1);
    for _ in 0..11 {
        sps.bits(8, 0);
    }
    sps.bits(8, 186);
    sps.codes(&[0, 0, 4096, 8192]);
    sps.bits(1, 0);
    sps.codes(&[0, 0, 0]);
    sps.bits(1, 0);
    sps.codes(&[5, 0, 0, 0, 2, 0, 0, 0, 0]);
    sps.bits(4, 0);
    sps.codes(&[0]);
    sps.bits(5, 0);
    sps.bits(1, 1);

    let mut pps = Bits::default();
    pps.codes(&[0, 0]);
    pps.bits(7, 0);
    pps.codes(&[0, 0, 0]);
    pps.bits(3, 0);
    pps.codes(&[0, 0]);
    // No tiles, but `entropy_coding_sync_enabled_flag`.
    pps.bits(6, 1);
    pps.bits(4, 0);
    pps.codes(&[0]);
    // `slice_segment_header_extension_present_flag`, and no extension of its own.
    pps.bits(2, 0b10);
    pps.bits(1, 1);

    let sets = [(33, sps), (34, pps)];
    let unit =
        |(kind, bits): &(u8, Bits)| [&[0, 0, 1, kind << 1, 1][..], &escape(&bits.bytes)].concat();
    sets.iter().flat_map(unit).collect()
}

/// The payload of an IDR slice up to its data, without escapes, and where the bits start that align it.
pub fn header(entry_points: &[u32], extension: &[u8]) -> (Vec<u8>, usize) {
    let mut bits = Bits::default();
    bits.bits(2, 0b10);
    // The PPS, an I slice, and the same quality.
    bits.codes(&[0, 2, 0]);
    bits.codes(&[entry_points.len() as u32]);
    if !entry_points.is_empty() {
        bits.codes(&[31]);
        entry_points.iter().for_each(|it| bits.bits(32, *it));
    }
    bits.codes(&[extension.len() as u32]);
    extension.iter().for_each(|it| bits.bits(8, (*it).into()));
    let align = bits.count;
    bits.bits(1, 1);
    (bits.bytes, align)
}

/// A header of exactly `length` bytes, none of which needs an escape. Its last 100 or more are an extension of `0xff`.
pub fn header_of(length: usize) -> (Vec<u8>, usize) {
    // An extension has 256 bytes at most, and entry points take the rest.
    let entries = vec![u32::MAX; length.saturating_sub(200) / 4];
    // The extension's length takes up to 17 bits, where none takes 1.
    let left = length - header(&entries, &[]).0.len();
    (left - 2..=left)
        .map(|it| header(&entries, &vec![0xff; it]))
        .find(|it| it.0.len() == length)
        .expect("a length")
}
