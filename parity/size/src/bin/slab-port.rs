//! The translated slabs' store: a frame that comes in chunks, each read at once and all of it at the end.

use rattle_slab::{SliceRef, StreamSlab};

fn main() {
    parity_size::answer(|first, rest| {
        let mut store = StreamSlab::new(64 * 1024, 64);
        let mut frame: Option<SliceRef> = None;
        let mut out = Vec::new();
        for chunk in rest.chunks(usize::from(first) + 1) {
            match &mut frame {
                None => frame = Some(store.append(chunk)?),
                Some(frame) => {
                    store.extend(frame, chunk);
                }
            }
            let whole = frame.as_ref()?;
            let len = store.get(whole)?.len() as u32;
            let piece = store.slice(whole, len.saturating_sub(chunk.len() as u32), len)?;
            out.extend_from_slice(store.get(&piece)?);
            store.release(piece);
        }
        let frame = frame?;
        out.extend_from_slice(store.get(&frame)?);
        store.release(frame);
        Some(out)
    });
}
