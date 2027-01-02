//! One Swole case per codec and direction. Setup is outside the sample.
use ruzstd::{
    decoding::StreamingDecoder,
    encoding::{CompressionLevel, compress_to_vec},
};
use std::{env, fs, io::Read};
use swole::bench;

struct Input {
    frame: Vec<u8>,
    plain: Vec<u8>,
    result: Vec<u8>,
}

fn input() -> Input {
    let (frame, size) = match (
        env::var_os("SNEK_ZSTD_FRAME"),
        env::var_os("SNEK_ZSTD_SIZE"),
        env::var_os("SNEK_ZSTD_PACKAGE"),
    ) {
        (None, None, Some(file)) => {
            // Match the .rpkg.zst writer in snek/src/mir.rs for the pinned CLI package.
            let plain = fs::read(file).unwrap();
            (zstd::encode_all(plain.as_slice(), 3).unwrap(), plain.len())
        }
        (Some(file), Some(n), None) => (
            fs::read(file).unwrap(),
            n.into_string().unwrap().parse::<usize>().unwrap(),
        ),
        (None, None, None) => {
            // Small self-contained smoke input for cargo test --all-targets.
            let bytes = include_bytes!("../../../rattle/snek_zstd/mir/cases.txt");
            (zstd::encode_all(&bytes[..], 3).unwrap(), bytes.len())
        }
        _ => panic!("set SNEK_ZSTD_PACKAGE or both SNEK_ZSTD_FRAME and SNEK_ZSTD_SIZE"),
    };
    let mut plain = vec![0; size];
    let mut c = zstd::Decoder::new(frame.as_slice()).unwrap();
    c.read_exact(&mut plain).unwrap();
    assert_eq!(c.read(&mut [0]).unwrap(), 0);
    drop(c);
    Input {
        frame,
        plain,
        result: Vec::new(),
    }
}

fn decoded(data: &mut Input) {
    assert!(
        data.result == data.plain,
        "decoded bytes differ from libzstd"
    );
    data.result = Vec::new();
}

fn encoded(data: &mut Input) {
    let mut c = zstd::Decoder::new(data.result.as_slice()).unwrap();
    let mut buf = vec![0; 1 << 20];
    for chunk in data.plain.chunks(buf.len()) {
        c.read_exact(&mut buf[..chunk.len()]).unwrap();
        assert!(
            chunk == &buf[..chunk.len()],
            "libzstd decoded different bytes"
        );
    }
    assert_eq!(c.read(&mut [0]).unwrap(), 0);
    drop(c);
    eprintln!("compressed bytes {}", data.result.len());
    data.result = Vec::new();
}

#[bench(setup = input, after = decoded)]
fn rattle_decode(data: &mut Input) {
    let n = data.plain.len();
    data.result = vec![0; n];
    assert_eq!(
        snek_zstd::decode(&data.frame, &mut data.result, n).unwrap(),
        n
    );
}

#[bench(setup = input, after = decoded)]
fn c_decode(data: &mut Input) {
    data.result = vec![0; data.plain.len()];
    let mut reader = zstd::Decoder::new(data.frame.as_slice()).unwrap();
    reader.read_exact(&mut data.result).unwrap();
    assert_eq!(reader.read(&mut [0]).unwrap(), 0);
}

#[bench(setup = input, after = decoded)]
fn rust_decode(data: &mut Input) {
    data.result = vec![0; data.plain.len()];
    let mut reader = StreamingDecoder::new(data.frame.as_slice()).unwrap();
    reader.read_exact(&mut data.result).unwrap();
    assert_eq!(reader.read(&mut [0]).unwrap(), 0);
}

#[bench(setup = input, after = encoded)]
fn rattle_encode(data: &mut Input) {
    let n = data.plain.len();
    data.result = vec![0; snek_zstd::encode_bound(n).unwrap()];
    let mut scratch = vec![0; snek_zstd::encode_scratch_size(n, 3).unwrap()];
    let count = snek_zstd::encode(&data.plain, &mut data.result, &mut scratch, 3).unwrap();
    data.result.truncate(count);
}

#[bench(setup = input, after = encoded)]
fn c_encode(data: &mut Input) {
    data.result = zstd::encode_all(data.plain.as_slice(), 3).unwrap();
}

#[bench(setup = input, after = encoded)]
fn rust_encode(data: &mut Input) {
    data.result = compress_to_vec(data.plain.as_slice(), CompressionLevel::Fastest);
}

fn main() {
    swole::main();
}
