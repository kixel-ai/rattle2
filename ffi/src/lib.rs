//! moq-lite's messages and moq's frame cache for other languages. rust2 writes the bindings.
//!
//! Rattle proved the MIR of both crates. Their translation to Rust, and each binding, are only tested.
//!
//! `slab::StreamSlab` isn't here: rust2 gives other languages a copy of the `&mut [u8]` that its `tail` lends, so what they
//! write there would be lost.

#![forbid(unsafe_code)]

pub use moq_wire::{
    AuthError, Datagram, Group, Kind, Message, Probe, Read, ReadError, Version, WriteError, read,
    write,
};
pub use slab::{Cache, Frame, GroupId, TrackId};
