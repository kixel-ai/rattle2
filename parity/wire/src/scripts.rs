//! What `rattle/moq_route` and `rattle/moq_track` are compared on.

use moq_net::open;

use crate::run::Script;

/// What the real crates of the route layer answer, and what the translation of the port does.
pub const ROUTES: [Script; 5] = [
    ("mesh", kixel_net::open::mesh::run, |it| {
        moq_route::mesh(it).bytes().to_vec()
    }),
    ("hub", kixel_net::open::hub::run, |it| {
        moq_route::hub(it).bytes().to_vec()
    }),
    ("drain", kixel_net::open::drain::run, |it| {
        moq_route::drain(it).bytes().to_vec()
    }),
    ("tree", kixel_net::open::tree::run, |it| {
        moq_route::tree(it).bytes().to_vec()
    }),
    ("moved", open::moved::run, |it| {
        moq_route::moved(it).bytes().to_vec()
    }),
];

/// The same for the track engine, whose scripts `parity/wire/moq-net` has for moq-net's cache and track.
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
