# [L] Port and prove moq-hls's includes and recordings

## Goal

What is left of moq-hls's export is ported and proven, as [its playlists, parts and blocking reloads](/README.md#hls-playlists) are already. A request gets the renditions that it asks for, and a recording goes on when a track is replaced.

## Plan

- Build on [`hls_export`](/rattle/hls_export/src/rendition.rt), whose `Rendition` is one playlist, and on [`hls_rendition`](/rattle/hls_rendition/src/tracks.rt), which has its tracks. Put each part below in a single-owner crate of its own, of under 1,000 lines.
- **Includes and the driver**: `include` decides which renditions of other broadcasts a playlist has. `driver` polls tasks, so port only what it decides and leave the tasks in Rust. It is also what tells a rendition whether it is caught up, for `Rendition::follow_parts`, and how long the longest part target of a broadcast is.
- **Recordings across tracks**: `Rendition::next` reads only the track that is read now. Let a recording go on through each track after it, and let Rust call it. `mir2rs` refuses an enum that has a reference, so give back a row's place instead. `Tracks` lets go of a track once the playlist has no row of it, so keep those that a recording still reads, and tell Rust which sources it no longer needs, so that it can drop their subscriptions.
- Take the `klaw` model of `driver` as statements to prove for any length.
- **The open segment**: [`Opens`](/rattle/hls_grid/lemmas/Opens.antt) proves of the grid that what is listed after a segment was open has the groups that it had. Prove the same of the row in the playlist, which a track makes of that slot, or of the first groups of it if another track took over. `Lister::gather` only says that its rows are in order and what they count, not which slot each is of, so start there.
- `just hls-export-tests` says why the port leaves a playlist before its end. Keep it at 0 differences. Test the translation in debug, release, ASan and Miri. Random scripts cost most of the time, as moq-hls starts anew for each: see how many a new kind needs.

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
