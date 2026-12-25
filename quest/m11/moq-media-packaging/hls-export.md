# [L] Port and prove moq-hls's includes and driver

## Goal

What is left of moq-hls's export is ported and proven, as [its playlists, parts, blocking reloads and recordings](/README.md#hls-playlists) are already. A server can answer each request with it that moq-hls answers, but for HTTP, storage, tasks and timers.

## Plan

- Build on [`hls_export`](/rattle/hls_export/src/rendition.rt), whose `Rendition` is one playlist. Put each part below in a single-owner crate of its own, of under 1,000 lines.
- **What a server asks for** is the list in [the README](/README.md#hls-playlists) of what our crates can't answer yet. Go through it first: some of it takes a function and no crate, such as the `EXT-X-RENDITION-REPORT` lines, `_HLS_msn`, `_HLS_part` and `_HLS_skip` in a query, and whether a segment may still come.
- **Includes**: `include` decides which renditions of other broadcasts a playlist has, and follows each broadcast as it goes offline and comes back as another. `include/settling` counts the pending, offline and listable ones, so that a request for a master playlist needn't look at each. Both are state that changes by events, so port them as steps.
- **The driver** polls tasks, so port only what it decides and leave the tasks in Rust. That is the order of its two lanes and when it is done. Take the `klaw` model of it (`driver/model.rs`) as statements to prove for any number of renditions and steps:
  - `LeadsFirst`: in each pass, every catalog watcher is polled before any media watcher.
  - `RetireBeforeRead`: if a catalog and a group that follows it are both there, the catalog retires the old rendition before that reads the group.
  - `CursorKeepsMediaFlowing`: it isn't done while a recording holds a rendition whose media goes on.
  - `Drains`: once each owner is gone, it is done, if each woken task is polled at some point.
- The driver also tells a rendition whether it is caught up, for `Rendition::follow_parts`, and the longest part target of a broadcast.
- **The open segment**: [`Opens`](/rattle/hls_grid/lemmas/Opens.antt) proves of the grid that what is listed after a segment was open has the groups that it had. Prove the same of the row in the playlist, which a track makes of that slot, or of the first groups of it if another track took over. `Lister::gather` only says that its rows are in order and what they count, not which slot each is of. It has to say so first, and then `Lister::list`, the seven calls of `Track`, those of `Tracks` and those of `Rendition` have to hand that on, each as a clause of its own.
- **After the end**: random scripts say that a playlist with `EXT-X-ENDLIST` gets no more rows. To prove it, each call of `Tracks` has to say that it keeps the rows once `phase_of` isn't `Live`.
- `just hls-export-tests` says why the port leaves a playlist before its end. Keep it at 0 differences. Test the translation in debug, release, ASan and Miri. Random scripts cost most of the time, as moq-hls starts anew for each: extend `replace` or `low_latency` if you can, as that costs nothing more, and see that the scripts reach what is new.

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
