# [L] Port and prove moq-hls's driver, and finish its playlists' proofs

## Goal

What moq-hls's driver decides is ported and proven, as [its playlists, parts, blocking reloads, recordings, requests and includes](/README.md#hls-playlists) are already. Two claims about playlists that are only tested today are proven too: the segment that isn't complete is listed with the groups that it had, and a playlist that has `EXT-X-ENDLIST` gets no more segments.

## Plan

- **Decided:** `quest advise` ruled `split` in https://github.com/kixel-ai/rattle2/pull/275. What a server asks and the includes landed there. The driver, the open segment and what comes after the end stay here, as none was half done and the driver is a crate of its own.
- Build on [`hls_export`](/rattle/hls_export/src/rendition.rt), whose `Rendition` is one playlist, `Offers` all of a broadcast and [`Includes`](/rattle/hls_include/src/lib.rt) those of others. Give the driver a crate of its own as `Includes` has: `hls_export` can export its functions by name without wrappers.
- **The driver** polls tasks, so port only what it decides and leave the tasks in Rust. That is the order of its two lanes and when it is done. Take the `klaw` model of it (`driver/model.rs`) as statements to prove for any number of renditions and steps:
  - `LeadsFirst`: in each pass, every catalog watcher is polled before any media watcher.
  - `RetireBeforeRead`: if a catalog and a group that follows it are both there, the catalog retires the old rendition before that reads the group. Where the group came before its catalog, the port holds it if the picture's size changed, until `replace` or the next group.
  - `CursorKeepsMediaFlowing`: it isn't done while a recording holds a rendition whose media goes on.
  - `Drains`: once each owner is gone, it is done, if each woken task is polled at some point.
- The includes' catalog watchers are in the first lane too, and their followers in the second. A rendition of an include then starts and ends as any other. `Includes` only hears of events, so no order of its calls is wrong, but an old follower must not speak for the include that has its name now. The tests give each start of one a number for that, which the driver could own.
- The driver also tells a rendition whether it is caught up, for `Rendition::follow_parts`.
- moq-hls ends a playlist whose track is in another broadcast when something asks for it after that broadcast closed, and not in a task (`Media::poll_sync`). The port has `Rendition::finish` for it, but if the track had groups by then, the tests leave the playlist there. Find out what the last segment is in each order, and compare that too.
- **The open segment**: [`Opens`](/rattle/hls_grid/lemmas/Opens.antt) proves of the grid that what is listed after a segment was open has the groups that it had. Prove the same of the row in the playlist, which a track makes of that slot, or of the first groups of it if another track took over. `Lister::gather` only says that its rows are in order and what they count, not which slot each is of. It has to say so first, and then `Lister::list`, the seven calls of `Track`, those of `Tracks` and those of `Rendition` have to hand that on, each as a clause of its own. `fetch` then finds the open segment and its row by the same URL, which its spec, `FetchesNamed`, can say.
- **After the end**: random scripts say that a playlist with `EXT-X-ENDLIST` gets no more rows. To prove it, each call of `Tracks` has to say that it keeps the rows once `phase_of` isn't `Live`. `IsStanding` and `Awaits` in the specs already speak of that phase: a request only waits while it is `Live`.
- `just hls-export-tests` says why the port leaves a playlist before its end. Keep it at 0 differences. Test the translation in debug, release, ASan, armv7 and Miri: a function that Rust calls can't take a slice of `u128`, whose alignment differs on armv7. Random scripts cost most of the time, as moq-hls starts anew for each: extend `replace` or `low_latency` if you can, as that costs nothing more, and see that the scripts reach what is new. `random_includes` costs a tenth of a random broadcast.

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
