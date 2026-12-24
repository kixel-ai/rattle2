# [M] Follow a changing catalog in the fMP4 writer

## Goal

[`moq_mux_fmp4`](/rattle/moq_mux_fmp4) decides all that `moq-mux`'s `Export` decides while a broadcast runs: which tracks it reads, which of them goes on as another, and when it has to give up.

Not in scope: the subscriptions, and where a new one starts in its track (`ExportSource`), which stay in Rust.

## Plan

- **Port** from [`export.rs`](https://github.com/moq-dev/moq/blob/ed17f7d78b3229b9f5ecf359b1d1b74a91225427/rs/moq-mux/src/container/fmp4/export.rs) as steps beside `mux_order`: a catalog, a track that ended or failed, or a time goes in, and what to subscribe, drop or resume comes out.
  - **The catalog** (`update_catalog`): before the init segment is written, a track that leaves is dropped with its fragments, and one that moved starts over. After that, the set of tracks is fixed. One that leaves writes out what was read, and goes on under its old number when it returns or moves.
  - **A track that fails** (`survive`, `settle_spares`) ends alone while another one still reads, and a new one of its kind takes its place. A new track that can't is an error.
  - **A new description** (`describe`, `reconfigure`), from the catalog or a keyframe, has to have the sample entry that was declared. Only AAC's bitrates, the display aspect, and an Opus head that had to be guessed may differ.
  - **The init segment's limit** of 30 seconds (`INIT_WAIT`), from the first frame that any track read, as a time that the caller passes.
- **Shape:** a crate beside `mux_order` that owns its `Order`, with a linear handle for each subscription, so that a lost one doesn't compile. `mir2rs` refuses public linear types, so `moq_mux_fmp4` wraps them in plain ones, as [`hls`](/rattle/hls/src/export.rt) does. Mind these:
  - `mux_order` needs tracks that are removed, rejoin and change their codec. It breaks ties by a track's place in the list, and `Export` by its name.
  - `mux_timing` has to keep a clock's shift when a track loses and regains its reorder depth, and to tell whether the clock was flushed before its first slot was known (`forced`): then `Export` resumes past the group.
  - `reconfigure` compares sample entries without `pasp`, `btrt` and AAC's bitrates, which `mux_carry` can do on the bytes of a `Track`.
- **Compare** with `moq-mux` in `just parity moq_mux_fmp4`, before the proofs: random catalogs that change, and tracks that fail, return and move. Run the real `Export` on scripted catalogs and tracks (`parity/mux/patch.sh`), and compare the state of each track after each step too. Test the translation as for the fragments.
- **Prove**, besides `#![never_panics]` and `#![total]`:
  - No two declared tracks share a number, and a number only goes on to another track by the rule for replacements below. Each fragment after the init segment has a number that this declared. `moq-mux`'s own mode for late tracks (`with_late_tracks`) is the one exception.
  - What a declared track has read is written before it is put aside, and `mux_order` still loses no frame and writes none twice.
  - A track is replaced only by one of its kind, only after it failed or left, and by one at a time.
  - The time limit is set once, and never moves.
- **Plant** a returning track with a changed sample entry, a number that is given twice, and a replacement of the other kind.

## Related

- [Describe a video by its own bytes](/quest/m11/moq-media-packaging/codec-records.md) - finishes [the issue](https://github.com/kixel-ai/rattle2/issues/190) that this starts

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
