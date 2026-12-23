# [M] Port and prove kodecs' H.264 syntax and Opus range decoder

## Goal

The two parts of our codecs that read a stranger's bits first, H.264 headers and Opus's entropy decoder, are proven never to panic, overflow or read out of bounds.

## Plan

- **H.264:** port `kodecs-h264`'s `syntax` (`bits`, `nal`, `parser`, `sps`, `pps`, `scaling` and `slice`), in the shape of [`kodecs_h265`](/rattle/kodecs_h265), whose reader of bits both then share. Give Rust plain structs. Prove that sizes and reference lists are within the limits that the decoder relies on.
- **Opus:** port the decoder half of `kodecs-opus`'s `safe/range`. Prove that the range never becomes zero, that a symbol is one of its table, and that reading past the end gives zeros, as [RFC 6716](https://www.rfc-editor.org/rfc/rfc6716#section-4.1) says.
- The rest of both decoders stays in Rust. Measure the Opus decoder inside `kodecs-opus`, where it runs for each symbol.
- Compare with `kodecs` on its fixtures, conformance streams and random ones. Test the translation in debug, release, ASan, Miri, `wasm32` and `armv7`.
- Plant an Exp-Golomb code that is too long, a scaling list that is off by one and a range that isn't widened.
- If the H.265 fields of [the drop-in quest](/quest/m9/codec-and-archive-dropins.md) are still opaque, share only the reader of bits, and don't wait for it.

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
