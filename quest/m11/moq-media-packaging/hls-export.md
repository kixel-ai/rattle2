# [L] Port and prove moq-hls's parts, includes and recordings

## Goal

What is left of moq-hls's export is ported and proven, as [its playlists across replaced tracks and restarts](/README.md#hls-playlists) are already. Each part of low-latency HLS belongs to one segment, a request gets the renditions that it asks for, and a recording goes on when a track is replaced.

## Plan

- Build on [`hls_export`](/rattle/hls_export/src/rendition.rt), whose `Rendition` is one playlist, and on [`hls_rendition`](/rattle/hls_rendition/src/tracks.rt), which has its tracks. Put each part below in a single-owner crate of its own, of under 1,000 lines.
- **Parts**: the index of `rendition/index` and `rendition/parts`, the parts of the open segment, and a blocking reload. Prove that each part belongs to one segment, and that a playlist only lists parts that are there. `hls_playlist` writes them already.
- **Includes and the driver**: `include` decides which renditions of other broadcasts a playlist has. `driver` polls tasks, so port only what it decides and leave the tasks in Rust.
- **Recordings across tracks**: `Rendition::next` reads only the track that is read now. Let a recording go on through each track after it, and let Rust call it. `mir2rs` refuses an enum that has a reference, so give back a row's place instead. `Tracks` lets go of a track once the playlist has no row of it, so keep those that a recording still reads, and tell Rust which sources it no longer needs, so that it can drop their subscriptions.
- Take the `klaw` model of `driver`, and the search over parts in that of `segments`, as statements to prove for any length.
- `just hls-export-tests` says why the port leaves a playlist before its end. Turn on moq-hls's parts there and keep it at 0 differences. Test the translation in debug, release, ASan and Miri.

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
