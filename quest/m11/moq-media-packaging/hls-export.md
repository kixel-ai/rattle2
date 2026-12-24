# [L] Port and prove what moq-hls's renditions share

## Goal

A viewer sees one stream when a publisher replaces a track, restarts, or changes its picture's size. Segments keep their numbers, a discontinuity counts the same for the old rendition and the new one, and each part of low-latency HLS belongs to one segment. All of that is proven, as [one rendition](/README.md#hls-playlists) is already.

## Plan

- Build on [`hls_export`](/rattle/hls_export/src/rendition.rt), whose `Rendition` has the grid, the window and the texts of one track. Put each part below in a single-owner crate of its own, of under 1,000 lines.
- **Handover**: what a replacement takes over (`Claim`, `Lineage` and `inherited` in `segments` and `rendition`), and how a segment ends where the picture's size changes. Prove that no group is in both, and that no number changes.
- **Restarts**: `renditions` counts discontinuities for each name. Prove that a count never goes down while its name lives, and rises after a break.
- **Parts**: the index of `rendition/index` and `rendition/parts`, the parts of the open segment, and a blocking reload. Prove that each part belongs to one segment, and that a playlist only lists parts that are there. `hls_playlist` writes them already.
- **Includes and the driver**: `include` decides which renditions of other broadcasts a playlist has. `driver` polls tasks, so port only what it decides and leave the tasks in Rust.
- Take the `klaw` models of `renditions` and `driver`, and the search over parts in that of `segments`, as statements to prove for any length.
- Let Rust call `Rendition::next`, which recordings read. `mir2rs` refuses an enum that has a reference, so give back a row's place instead.
- `just hls-export-tests` says why the port stops following a rendition. It should stop for none of these reasons in the end. Test the translation in debug, release, ASan and Miri.

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
