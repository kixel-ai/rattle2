# QUIC base

<!-- proven -->
| Claim | How we know |
|---|---|
| [`kuic_base`](#quic-base), QUIC's varints and range sets, reads back what it writes, and holds the numbers that its operations say | **Proven** by Rattle, about its MIR, [in detail](#quic-base) |
| `kuic_base` answers as moq's own `kuic` does | **Tested**, [in detail](#quic-base) |
<!-- /proven -->

[`rattle/kuic_base`](.) and [`rattle/kuic_varint`](../kuic_varint) are the bottom layer of `kuic`, moq's QUIC stack, at [`2e5af74`](https://github.com/moq-dev/moq/tree/2e5af74809cea837435169bdcf2351b4b88d3d07/rs/kuic): its two sets of ranges, and below them its varints and the primitives of its wire. Crates that only read or write numbers use `kuic_varint` alone, so an edit to a set proves none of them again. `kuic_base` is the program that Rust calls, with both. The higher layers live in [`kuic_wire`](../kuic_wire/README.md#quic-wire) through [`kuic_endpoint`](../kuic_endpoint/README.md#an-endpoint-for-rust).

| | |
|---|---|
| **No panic, overflow or read out of bounds,** whatever the bytes and ranges, and all but formatting always ends (`#![never_panics]`, `#[total]`) | **Proven** |
| **A value reads back as it was written, in the fewest bytes,** and bytes start with at most one value ([`Codec`](../kuic_varint/src/coding.rt), [`unique`](../kuic_varint/lemmas/Varints.antt)). A varint is below 2^62 and takes at most 8 bytes | **Proven** |
| **`insert` and `remove` are union and difference,** and return whether anything changed. `contains`, `len`, `min`, `max`, `pop_min`, `iter` and `overlapping` answer for those numbers | **Proven** ([`Inserts`, `Removes`](specs/Sets.antt)) |
| **Ranges are in order, not empty, and have a gap between any two** (`Apart`). So both sets have the same ranges for the same numbers ([`same`](lemmas/Ranges.antt)) | **Proven**, as an invariant of both types |
| The Rust that we translate it to answers as Rattle's interpreter and as `kuic`'s own files | **Tested** on [its recorded inputs](mir/cases.txt) in debug, release, AddressSanitizer, wasm32 and armv7, and by `just parity kuic_base` on 2 million random inputs of each kind |

**It differs from `kuic` inside, not in its answers.** The array finds the ranges that change by two binary searches and moves the others once, where `kuic` merges one at a time. The tree is [`rangemap`](https://github.com/moq-dev/moq/tree/9dd3241656edb30e1981e8c5eaa56519959e6092/rattle/rangemap)'s, and like `kuic`'s needs no heap until it has a second range. A decoder reads from a `&[u8]`, not any `bytes::Buf`. `elts` isn't ported, nor `VarInt::from_u64_unchecked`. [`plain.rt`](src/plain.rt) is what Rust can call: both sets, as `Offsets` and `Packets`, and varints as numbers. That it ends and doesn't panic is **proven**. That it answers as the types below it is only **tested**, by its recorded calls.

**A varint is loaded in one piece,** of 1, 2, 4 or 8 bytes. That took 18% off the instructions of our recorded varints, 8% off those of [`kuic_wire`](../kuic_wire)'s written frames, 3% off its frames and parameters that are read, and under 1.5% off all else that uses it. Nothing took more. We haven't compared speeds with `kuic`.
