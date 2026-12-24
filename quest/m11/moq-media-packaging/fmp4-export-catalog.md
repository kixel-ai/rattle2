# [M] Follow a changing catalog in the fMP4 writer

## Goal

[`moq_mux_fmp4`](/rattle/moq_mux_fmp4) decides all that `moq-mux`'s `Export` decides while a broadcast runs: which tracks it reads, which of them goes on as another, and when it has to give up. It takes the init segment of any CMAF packager that `moq-mux` takes.

Not in scope: the subscriptions, and where a new one starts in its track (`ExportSource`), which stay in Rust.

## Plan

- **Port** from [`export.rs`](https://github.com/moq-dev/moq/blob/2e5af74809cea837435169bdcf2351b4b88d3d07/rs/moq-mux/src/container/fmp4/export.rs) as steps beside `mux_order`: a catalog, a track that ended or failed, or a time goes in, and what to subscribe, drop or resume comes out.
  - **The catalog** (`update_catalog`): before the init segment is written, a track that leaves is dropped with its fragments, and one that moved starts over. After that, the set of tracks is fixed. One that leaves writes out what was read, and goes on under its old number when it returns or moves.
  - **A track that fails** (`survive`, `settle_spares`) ends alone while another one still reads, and a new one of its kind takes its place. A new track that can't is an error.
  - **A new description** (`describe`, `reconfigure`), from the catalog or a keyframe, has to have the sample entry that was declared. Only AAC's bitrates, the display aspect, and an Opus head that had to be guessed may differ.
  - **The init segment's limit** of 30 seconds (`INIT_WAIT`), from the first frame that any track read, as a time that the caller passes.
- **Any packager's init segment:** an MSF catalog can carry one that `moq-mux` didn't write, so full parity needs them. `moq-mux` only uses `ftyp`, the one `trak` and its `trex`. So `mux_carry` skips what `moq-mux` drops, such as `free`, `pssh` and `udta` in `moov`, writes the usual `trex` where there is no `mvex`, and reads sizes of 64 bits. What `moq-mux` refuses, and any other box that it would change, stays refused.
- **Move the pin** to a commit with [moq#13291](https://github.com/moq-dev/moq/pull/13291), which writes the display aspect as `pasp`, and port that.
- **Prove**, besides `#![never_panics]` and `#![total]`:
  - A track's number is never given to another track, and each fragment after the init segment has a number that this declared. `moq-mux`'s own mode for late tracks (`with_late_tracks`) is the one exception.
  - What a declared track has read is written before it is put aside, and `mux_order` still loses no frame and writes none twice.
  - A track is replaced only by one of its kind, only after it failed or left, and by one at a time.
  - The time limit is set once, and never moves.
- **Compare** with `moq-mux` in `just mux`: random catalogs that change, tracks that fail, return and move, and init segments with these boxes added, left out and in 64 bits. Add real ones that other packagers wrote. Test the translation as for the fragments.
- **Plant** a returning track with a changed sample entry, a number that is given twice, and a replacement of the other kind.

## Required

- [The rest of the fMP4 writer](/quest/m11/moq-media-packaging/fmp4-and-jitter.md) - has `mux_order`, `mux_init` and `mux_carry`

## Related

- [Sizes from codec records](/quest/m11/moq-media-packaging/codec-dimensions.md) - finishes [the issue](https://github.com/kixel-ai/rattle2/issues/190) that this starts

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
