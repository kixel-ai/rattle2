# HLS playlists

<!-- proven -->
| Claim | How we know |
|---|---|
| [What moq-hls lists of a rendition](#hls-playlists): each group is in at most one segment, whose number follows from the group's timestamps, and numbers have no hole that a playlist shows, also when the publisher replaces the track. Each URL in a playlist finds its segment, each part belongs to one segment, and no text of a catalog leaves the quotes or the line that it is written in. A request for a multivariant playlist looks at no rendition of the broadcasts that it includes | **Proven** by Rattle, about its MIR, [in detail](#hls-playlists) |
| It writes the same playlists and manifests as `moq-hls`, and answers a server's requests alike | **Tested**, [byte for byte](#hls-playlists), also beside it on live broadcasts |
<!-- /proven -->

What [`moq-hls`](https://github.com/moq-dev/moq/tree/b4a2b70402c241f63eccb6137e95ab20c5137caa/rs/moq-hls/src/export) decides as it serves a broadcast: which segment each group is in, which segments and parts a playlist has, what it says, how it goes on when the publisher replaces the track or restarts, what a recording of it reads, what a request asks for and when it waits, and which renditions of other broadcasts belong to it. HTTP, storage and tasks stay in Rust, and so does cutting media into parts: the port is told of each part, and only its length.

- [`hls_grid`](../hls_grid/src): the grid that all renditions of a broadcast cut at, and the segment that a group's timestamps give it
- [`hls_window`](../hls_window/src): the segments that a playlist has, and those that a recording may still read
- [`hls_escape`](../hls_escape/src), [`hls_playlist`](../hls_playlist/src) and [`hls_mpd`](../hls_mpd/src): text in URLs, quotes and XML, both HLS playlists, and the DASH manifest
- [`hls_rendition`](../hls_rendition/src): the tracks that one playlist goes through. A linear `Claim` hands the numbers, the groups and the count of discontinuities from each to the next. A [`Recording`](../hls_rendition/src/recording.rt) is a place in all of them
- [`hls_parts`](../hls_parts/src): the parts of low-latency HLS, those of the segment that isn't complete too, and what a blocking reload gets. Only the last three target durations have parts
- [`sha256`](../sha256/src): the hash that names a segment which a replacement cut short, **proven** to be [what FIPS 180-4 says](../sha256/specs/Lib.antt). [`snek_key`](../snek_key/src) uses it too
- [`hls_include`](../hls_include/src/lib.rt): the broadcasts that a catalog includes, as they come, leave and change
- [`hls_export`](src): all of them as one `Rendition`, and the `Counts` of discontinuities by name. This is the program that we translate. It also has what is between the renditions and a server, each in a file of its own:
  - what a request says: the [path](src/route.rt), the [query](src/query.rt) and the [range of bytes](src/range.rt)
  - [`Offers`](src/offer.rt): which renditions the multivariant playlist and the manifest have, and when a request for either waits

```rust
let mut it = hls_export::Rendition::new(source, depth, counts.join(name)); // `source` has the track, its config and its tag
it.group(start, pts, media, reach, size);  // or reach, end, stop, break_continuity, finish and fail
it.set_init(id, init);                     // of the source with this `id`, also once another replaced it
it.replace(next);                          // another track under the same playlist, or restart, retire and cut
let text = it.media_playlist(clock, query, None); // None until there is a segment, and the init segment of each
let (id, starts) = hls_export::groups(&it, tag, 7)?; // the source and its groups to fetch for the URL of segment 7

// The parts, once someone reads them. Tell it after each change of the above.
it.follow_parts(is_caught_up);             // has the parts follow the segments
for (id, _) in it.cutting() {              // those to cut, the one that isn't complete too, by a name that stays
    let (source, starts, is_whole) = hls_export::cut_groups(&it, id)?; // the groups to cut, and whether these are all
    it.part(id, duration, length, is_independent); // for each new part, and then finish_parts, or lose_parts
}
let (id, starts, served) = hls_export::part_groups(&it, tag, 7)?; // what to fetch for the URL of a part: Whole, SoFar or ButLast
let answer = it.reload(Some(hls_export::request(7, Some(2), epoch))); // Wait, Ready or TooFar, for `_HLS_msn=7&_HLS_part=2`
let text = it.media_playlist(clock, query, Some(LowLatency { hold_back, is_delta }));

// A recording, from the oldest segment that there is. It goes on through each track that comes.
let mut recording = it.record();
while let Found::Ready = it.next(&mut recording) { // else Pending, Lost if it was too slow, or how the last track ended: Done or Failed
    let row = hls_export::recorded(&it, &recording, clock)?; // its source, groups and times
    hls_export::emit(&mut recording);      // or skip, if the track no longer serves these groups
}
// It is complete at Done or Failed, but only once the catalog has dropped the rendition or ended. Until then it may name another track.
let ids = it.sources();                    // the sources that something may still be fetched from. Drop any other

// A request. `route` says the broadcast and the file: Master, Manifest, Media, Init or Segment.
let route = hls_export::route(path)?;
let wanted = hls_export::reload(query);    // Now, Invalid, or For the segment and part that `reload` above takes
let query = hls_export::child_query(query); // what the URLs in the answer get, without `_HLS_msn` and the like
let (id, starts, served) = it.fetch(run, tag, by)?; // for a segment's URL, and `awaits` says whether it may still come
let (first, last) = Range::parse(header)?.within(total)?; // or so_far, of a segment that still grows

// All renditions of a broadcast. The request for `master.m3u8` waits until `has_all`, that for `manifest.mpd` until `is_ready` and more.
let mut offers = Offers::new(catalog);
offers.add(Offer { kind, is_enabled, binding, standing: it.standing() }); // each, and `is_listed` says whether the playlist has it
let is_complete = offers.has_all(includes.counts());

// The broadcasts that the catalog includes.
let mut includes = Includes::new(is_named);
let names = includes.sync(listing);        // those to follow, for each catalog
includes.on(name, Event::Online { token, is_minted }); // or Offline, Refused and so on, or Offers a rendition with its `share`
let found = includes.look_up(name, token, key); // Wait, Refused, Ended, Unknown or Found
```

| Claim | How we know |
|---|---|
| Every function ends, and none panics, overflows, or reads out of bounds, whatever the timestamps, the text and the order of calls | **Proven** by Rattle, for 64 bits. The standard library below it is only proven for x86-64 Linux |
| **A segment's number follows from timestamps alone.** The grid is [a function](../hls_grid/specs/Lib.antt) of what it was told, and [`number`](../hls_grid/specs/Lib.antt) of a group's start and end. A frame past the next line settles it as the group's end does | **Proven** |
| **Numbers rise without a hole**, with a gap for each segment that has no group. Only a skip of more than 256 leaves some out, and the 256 gaps that then follow fill a playlist ([`Numbers`](../hls_grid/lemmas/Numbers.antt)). They start anew only if the timeline goes back, and never while no group starts before the frames of the last one ([`Streams`](../hls_grid/lemmas/Streams.antt)) | **Proven**, for streams of any length, the second for a timeline's first 72 years |
| **A group is in at most one segment**, and they stay in the order that they came ([`Groups`](../hls_grid/lemmas/Groups.antt)) | **Proven**, whatever the timestamps. That none is left out at the end of a track is **tested** |
| **Two edges agree.** One that came later lists, from the first segment on of which it has every group, what one that heard the whole stream lists at its end: the same numbers, groups and times ([`Edges`](../hls_grid/lemmas/Edges.antt)) | **Proven** for streams of any length in those 72 years, if each group starts after the last one and its frames, and both edges hear the same from there on |
| No segment or gap is longer than two segment lengths, but for the last one of a track that ended ([`Durations`](../hls_grid/lemmas/Durations.antt)) | **Proven** |
| **The window only moves forward.** It adds rows at the back and drops them at the front, or all of them if the timeline goes back, and has at most 256 ([`Pushes`](../hls_window/specs/Lib.antt)) | **Proven**. How long it keeps a segment is **tested** |
| **Each URL in a playlist finds its segment.** A media playlist says the number of the window's first segment, its URLs are those of the numbers from there on, and `segment` gives the row of each. It leaves out no segment with media, only gaps at the end ([`ReadsRendition`](specs/Lib.antt), [`Serves`](specs/Lib.antt)) | **Proven**, by a [reader of playlists](../hls_playlist/specs/Lib.antt) that the spec defines. A gap has a URL too. That it is marked `EXT-X-GAP`, and what the other tags say, is **tested** |
| **A viewer sees one stream when a track is replaced.** Over all tracks of a playlist, numbers rise, and a segment is marked as a discontinuity exactly where the count rises. If a track goes on after another config of itself, no group is in the rows of both ([`Precedes`](../hls_rendition/specs/Lib.antt)) | **Proven**, for any number of replaced tracks. That the playlist says so with `EXT-X-DISCONTINUITY` and `EXT-X-MAP`, and that the old track still lists the segment that was open, is **tested** |
| No call changes the number, groups, times or URL of a segment. A URL finds at most one ([`KeepRows`](../hls_rendition/specs/Lib.antt), [`Finds`](../hls_rendition/specs/Lib.antt)) | **Proven**, of the segments that there are. As in moq-hls, numbers may start anew once the publisher restarted, and then each URL names the new run |
| [`groups`](src/export.rt) names the source that the groups of a URL are to be fetched from, which may be one that was replaced since ([`Fetches`](specs/Lib.antt)) | **Proven** |
| [`part_groups`](src/export.rt) names the same for the URL of a part. That URL has all parts of a segment, or those so far while it isn't complete. If another track then cut the segment short, that is listed under another URL, and the old one still has all parts but the last ([`FetchesPart`](specs/Lib.antt)) | **Proven**, and that it misses no listed segment, by its URL or by the one before a cut. That it finds the one that isn't complete is **tested** |
| **A count of discontinuities never goes down.** Over any number of calls, a later segment never has fewer than an earlier one, and has more if the publisher restarted in between ([`Counts`](../hls_rendition/lemmas/Counts.antt)). A rendition that comes back under its old name goes on from that name's count, which stays while [a rendition has the name](src/counts.rt) | **Proven**, up to 2^64 − 1. That the caller tells `Counts` of each rendition is up to it |
| Each segment in the DASH manifest starts where one of the newest track does. [`groups_at`](src/export.rt) misses no segment with that start and tag, also once another track replaced its own ([`FetchesAt`](specs/Lib.antt)) | **Proven** |
| A playlist that has `EXT-X-ENDLIST` gets no more segments, unless the catalog names another track for it | **Tested** only |
| **Each part belongs to one segment.** Its parts are kept under the segment's URL and first group, at most once for a number, and by a name that no other segment ever gets. The groups to cut are those of that segment ([`FetchesCut`](specs/Lib.antt)), and a playlist has all of its parts or none, or those so far while it isn't complete ([`Lists`](specs/Lib.antt), [`Shows`](../hls_parts/specs/Lib.antt)) | **Proven**, of what is handed to the writer. That its lines say so is **tested**, and that the caller cuts those groups is up to it |
| **Parts only come at the end.** Over any number of calls, a segment keeps the parts that it had, and gets none once it has them all. Only one whose media is lost, or that has too many, loses them ([`Names`](../hls_parts/lemmas/Names.antt)) | **Proven**, for as long as it has its name. That a listed segment keeps its name is **tested** |
| **A segment that isn't complete stays what it is.** Whatever the grid hears next, it keeps its number and its groups and may get more. What is listed next is its own: media with all of those groups, a gap if some went missing, or a reset ([`Opens`](../hls_grid/lemmas/Opens.antt)). A playlist has its parts only if no group is missing at its start | **Proven**, for streams of any length. That is about the grid. That the row in the playlist then has those groups, or the first of them under a URL of its own if another track took over, is **tested** |
| A playlist with parts leaves out only gaps, and segments that still wait for theirs. One that isn't complete comes right after the last one listed ([`Shows`](../hls_parts/specs/Lib.antt)) | **Proven** |
| **A reload gets what it asked for.** While more is to come, `Ready` says that the segment or part, or a later one, is there. `TooFar` says that it is after the next two segments, or after the next part. `Wait` says that it isn't there, that its init segment isn't, or that the parts have yet to catch up ([`Answers`](../hls_parts/specs/Lib.antt)) | **Proven**, of the segments and parts as they last followed. When a request that names no segment waits, and that each wait ends, is **tested** |
| At most 257 segments have parts, each at most 65,536 ([`AreCuts`](../hls_parts/specs/Lib.antt)) | **Proven** |
| **A recording gets each segment once and in order, over all tracks.** Whatever happens in between, it misses none with media without hearing `Lost`. Once the last track is over, it hears so after at most as many segments as there still are ([`Recorded`](../hls_rendition/lemmas/Recorded.antt)) | **Proven**, until all segments were dropped 2^64 − 1 times. That it only hears `Lost` if media is gone is **tested** |
| **A slow recording holds nothing back.** Nothing but itself knows its place. At most 256 tracks that left the playlist stay, and none goes before the media after it would have pushed its last segment out of a single track's window ([`Forgets`](../hls_rendition/specs/Lib.antt)) | **Proven**. That it then goes, and what `sources` says, is **tested** |
| **No text of a catalog gets out of its place**, whatever its bytes. A name in a URL is only unreserved characters and `%`. One in quotes has no quote and no control character. A playlist has no URL but those of its renditions, and a line that isn't one starts with `#`. In the manifest, each name stays in its attribute, and each `&` there starts one of XML's five references | **Proven**, for [every string](../hls_escape/src/text.rt) and for the whole [multivariant playlist](../hls_playlist/src/master.rt), [media playlist](../hls_playlist/src/media.rt) and [manifest](../hls_mpd/src/mpd.rt) |
| Names in one group of audio differ | **Tested** only |
| **A URL gets what it names.** [`fetch`](src/rendition.rt) gives the source and the groups of the segment with that number or time, but only for the run that is under way. `None` says that there is no such segment, or that the URL is of another run ([`FetchesNamed`](specs/Lib.antt)). Only one that isn't there, of this run, while more is to come, is waited for ([`Awaits`](specs/Lib.antt)) | **Proven**. That each such request waits is **tested** |
| **What a request says** is what the spec reads in it. A path that `route` takes has the parts of [what it returns](specs/Request.antt), each without its escapes. `reload` and `takes_delta` are functions of the first field of each name, and `child_query` keeps all other fields, in order | **Proven**. That `route` takes every path that it should is **tested** |
| **A range gives the bytes that it asks for** and no other, all of them, and for a segment that still grows none that depends on how much comes ([`Gives`](specs/Request.antt)) | **Proven**. How the header is read is **tested** |
| **Which renditions a playlist has, and when a request for one waits**, are [equations](specs/Offers.antt) over what is known of each. The manifest says that it is finished exactly if none of its renditions gets more | **Proven**. That moq-hls has the same equations is **tested** |
| **A request looks at no rendition of an include.** Whatever happened before, four [counts](../hls_include/specs/Lib.antt) are those of a full look at all includes and their renditions, and `has_all` is given only these | **Proven** |
| What happens to an include changes no other. A new catalog keeps each that still refers to the same, starts the others anew, and drops the rest | **Proven**. What each event does to its own include is **tested** |
| All of it does the same as moq-hls | **Tested** by [`just parity hls_export`](../../parity/hls/src): 200,000 random scripts of each of eight kinds give the same bytes, with parts, reloads, recordings and requests among them. Of 14 mistakes that we planted, the rarest shows in one of 4,000 |
| So it does on live broadcasts | **Tested** by [`just hls-export-tests`](../../parity/hls/lockstep). It runs moq-hls's own 403 tests of all but its import, and 1,000 random broadcasts whose tracks are sparse, stall, go back, fail, are replaced, dropped and brought back, or change their picture's size, while the publisher restarts. The port follows each playlist through all of that. It gets each part that moq-hls cuts, and answers each reload. Playlists, manifests, URLs, the groups of each segment and the timeline were the same in all of 1,182,991 comparisons. Recordings aren't in these |
| It gives the same answers as moq-hls's server | **Tested** by the same command. Beside each of those broadcasts, moq-hls's own HTTP server gets random requests, with URLs from its playlists, some of them altered, and with queries and ranges. Of 47,299 answers, the port said each playlist, manifest, init segment, range and refusal, but for 941 of playlists that it had left, 219 where the track was replaced while the request waited, and 9 that only a timer ended. A segment's media isn't compared, only its groups |
| Its includes do the same | **Tested** by the same command, in moq-hls's own tests and on 1,000 more random broadcasts, whose includes come, leave, are taken over, refused, not announced or not routed, while their catalogs change. Of 39 mistakes that we planted, 13 of them in the port where its proof doesn't look, 4,000 broadcasts show all but one. That one takes a broadcast that fails before `moq-net` said that it may come, which it always says first |

**The Rust is tested** on [3,106 recorded scripts](moq.txt), whose 2,809 different inputs Rattle's interpreter answers too: all give the same in debug, release and AddressSanitizer ([only built](../../docs/testing.md#which-tests-run-on-32-bits) for wasm32 and armv7). Miri takes every 40th of the short ones, one with parts and one with a recording. The interpreter also answers [a script](src/listing.rt) of the includes, the offers and the names, which moq-hls has no such calls for. Of 239 mistakes in their translation, one for each boolean and constant, the answers or AddressSanitizer show all but 31, which only change when memory is freed. On those scripts it runs 0.50 times the instructions of moq-hls, by `just rs-bench hls_export`: from 0.16 times for those with parts to 0.96 for the grid alone. That is measured, scripts included, and not proven.

**What isn't here yet:** what moq-hls's driver decides: the order that its tasks run in, and when it is done. In the live broadcasts, the port left 151 of 4,110 playlists before their end: 42 because a replaced track of moq-hls set the part target, 31 because the publisher started another run after the catalog had failed, 33 because moq-hls may not read the track, 21 because it stopped before the track ended, 14 because of another rendition of the same name, and 10 because a test ended or emptied it by hand, nothing read it for a while, or the broadcast that its track is in closed first.

**What a server asks for.** With these crates it can say what each request that moq-hls answers gets. This is still up to the caller:

- HTTP: status codes, headers, and which failure of moq a refusal is
- storage: the media of the groups that `fetch` names, init segments, and cutting parts
- tasks and timers: following catalogs and tracks, telling the port of each change, waking the requests that wait, and how long one waits at most
- what `moq-net` knows: which broadcast a reference names, whether anything serves it, and whether this server may read it. The port is told so by `Binding` and `Event`
- how long segments are. Until the catalog says so or ends, each track in it is one of the `Offers`: enabled, open and live, with no segments
- what the catalog's reader checks. A label or a language that is only whitespace is none. hang refuses a catalog of over 1 MiB, or with over 256 renditions or 256 includes, and nothing follows the includes of an include. The port has no such limit of its own, so give it only catalogs that were read so
- two maximums. The `hold_back` of a playlist is the longest `part_target_so_far` of its rendition and those listed, and without a bitrate in the catalog, `bandwidth` is at least the highest `bit_rate` of a segment that was served

**What includes cost.** A broadcast decides what it includes, and each included one what renditions it has, so there may be 256 includes with 256 renditions each. moq-hls looks at an include's renditions again whenever one of them changes. The port only looks at the one that changed, and at each include once for a new catalog of the broadcast that includes them. In both, a multivariant playlist waits by the counts alone, and is then written from all that are listed. This is by reading, and not proven.

A few things differ from moq-hls:

- Times on the grid are nanoseconds in 128 bits, so none is out of range.
- A segment that starts more than 2^64 milliseconds after zero isn't in the DASH manifest. moq-hls cuts that number off. The same goes for a duration of more than 584 years.
- All of a playlist ends after 2^64 tracks.
- A playlist doesn't have `EXT-X-ENDLIST` while its last segment is still to come. If the catalog drops a rendition just after it replaced the track, moq-hls ends the playlist first and lists that segment after it, which no player sees. So our copy of it [waits for the older track](../../parity/hls/patch.sh).
- A recording has one place in all tracks, by segment number. moq-hls gives a cursor for each track, and its caller goes from one to the next, as moq-cli does. The two differ as follows:
  - Ours starts with the oldest segment that there is, also of a replaced track, and moq-hls's with the newest track's.
  - Ours goes on after a track that failed if another replaced it, as the playlist does. In moq-cli the whole recording fails.
  - If a track starts at a lower number than the last one ended at, ours hears `Lost`. That takes a failed track, a restart and a change of the picture's size at once. moq-cli goes on.
- A playlist counts its own discontinuities. In moq-hls, renditions of one name share a count, so a new one also counts what an old one that a recording still reads ran into.
- A segment has parts if none of its media was in the segment before it. moq-hls compares the two in different units and [skips that check](../../parity/hls/patch.sh) for most tracks, so our copy of it has that line changed.
- The index of parts follows only when it is told to, as moq-hls's task does. A replaced track of moq-hls goes on for a moment, and may still set the part target that its successor shares.
- A request that waits while the catalog replaces its track is answered for the newest one. In moq-hls it keeps the track that it found.
- Once the catalog failed, the port takes no other run of the publisher, so the segments that it still has keep their URLs. In moq-hls these get the name of the next run.
- If a track is in another broadcast and that one closes, moq-hls ends the playlist when something next asks for it. The port does so when it is told.
- A replaced track that listed nothing is let go at once. moq-hls does so when something reads the playlist, so whether its next track starts with a discontinuity can depend on that.
