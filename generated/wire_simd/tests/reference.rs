//! Compares both translations of each function, on vectors and scalar, with the examples of the RFCs and with short Rust that
//! doesn't share anything with them.

use wire_simd::{Read, mask, read_varints, scalar_mask, scalar_read_varints};

type ReadVarints = fn(&[u8], &mut [u64]) -> Read;
type Mask = fn(&mut [u8], u32);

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

/// The values, and how many bytes they took.
fn reference(mut bytes: &[u8], room: usize) -> (Vec<u64>, usize) {
    let all = bytes.len();
    let mut values = Vec::new();
    while values.len() < room
        && let Some(first) = bytes.first()
        && let Some((varint, rest)) = bytes.split_at_checked(1 << (first >> 6))
    {
        let number = varint.iter().fold(0, |it, byte| it << 8 | u64::from(*byte));
        values.push(number & !(3 << (8 * varint.len() - 2)));
        bytes = rest;
    }
    (values, all - bytes.len())
}

#[track_caller]
fn check_read(bytes: &[u8], room: usize) {
    // In a block of its own, so that a sanitizer sees a read past the end.
    let bytes: Box<[u8]> = bytes.into();
    let (values, used) = reference(&bytes, room);
    for run in [read_varints as ReadVarints, scalar_read_varints] {
        let mut out = vec![7; room].into_boxed_slice();
        let read = run(&bytes, &mut out);
        assert_eq!(
            (&out[..read.count()], read.used()),
            (&values[..], used),
            "{bytes:x?}"
        );
    }
}

/// https://www.rfc-editor.org/rfc/rfc9000.html#name-sample-variable-length-inte
#[test]
fn the_examples_of_quic() {
    let bytes = [
        0xc2, 0x19, 0x7c, 0x5e, 0xff, 0x14, 0xe8, 0x8c, 0x9d, 0x7f, 0x3e, 0x7d, 0x7b, 0xbd, 0x25,
        0x40, 0x25,
    ];
    let mut values = [0; 6];
    let read = read_varints(&bytes, &mut values);
    assert_eq!((read.count(), read.used()), (5, bytes.len()));
    assert_eq!(
        values[..5],
        [151_288_809_941_952_652, 494_878_333, 15_293, 37, 37]
    );
}

#[test]
fn varints_of_every_mix() {
    let mut random = Random(1);
    for round in 0..if IS_SMOKE { 100 } else { 50_000 } {
        // From only short ones to none.
        let short = round % 9;
        let mut bytes = Vec::new();
        for _ in 0..random.below(60) {
            let first = random.next() as u8;
            let first = if random.below(8) < short {
                first & 63
            } else {
                first
            };
            bytes.push(first);
            bytes.extend((1..1 << (first >> 6)).map(|_| random.next() as u8));
        }
        // The last one may lack some bytes.
        bytes.truncate(bytes.len().saturating_sub(random.below(4) as usize));
        check_read(&bytes, random.below(64) as usize);
    }
}

/// https://www.rfc-editor.org/rfc/rfc6455.html#section-5.7
#[test]
fn the_example_of_web_sockets() {
    let mut bytes = *b"Hello";
    mask(&mut bytes, 0x37fa213d);
    assert_eq!(bytes, [0x7f, 0x9f, 0x4d, 0x51, 0x58]);
}

/// https://www.rfc-editor.org/rfc/rfc9001.html#name-server-initial, whose mask is 2ec0d8356a.
#[test]
fn the_packet_number_of_quic() {
    let mut number = [0x00, 0x01];
    mask(&mut number, 0xc0d8356a);
    assert_eq!(number, [0xc0, 0xd9]);
}

#[test]
fn masks_of_every_length() {
    let mut random = Random(2);
    for length in 0..if IS_SMOKE { 70 } else { 2000 } {
        let key = random.next() as u32;
        let bytes: Box<[u8]> = (0..length).map(|_| random.next() as u8).collect();
        let turns = key.to_be_bytes().into_iter().cycle();
        let expected: Vec<u8> = bytes
            .iter()
            .zip(turns)
            .map(|(byte, key)| byte ^ key)
            .collect();
        for run in [mask as Mask, scalar_mask] {
            let mut masked = bytes.clone();
            run(&mut masked, key);
            assert_eq!(masked[..], expected);
        }
    }
}
