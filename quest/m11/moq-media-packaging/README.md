# Media packaging and streaming cores

## Goal

What MoQ decides when it packages media is proven never to panic or lose a frame without saying so: catalogs, writing fragmented MP4, the jitter buffer, and the playlists of HLS and DASH.

## Plan

- Each part is its own quest. Only those of the fMP4 writer share code. All build on [`moq_mux_core`](/README.md#media-parsers).
- HTTP, `serde` and storage stay in thin Rust.
