//! moq's frame storage with `unsafe`, with what `slab-port` does.

#[path = "../../../../slab/benches/moq/mod.rs"]
mod moq;

use moq::Frame;

fn main() {
    parity_size::answer(|first, rest| {
        let mut frame = moq::Unsafe::new(rest.len());
        let mut at = 0;
        let mut out = Vec::new();
        for chunk in rest.chunks(usize::from(first) + 1) {
            frame.append(at, chunk, rest.len());
            at += chunk.len();
            out.extend_from_slice(&frame.slice(at - chunk.len()..at, at));
        }
        out.extend_from_slice(&frame.seal(rest.len()));
        Some(out)
    });
}
