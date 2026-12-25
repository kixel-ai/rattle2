# DEFLATE

<!-- proven -->
| Claim | How we know |
|---|---|
| [`flate`](#deflate), a DEFLATE codec for the frames of a group, reads back every frame that it wrote, refuses what isn't DEFLATE, and keeps at most 64 KiB of a group | **Proven** by Rattle, about its MIR, [in detail](#deflate) |
| `flate` and `zlib-rs` read what the other writes, and refuse the same frames but for one kind | **Tested**, [in detail](#deflate) |
<!-- /proven -->

[`flate`](.) is the codec of `moq-net`'s compressed groups: one raw DEFLATE stream (RFC 1951) for a group, with a sync flush after each frame, whose last four bytes aren't sent (RFC 7692, 7.2.1). `moq-net` has `zlib-rs` for it, behind `flate2`. Rattle's own `examples/zlib` compresses a whole input at once, so we added what keeps a window from one frame to the next, a block writer that ends in a flush, and an encoder and a decoder around them. [`rattle/zlib`](../zlib/NOTICE) has the crates of that example that we use, with [our changes](../zlib/changes.patch), most of them for the constant tables of the fixed codes.

| Claim | How we know |
|---|---|
| All frames of a group that our encoder writes, our decoder gives back as they were, however many, and whatever they hold | **Proven** by Rattle, about its MIR ([`round_trip`](src/trip.rt)), for `usize` of 32 and 64 bits |
| Neither panics, overflows, or reads out of bounds, whatever the bytes, and both always end | **Proven** |
| A frame that the decoder takes has the size that it declared, and is what [the specification](flate_flush/specs/Flush.antt) says its bits mean after the frames before it. One that it calls malformed has no meaning there | **Proven** ([`Answers`](flate_inflate/specs/Lib.antt)), over that example's specification of a block |
| What the encoder sends is within `moq-net`'s own `flate::bound` | **Proven** |
| Between frames, the encoder keeps at most 64 KiB of what the group had, and the decoder 65,858 bytes | **Proven** |
| A frame makes tables only if one of its blocks has codes of its own | **Proven** ([`Flow::blocks`](flate_inflate/src/flow.rt)): what the decoder has for them is as before otherwise |
| The constant tables of the fixed codes read those codes | **Proven** of [what the compiler made](../zlib/inflate/src/fixed.rt), [by looking at each entry](../zlib/inflate/proofs/Fixed.antt) |
| While it reads a frame, the decoder's window and segments have room for at most 98,625 bytes and twice what the frame gave so far, whatever size it declared | **Proven** ([`Flow`](flate_inflate/src/flow.rt)), in every state between two calls. Rattle's `Vec` promises only at least the room that was asked for, so of the window this is its length |
| With all that comes on top, `rattle-model` allocates for a frame at most its length, three times what it gives, and 192 KiB | **Tested** with [an allocator that counts](../../model/tests/flate_memory.rs). On top are a copy of what was sent, a block's own tables, and what is copied from while a window or a segment grows |
| That specification is DEFLATE as others have it | **Tested**: `zlib-rs` reads what we write, we read what it writes, and both refuse the same broken frames, [but for one kind](#where-it-differs-from-zlib-rs) |

`just parity flate` compares it with `zlib-rs` on seven tracks that moq's own encoders make, 1,152 frames in all, and on random groups. The 40,000 that it takes by default had 966,000 frames, of which both refused 232,000, and ours another 43,000 that stop inside a block. **The Rust is tested** on [279 cases](cases.py) that Rattle's interpreter runs too, and on some of those tracks and random groups, in debug, release and AddressSanitizer ([only built](../../docs/testing.md#which-tests-run-on-32-bits) for wasm32 and armv7). Miri runs the short cases.

## Where it differs from zlib-rs

- **A frame that stops inside a block is refused.** `zlib-rs` gives what it has so far, and waits. No writer that flushes sends one, so for `moq-net` it's a broken frame.
- **The decoder refuses a size that no frame this short can have** (about 1,032 bytes for each that was sent), before it allocates anything for it. Any other costs what it gives. One of 32 KiB that declares 32 MiB and gives 3 bytes makes `rattle-model` allocate 128 KiB. What a frame really gives can still be 1,032 times what was sent, so a caller has to cap the size, as `moq-net` does at 32 MiB.
- **It gives segments of 1 MiB**, the last of which can be shorter.
- **The encoder has one level.** It tries up to 16 places for a match, where `zlib-rs` tries up to 128 at level 6, and it takes no dictionary.

## What it costs

For a frame of each track, in user space on one core of a Core Ultra 7 270K Plus. Reading is of what `zlib-rs` sent at level 6, which is `moq-net`'s. `just flate-native` measures all three, with Rattle's own compiler for x86-64 as the last:

| Track, and bytes per frame | Sent by `zlib-rs`, and by ours | Instructions to write: `zlib-rs` | `mir2rs` | Rattle `-O3` | To read: `zlib-rs` | `mir2rs` | Rattle `-O3` |
|---|---|---|---|---|---|---|---|
| Telemetry, 321 | 59.5, 56.5 | 44,424 | 16,765 | 15,126 | 5,853 | 3,435 | 2,706 |
| Routes, 113 | 23.8, 23.1 | 24,873 | 6,050 | 5,488 | 2,932 | 2,492 | 1,876 |
| `moq-stats`, 1,872 | 301.0, 290.7 | 155,008 | 130,320 | 115,000 | 31,427 | 24,681 | 21,026 |
| A log, 140 | 35.8, 35.5 | 30,827 | 7,574 | 6,913 | 3,797 | 2,835 | 2,169 |
| Catalogs, 1,466 | 429.3, 425.2 | 158,015 | 112,702 | 98,933 | 43,833 | 43,535 | 34,149 |
| `moq-net`'s `group_inflate`, 223 | 8.7, 8.7 | 15,849 | 4,273 | 3,713 | 1,776 | 1,688 | 1,259 |
| `moq-net`'s `group_compressed_updates`, 513 | 26.0, 24.0 | 24,591 | 8,503 | 7,070 | 5,276 | 3,458 | 2,338 |

- **It writes 1.4 to 8.5 times as fast** as `zlib-rs` by the clock (`just rs-bench flate --wall`, through `mir2rs`), and sends a little less. For each frame, `zlib-rs` clears a buffer of 48 KiB, and for each group a table of 128 KiB, which costs it more than most of these frames do.
- **It reads 0.7 to 1.3 times as fast**, with a decoder that is used again. It wins on `moq-stats`, telemetry and catalogs, takes as long on `group_compressed_updates`, and loses on the other three, by up to 0.04 µs a frame.
- **Segments cost a copy more**: about 240 instructions for a small frame, most of them for the list of its segments, up to 16% more than without them. A frame of 3 MB that doesn't compress takes 0.29 ms, and `zlib-rs` 0.13 ms. One of text takes 0.86 ms, and `zlib-rs` 1.67 ms.
- **A new decoder costs 0.05 µs**, or 1,800 instructions, for the memory of its window. The tables of the fixed codes are constants, as those of `zlib-rs` are. They add 7 KB to a program. So a group of one tiny frame takes 0.22 µs, and 0.17 with `reset`. `moq-net` makes a new one for each group.
- **An encoder has up to 210 KiB**, and that of `zlib-rs` 384 KiB.

[`rattle-model`](../../model) calls it. Its `Decoder::reset` starts another group in the same memory, also after an error. **Tested**: what it reads then is what a new one does, over `flate`'s own `reset`, which is proven to forget the group. Beside the `zlib-rs` that it had, and which it also made anew for each group to read, a frame of those seven tracks takes this many instructions:

| Track | To write, before | Now | To read, before | Now, with a new decoder | And with `reset` |
|---|---|---|---|---|---|
| Telemetry | 113,662 | 17,818 | 7,549 | 4,183 | 4,181 |
| Routes | 94,013 | 7,104 | 4,635 | 2,954 | 2,952 |
| `moq-stats` | 225,596 | 132,722 | 33,422 | 27,056 | 27,008 |
| A log | 99,931 | 8,879 | 5,461 | 3,364 | 3,363 |
| Catalogs | 412,171 | 114,893 | 94,453 | 50,445 | 43,886 |
| `group_inflate` | 103,396 | 8,228 | 6,106 | 2,016 | 2,005 |
| `group_compressed_updates` | 286,731 | 12,379 | 56,449 | 5,187 | 3,726 |

These are `swole`'s, which counts what clears memory byte by byte, so they are higher than those above. By the clock, reading with a new decoder takes 0.7 to 1.4 times as long as before on the first six. Groups of a frame or a few read faster: `group_compressed_updates` went from 0.65 to 0.22 µs a frame, and groups of one frame of 21 bytes from 0.57 to 0.22 µs. With `reset`, both take 0.16 µs. Writing one of those went from 3.4 to 0.4 µs, and from 3.2 to 0.1 µs.
