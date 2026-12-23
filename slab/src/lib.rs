//! Frames in slabs, for one owner, on a store that Rattle proved. There is no lock, no atomic and no reference count: a
//! [`SliceRef`] is 12 bytes, and whoever has the [`StreamSlab`] or the [`Cache`] by `&mut` drives it.
//!
//! ```
//! use rattle_slab::StreamSlab;
//!
//! let mut store = StreamSlab::new(64 * 1024, 16);
//! let mut frame = store.append(b"hello").expect("room");
//! let reader = store.slice(&frame, 0, 5).expect("5 bytes");
//! assert_eq!(store.extend(&mut frame, b" world"), 6);
//! assert_eq!(store.get(&reader), Some(&b"hello"[..]));
//! assert_eq!(store.get(&frame), Some(&b"hello world"[..]));
//! store.release(reader);
//! store.release(frame);
//! ```
//!
//! Rattle proved the MIR of both types. This crate, and the translation of that MIR to Rust, are only tested. A
//! `SliceRef` is only for the store that made it: with another one, no call has undefined behavior, but it may answer
//! with other bytes or release another reader's slab. One that is dropped without `release` keeps its slab from being
//! used again until the store is dropped.

#![forbid(unsafe_code)]
#![deny(
    clippy::arithmetic_side_effects,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::unwrap_used
)]

use bytes::Bytes;
pub use slab::{Cache, Frame, GroupId, SliceRef, StreamSlab, TrackId};

/// Copies a piece out, for a caller that needs an owner. Only here do the slabs meet `Bytes`.
pub fn piece_bytes(store: &StreamSlab, piece: &SliceRef) -> Option<Bytes> {
    store.get(piece).map(Bytes::copy_from_slice)
}

/// Copies a frame of a cached group out, all its chunks in one. `None` until the frame is finished.
pub fn frame_bytes(cache: &Cache, group: GroupId, index: u32) -> Option<Bytes> {
    let frame = cache
        .frame(group, index)
        .filter(|frame| frame.is_finished())?;
    let mut chunks = frame.first()..frame.end();
    if chunks.len() == 1 {
        return cache
            .chunk(group, chunks.next()?)
            .map(Bytes::copy_from_slice);
    }
    let mut all = Vec::new();
    for chunk in chunks {
        all.extend_from_slice(cache.chunk(group, chunk)?);
    }
    Some(all.into())
}
