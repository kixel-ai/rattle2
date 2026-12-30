//! The translated `moq_wire`, with all that safe Rust can call but the interpreter's cases, and `read` and `write`, which `just snek-ffi-javascript-measure` calls.

fn main() {
    parity_size::answer(|first, rest| {
        let trace = match first {
            0 | 1 => {
                let [version, kind, rest @ ..] = rest else {
                    return None;
                };
                let decoded = match first {
                    0 => moq_wire::lite(version % 7 + 1, kind % 33, rest),
                    _ => moq_wire::ietf(18 + version % 3 * 2, kind % 27, rest),
                }?;
                return decoded.written().map(<[u8]>::to_vec);
            }
            2 => moq_wire::clock(rest),
            3 => moq_wire::ledger(rest),
            4 => moq_wire::paths(rest),
            5 => moq_wire::times(rest),
            6 => moq_wire::codes(rest),
            7 => moq_wire::objects(rest),
            8 => moq_wire::options(rest),
            9 => moq_wire::ranges(rest),
            10 => moq_wire::requests(rest),
            11 => moq_wire::adverts(rest),
            12 => moq_wire::sessions(rest),
            _ => moq_wire::announces(7, rest)?,
        };
        Some(trace.bytes().to_vec())
    });
}
