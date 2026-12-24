//! What `rattle/moq_track` is compared on.

use moq_net::open;

use crate::run::Script;

/// What moq-net's track engine answers, whose scripts `parity/wire/moq-net` has, and what the translation of the port does.
pub const TRACK: [Script; 8] = [
    ("cache", open::cached::trace, moq_track::cache_trace),
    ("late", open::late::trace, moq_track::late_trace),
    ("ahead", open::ahead::trace, moq_track::ahead_trace),
    ("moves", open::moves::trace, moq_track::moves_trace),
    ("heads", open::heads::trace, moq_track::heads_trace),
    ("asked", open::asked::trace, moq_track::asked_trace),
    ("wanted", open::wanted::trace, moq_track::wanted_trace),
    (
        "datagrams",
        open::datagrams::trace,
        moq_track::datagram_trace,
    ),
];
