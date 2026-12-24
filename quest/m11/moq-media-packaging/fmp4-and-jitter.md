# [M] Port the rest of moq-mux's fMP4 writer

## Goal

[`moq_mux_fmp4`](/rattle/moq_mux_fmp4) writes a whole CMAF stream as moq-mux does, and not only its fragments: the init segment, each track's scale and cadence, and the fragments of several tracks in moq-mux's order.

## Plan

- **Done:** [the fragments and parts of a track](/README.md#fragment-writer), and [the jitter buffer](/README.md#jitter-buffer).
- **Init segment:** port `Muxer::init` and `Export::build_init`. Prove that each box is as long as it says.
- **Scale and cadence:** port how both follow from a track's catalog (`catalog_timescale_video`, `catalog_timescale_audio` and `Export::cadence`), including what is refused.
- **Interleaving:** port what `Export::poll_next` decides, as steps without IO: which track is next, and the marks that end a frame or a group. The subscriptions stay in Rust. Prove that no frame is lost or written twice.
- Compare with `moq-mux` byte for byte on its fixtures and random input in `just parity moq_mux_fmp4`. Test the translation as for the fragments.
- Plant a box that is a byte too short, a scale from the wrong track and a frame that is skipped at a switch of tracks.

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
