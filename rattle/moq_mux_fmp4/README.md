# Fragment writer

<!-- proven -->
| Claim | How we know |
|---|---|
| [moq-mux's fMP4 writer](#fragment-writer) writes fragments whose sizes and offsets are right, and our reader gives the same samples back | **Proven** by Rattle, about its MIR and that of the reader |
| The writer does the same as moq-mux | **Tested**, [byte for byte](#fragment-writer) |
<!-- /proven -->

What moq-mux's [`container/fmp4`](https://github.com/moq-dev/moq/tree/ed17f7d78b3229b9f5ecf359b1d1b74a91225427/rs/moq-mux/src/container/fmp4) does to write a stream of CMAF. [`moq_mux_fmp4`](.) is the program that we translate:

- **Fragments:** [`mux_write`](../mux_write) writes one, [`mux_timing`](../mux_timing) finds the durations that nobody gave, and [`mux_cut`](../mux_cut) cuts a segment into fragments or parts.
- **Init segment:** [`mux_init`](../mux_init) declares tracks from their catalog, [`mux_carry`](../mux_carry) takes over the segment that a catalog's entry has, whoever wrote it, and [`mux_scale`](../mux_scale) finds a track's scale and cadence.
- **Streams:** [`mux_order`](../mux_order) decides which track's fragment is next, in steps without IO.
- **Broadcasts:** [`mux_catalog`](../mux_catalog) follows a catalog that changes: which tracks to subscribe to or leave, which one goes on as another, and when to give up. The subscriptions themselves are the caller's, who holds a linear handle for each.
- **What a video's frames say of it,** where its catalog leaves out its record or its size:
  - [`mux_sets`](../mux_sets) makes a sample of an H.264 or H.265 frame with start codes. It moves the parameter sets into an `avcC` or `hvcC` record, or to the front of each keyframe. It also makes a record of a codec's string.
  - [`mux_size`](../mux_size) finds a picture's size: in the SPS of a record or a keyframe, in AV1's sequence and frame headers, or in a keyframe's header of VP8 or VP9, of which it reads nothing else.

| Claim | How we know |
|---|---|
| No frame, record or init segment makes it panic, overflow or run forever | **Proven** by Rattle |
| A fragment is exactly [the boxes that we specify](../mux_write/specs/Lib.antt), and as long as was computed before it was written. The data offset fits in 31 bits and points at the first byte of the payload, and the samples' sizes add up to it | **Proven** |
| **Our [own reader](../moq_mux_core/README.md#media-parsers) reads it**, and gives back the same payload, times, durations and keyframes, if each frame has a duration and its time is in the track's scale ([`reread`](../mux_write/src/reread.rt)) | **Proven**, by a function that calls both crates |
| A segment that is cut into parts loses nothing: each frame and each byte is in one part, in order, and a part decodes from where the one before it ended ([`Parts`](../mux_cut/src/parts.rt)) | **Proven** |
| **An init segment is exactly [the boxes that we specify](../mux_init/specs/Lib.antt)**, each as long as it says. Each track has its own number and scale, the movie has the first one's scale, and the next free number is past all | **Proven**, down to the box that a sample entry has for its codec's record. What is in that record, and how large the picture is, is **tested** |
| Of a segment that is taken over, the brands, the `hdlr` and the sample entry's fields and boxes are its own, byte for byte ([`Carries`](../mux_carry/specs/Lib.antt)), and [the track is declared with them](../mux_carry/src/lib.rt) | **Proven**, but for what is in an `esds`, whose sizes are written anew. Which boxes are kept, left out or refused, and what the tables and the headers say, is **tested** |
| With the shape of a sample that [`spacing`](../mux_init/src/entry.rt) gives for `pasp`, the picture has exactly the aspect that the catalog says | **Proven**. That it is in lowest terms, and where the box goes, is **tested** |
| If a video's scale follows from its framerate, a frame lasts a whole number of ticks to within a nanosecond, which 32 bits hold | **Proven**. A source's own scale, and audio's, are taken as they are |
| **A stream loses no frame and writes none twice.** Each frame that a track takes is in one fragment of that track, in order and with its bytes, or is still held, and nothing is held once a stream whose init segment was written says that it's done ([`Order`](../mux_order/src/order.rt)) | **Proven**, for each step. That the steps get to an end, and that the caller stops on an error, are **tested** |
| **So it is while the catalog changes** and tracks fail, leave, return and move, once the init segment is written. Before that, the frames of a track that leaves, moves or fails undescribed are forgotten with it, as in moq-mux ([`Goes`](../mux_catalog/specs/Lib.antt)) | **Proven**, for each step |
| **No two tracks share a number, and none changes hands without reason.** A track goes on by another name only if it failed or left, and always with its number and its kind. After the init segment, no number is new, unless the caller takes late tracks. Each fragment has the number of a track that is there, and the init segment has exactly those that are there when it's written ([`Follows`](../mux_catalog/specs/Lib.antt)) | **Proven**, for each step. That a track is marked as failed or left only when it did, and which of several goes on, is **tested** |
| **A sample has each unit of its frame, but for the parameter sets that we move.** They are there in order, byte for byte, each with its length. A keyframe with its sets in the samples has its delimiters first, then the sets, then the others. The units are the whole frame, with no start code inside of one, and only a frame without a picture makes no sample ([`Splits`, `Kept`](../mux_sets/specs/Lib.antt)) | **Proven** |
| **With sets in the samples, a keyframe has at least one of each kind that its codec needs**, or is an error | **Proven**. That they are the newest of each number is **tested** |
| **A publisher can't make a track keep any number of sets.** With 4 bytes for the length of each, they take at most the `max_bytes` that the caller gives, and a record takes 32 more | **Proven** |
| A picture's size is never 0 in either direction | **Proven**. That it's the right size, by the right SPS, is **tested** |
| A track is only put aside once it holds no frame that isn't in a fragment | **Proven** |
| The time limit for the init segment is set once, and never moves | **Proven**. When it's set, and that it's 30 seconds, is **tested** |
| Which durations it finds, where it cuts, which track is next, and that a track keeps the sample entry that was declared | **Tested** only |
| It writes the same bytes as moq-mux, and refuses the same | **Tested** by `just parity moq_mux_fmp4`: 24 million random scripts for fragments, a million each for scales and streams of up to three tracks, 200,000 each for init segments and segments taken over, 300,000 broadcasts of up to six renditions whose catalog changes, with the state of each track after each step, 300,000 each for a video's samples and records, its size, and a `Muxer` that waits for a keyframe, the same on [18 streams of real encoders](../../parity/mux/streams), cut and joined where their size changes, 7,400 variants of [38 init segments that other packagers wrote](../../parity/mux/inits), and each fragment in moq-mux's own `.mp4` files, written again in 4,096 ways |

We planted a box that is a byte too short, a scale from the wrong track and a frame that is skipped, each once where a proof covers it and once where none does. The proofs failed, and `just parity` saw the others. It also saw a `pasp` that isn't in lowest terms, and a `trex` of another packager that is ignored.

For a changing catalog, we planted a returning track with another sample entry, a number that is given twice, a replacement of the other kind, one while the old track still reads, a time limit that moves, and a track that is put aside with frames left. The comparison saw all six. The proofs saw the last three and the number, but not the sample entry, nor the replacement, which the port then refuses.

For what frames say, we planted an SPS without its cropping, a size from the first of two SPS, the first of two sets with one number, and a keyframe that loses its sets. The comparison and the recorded inputs saw all four. Only the last one breaks a proof.

**What a hostile frame costs**, for one of 1 MiB with the sets in a record, in instructions of x86-64: 0.9 million if it's a picture, 25 million if it's all empty units, and 82 million if it's all tiny parameter sets, which are also sorted. A tiny frame that changes one set makes the whole record anew, which is a million instructions if 1 MiB of sets is held.

A few things differ from moq-mux:

- **A track's parameter sets take at most 1 MiB**, or the frame is an error and its sets are forgotten. moq-mux has no limit.
- Of a parameter set, only the first 256 bytes are searched for its number, and of an AV1 unit only the first 1,024 for a header. One that goes on past that can't be read.
- A fragment whose data offset needs 32 bits is an error. moq-mux writes it as a negative number.
- A payload that isn't as long as its frames say is an error. In moq-mux each frame has its own.
- moq-mux decodes a segment that it takes over and encodes it again, with 10,000 lines of mp4-atom that know `moov`. We copy the boxes that say what a sample is, and leave out what moq-mux drops, such as `free`, `pssh` and `udta`. What it would change is `Unsupported` here:
  - boxes in an unusual place or with unusual fields, and padding of under 8 bytes inside of a box
  - `cslg`, `subs`, `saiz`, `saio`, `senc`, and a `meta` in the `trak`
  - a codec other than H.264, H.265, AV1, VP8, VP9, Opus, AAC, FLAC, AC-3 and E-AC-3, and the extension of E-AC-3's record that says how many objects it has
  - boxes in `sv3d` and `vexu` that mp4-atom doesn't know, or in another order than its own
  - more than one `trex` for a track
- A segment without `mvex` gets the usual `trex`, as from moq-mux's `Export`. Its `Muxer` leaves `mvex` out.
- A segment with no track or with several is an error, as in `Export`. `Muxer::init` [takes it](https://github.com/moq-dev/moq/issues/13570).
- As in moq-mux, a frame that comes before anything described its track isn't taken. If every track ends and one was never described, there is no init segment, and what the others still hold is dropped. That is an error only if a fragment was waiting, so [a stream can end without one although frames are missing](https://github.com/moq-dev/moq/issues/13569).
- **What bounds a fragment** is its group, a video's next keyframe, or the duration that the caller sets. Until the init segment is written, each track also holds only so many bytes, which the caller sets too. After that, a group without keyframes and without a duration makes one fragment as long as the group, as in moq-mux.
- `stop` drops a rendition that waits for a place, so that what was read is written. moq-mux only stops an export that takes late tracks, where none waits.
- If several tracks fail in one pass, moq-mux reports whichever it polled first. We only compare that both give up.
- Not ported, so left in Rust: the subscriptions and other IO of `Export` and `Muxer`, such as where a new subscription starts in its track.
