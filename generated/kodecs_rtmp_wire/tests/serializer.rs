use kodecs_rtmp_wire::{Encoder, Outgoing};

fn packet(encoder: &mut Encoder, timestamp: u32, kind: u8, data: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    assert!(encoder.encode(Outgoing::new(timestamp, kind, 1, data), false, &mut out));
    out
}

#[test]
fn backward_timestamps_use_absolute_time() {
    for (timestamp, data, time) in [(967, [0x27, 1], [0, 3, 199]), (0, [0x17, 0], [0, 0, 0])] {
        let mut encoder = Encoder::new();
        packet(&mut encoder, 1000, 9, &[0x27, 1]);
        let out = packet(&mut encoder, timestamp, 9, &data);
        assert_eq!(
            out,
            [
                4, time[0], time[1], time[2], 0, 0, 2, 9, 1, 0, 0, 0, data[0], data[1]
            ]
        );
    }
}

#[test]
fn a_half_cycle_requires_an_extended_absolute_timestamp() {
    let mut encoder = Encoder::new();
    packet(&mut encoder, 1, 9, &[1]);
    assert_eq!(
        packet(&mut encoder, 0x8000_0001, 9, &[2]),
        [4, 255, 255, 255, 0, 0, 1, 9, 1, 0, 0, 0, 128, 0, 0, 1, 2]
    );
}

#[test]
fn the_first_nonzero_delta_is_explicit_per_chunk_stream() {
    let mut encoder = Encoder::new();
    assert_eq!(packet(&mut encoder, 20, 18, &[1])[0], 0x03);
    // A zero delta on a different stream can use Type 3 immediately.
    assert_eq!(packet(&mut encoder, 0, 9, &[1])[0], 0x04);
    assert_eq!(packet(&mut encoder, 0, 9, &[2]), [0xc4, 2]);
    assert_eq!(packet(&mut encoder, 40, 18, &[2]), [0x83, 0, 0, 20, 2]);
    assert_eq!(packet(&mut encoder, 60, 18, &[3]), [0xc3, 3]);
}
