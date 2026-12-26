//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote, and those of the real `kodecs-rtmp`, which
//! `just record` did.

const CASES: &str = include_str!("../../../rattle/kodecs_rtmp_wire/mir/cases.txt");

record::agree! { CASES, kodecs_rtmp_wire: amf0_cases handshake_cases chunks_cases serializer_cases; amf0 }

/// What `amf0_cases` answers has more than the original does: the value written again.
#[test]
fn amf0() {
    record::replay(CASES, "amf0", |bytes| {
        // FNV-1a, as in `parity/kodecs`.
        let said = kodecs_rtmp_wire::amf0(bytes);
        said.bytes().iter().fold(0xcbf2_9ce4_8422_2325, |hash, it| {
            (hash ^ u64::from(*it)).wrapping_mul(0x100_0000_01b3)
        })
    });
}
