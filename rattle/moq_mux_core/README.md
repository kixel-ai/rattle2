# Media parsers

<!-- proven -->
| Claim | How we know |
|---|---|
| [moq-mux's media parsers](#media-parsers) never panic, overflow or read out of bounds, and always end. They rescale times exactly | **Proven** by Rattle, about their MIR |
| The parsers do the same as moq-mux | **Tested**, [in detail](#media-parsers) |
<!-- /proven -->

What [`moq-mux`](https://github.com/moq-dev/moq/tree/ed17f7d78b3229b9f5ecf359b1d1b74a91225427/rs/moq-mux) does to media without any IO, in [`moq_mux_core`](.): H.264 and H.265 units, AV1 units, fragmented MP4, edit lists, and the arithmetic of timestamps. [`rattle-mux`](../../mux) is that in safe Rust. It borrows what it reads:

```rust
for unit in rattle_mux::annexb::units(&stream) { /* &[u8], or why it can't be read */ }
for frame in rattle_mux::fmp4::frames(&fragment, None, track)? { /* its payload, time and duration */ }
```

| Claim | How we know |
|---|---|
| Every function ends, and none panics, overflows, or reads out of bounds, whatever the bytes. Each unit and each box moves on, whatever size it claims | **Proven** by Rattle, for `usize` of 32 and 64 bits. The standard library below it is only proven for x86-64 Linux |
| The samples of a fragment are inside it, none is empty, and no two share a byte | **Proven** |
| A time in another scale is the nearest tick, or `None` if 64 bits don't hold it. A `trun` duration is exact, or an error | **Proven** |
| A shift between clocks rounds down, so all tracks of one scale move alike. An edit list moves each sample by the same | **Proven** |
| The first start code is the first `0 0 1` | **Proven** |
| The offsets that [`whole.rt`](src/whole.rt) gives [other languages](../../docs/rust2.md#what-is-proven-and-what-is-tested) are inside the buffer. Units are in order, and no two units or samples share a byte | **Proven** |
| What the units, boxes and samples say, such as which one is a keyframe | **Tested**. No contract speaks of it |
| All of it does the same as moq-mux | **Tested** by [`just parity moq_mux_core`](../../parity/mux/src): 4 million random inputs of each of four kinds, 780,000 of them fragments that are good. Private parts too, in a copy of moq-mux that has our tests in it |
| `rattle-mux`, and the translation to Rust | **Tested** only |

**The Rust is tested** on [its recorded inputs](mir/cases.txt): it, `rattle-mux`, Rattle's interpreter and moq-mux give the same answers in debug, release, AddressSanitizer, wasm32 and armv7. Miri takes [some](../../docs/testing.md#which-cases-miri-runs). TypeScript and Python [give the same too](../../docs/rust2.md#what-is-proven-and-what-is-tested).

A few things differ from moq-mux:

- **Other boxes are opaque.** moq-mux also reads boxes that a fragment doesn't need, such as a `moov`, and fails if one is malformed. The port only checks their size.
- A `moof` inside a `traf` is an error.
- The AV1 splitter has no clock, so its caller always passes in the time.
- Not ported: the parameter sets that a track keeps and puts back into its keyframes, and the catalog.
