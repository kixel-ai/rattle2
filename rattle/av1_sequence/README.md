# AV1's sequence header

<!-- proven -->
| Claim | How we know |
|---|---|
| [`av1_sequence`](#av1s-sequence-header), AV1's sequence header, is read without a panic, an overflow or a read out of bounds, whatever the bytes, and always to an end | **Proven** by Rattle, about its MIR, [in detail](#av1s-sequence-header) |
| `av1_sequence` reads the same as moq-mux | **Tested**, [in detail](#av1s-sequence-header) |
<!-- /proven -->

[`av1_sequence`](src) reads an `OBU_SEQUENCE_HEADER` into a plain struct with all of its fields, as moq-mux does with `scuffle-av1`. It shares [its reader of bits](../rbsp/src) with H.264 and H.265.

| Claim | How we know |
|---|---|
| It ends, and never panics, overflows or reads out of bounds, whatever the bytes | **Proven** by Rattle, for `usize` of 32 and 64 bits. The standard library below it is only proven for x86-64 Linux |
| Each field is within [what its bits and the standard allow](specs/Lib.antt): there are 1 to 32 operating points, a delay fits the length that the decoder model gives it, and only profile 2 has 12 bits | **Proven** |
| Each field is what moq-mux reads | **Tested** by [`just parity av1_sequence --count 4000000`](../../parity/av1/src): real headers and 4 million random ones. No contract says it |
| The Rust does the same as Rattle's interpreter and moq-mux | **Tested** on [813 inputs](moq.txt), in debug, release and AddressSanitizer ([only built](../../docs/testing.md#which-tests-run-on-32-bits) for wasm32 and armv7). Miri takes some of the short ones |

It differs from moq-mux in this: it refuses a unit of over 256 MiB, names what is wrong with a header, and also says how many bits a frame's width and height have. [`frame`](src/frame.rt) reads the size in a frame's own header, for the [fragment writer](../moq_mux_fmp4/README.md#fragment-writer).
