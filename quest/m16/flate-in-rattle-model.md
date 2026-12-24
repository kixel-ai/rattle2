# [M] Let rattle-model inflate and deflate by our own codec

## Goal

[`rattle-model`](/model) compresses a group's frames with `rattle/flate`, whose round trip is proven, and no longer needs `flate2`. A frame that declares much and holds little still costs only what it holds.

## Plan

- **Segments first:** a stranger picks the declared size. `flate::Decoder` refuses one that no frame that short can have, which is more than 1,032 times its length. Yet a frame of 32 KiB can still declare 32 MiB, and then takes twice that at once, for the window and for the `Vec` that it gives, even if it holds a few bytes. Today's decoder grows as it reads, in segments of 1 MiB, so that check doesn't replace them. Let ours write to [`Output`](/rattle/moq_data/src/flate.rt), and **prove** that what it allocates for a frame is bounded by the frame's own length, what it gave so far, one step of growth and the window that stays. The round trip stays proven.
- **The switch is settled:** [as measured](/README.md#deflate), our codec writes 1.4 to 8.5 times as fast as `zlib-rs`, sends a little less, and reads at 0.5 to 1.4 times its speed. So have [`flate.rs`](/model/src/flate.rs) call `flate::{Encoder, Decoder}`, with the same safe API. Delete `flate2`, `SYNC_FLUSH_TAIL`, `strip`, and what else of `moq_model`'s `Inflated` has no caller left.
- [`parity/wire/src/flate.rs`](/parity/wire/src/flate.rs) asserts that both send the same bytes. Two encoders don't, so compare what the frames mean, in both directions. One difference stays: we refuse a frame that stops inside a block, and `zlib-rs` takes it.
- **The window of a new decoder:** groups of tiny frames read slower than with `zlib-rs`, as each decoder's window grows from nothing. Keep the window's memory over `reset`, and measure a decoder that is used again for the next group beside a new one. `moq-net` makes a new one for each group, so say what it would gain.
- **Test** what a frame allocates that has 32 KiB, declares 32 MiB and gives a few bytes. One of 16 KiB that declares as much is refused before anything is allocated. Measure both ways on the seven tracks of `just rs-bench flate`, before and after the change to segments.
- Bring [`PORTING.md`](/rattle/PORTING.md) and the README's [DEFLATE section](/README.md#deflate) up to date, which say that `rattle-model` still has `zlib-rs`.

## Closes

- [Switch rattle-model to rattle/flate, and drop flate2](https://github.com/kixel-ai/rattle2/issues/186)

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
