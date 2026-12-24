//! moq-lite's messages, moq's frame cache, what moq-auth decides, and moq-mux's parsers, for other languages. rust2 writes
//! the bindings, with the names and docs that the Rattle sources have.
//!
//! Rattle proved the MIR of each crate. Their translation to Rust, and each binding, are only tested.
//!
//! `slab::StreamSlab` isn't here: rust2 gives other languages a copy of the `&mut [u8]` that its `tail` lends, so what they
//! write there would be lost.

#![forbid(unsafe_code)]

pub use moq_wire::{
    Anchor, Announce, AnnounceOk, AnnounceRequest, AuthError, AuthOk, AuthReply, Claim, Client,
    Compression, ControlType, DataType, Datagram, Datagrams, DatagramsInfo, DatagramsResponse,
    DatagramsUpdate, Draft,
    Edge, EncodeError, Fetch, Group, Groups, Identity, Interest, Kind, Largest, Listed, Message,
    NodeName, Offer, Order, PathRef, Policy, Position, Probe, ProbeLevel, Property, Range,
    RangeEdit, Read, ReadError, Refresh, Retune, Role, RouteHop, Server, SessionInfo, Setup,
    Subscribe, SubscribeDrop, SubscribeEnd, SubscribeOk, SubscribeOld, SubscribeResponse,
    SubscribeSkip, SubscribeStart, SubscribeUpdate, Track, TrackInfo, TrackKind, TrackProperties,
    Tracks, TracksEvent, Value, Version, read, write,
};
pub use slab::{Cache, Frame, GroupId, TrackId};

/// What a token, a key's scope and an auth server's grant allow, and for how long.
///
/// Signatures, JSON, HTTP and clocks stay in the language that calls this.
pub mod auth {
    pub use moq_auth::{
        Claims, Closed, Code, Due, Fields, Grant, Lease, Link, Permissions, Reason, Refused, Scope,
        cadence_seconds, check_detail, check_prefix, check_rate, check_root, check_signable,
        check_tier, check_token_id, expiry_seconds, from_seconds, not_before_seconds, parse_link,
        read_link, read_pattern, refused_root, write_pattern,
    };
}

/// Annex B and AV1 streams, fragmented MP4, and timestamps.
pub mod mux {
    pub use moq_mux_core::{
        Codec, Defaults, DurationError, FragmentError, Frame, NalError, ObuError, Offset, Range,
        Sei, ShiftError, Splitter, TemporalUnit, Timescale, Timestamp, Track, Units, annexb_units,
        fragment_frames, from_length_prefixed, is_av1c, is_config_record, prefixed_units, rbsp,
        sei_messages, sequence_header, to_length_prefixed,
    };
}
