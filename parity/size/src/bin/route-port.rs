//! The translated `moq_route`, with all that safe Rust can call but the interpreter's cases.

fn main() {
    parity_size::answer(|first, rest| {
        let trace = match first {
            0 => moq_route::mesh(rest),
            1 => moq_route::hub(rest),
            2 => moq_route::drain(rest),
            3 => moq_route::tree(rest),
            _ => moq_route::moved(rest),
        };
        Some(trace.bytes().to_vec())
    });
}
