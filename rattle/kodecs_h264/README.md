# H.264

<!-- proven -->
| Claim | How we know |
|---|---|
| [kodecs' H.264 parser](#h264), `kodecs_h264`, never panics, overflows or reads out of bounds, whatever the bytes, and always ends | **Proven** by Rattle, about its MIR |
| `kodecs_h264` reads the same as kodecs' own | **Tested**, [in detail](#h264) |
<!-- /proven -->

What the decoder reads first of a stranger's bits, from kodecs at [`17f1035`](https://github.com/moq-dev/kodecs/tree/17f1035e79815a7bc54e1acd9493c00362af6ce7). [`kodecs_h264`](src) is all that `kodecs-h264` parses before a slice's macroblocks: NAL units, parameter sets and slice headers. The rest of the decoder stays in Rust, and is not proven. H.264 and H.265 share [one reader of bits](https://github.com/moq-dev/kodecs/tree/b1bdd46b74bd151ac62ec91a73fdcd7dbb747470/rattle/rbsp/src), which is kodecs' own `rbsp`.

| Claim | How we know |
|---|---|
| Every function ends, and none panics, overflows, or reads out of bounds, whatever the bytes and the calls | **Proven** by Rattle, for `usize` of 32 and 64 bits. The standard library below it is only proven for x86-64 Linux |
| Every SPS, PPS and slice header that [`Parser`](src/parser.rt) gives has its sizes within [what a decoder relies on](specs/Lib.antt): a picture and its decoded picture buffer fit the level (or level 6.2, if the standard has no such level), a crop leaves something, a slice starts in the picture of the SPS that the parser has for it, each of its lists has up to 32 references, and it has as many weights as references | **Proven** |
| It answers as kodecs' own does, errors included | **Tested** by [`just parity kodecs_h264`](../../parity/kodecs_syntax/src): once 430,000 H.264 streams, mutated from kodecs' fixtures or made up, and 100,000 in every run. `just kodecs-syntax-streams` compares all units of kodecs' 99 conformance streams from ITU-T H.264.1, with 16,645 slices |

**No contract says that a value is the one that was sent**. Only the comparisons do. **The Rust is tested** on [recorded inputs](mir/cases.txt): it, Rattle's interpreter and kodecs agree in debug, release and AddressSanitizer ([only built](../../docs/testing.md#which-tests-run-on-32-bits) for wasm32 and armv7). Miri takes [some](../../docs/testing.md#which-cases-miri-runs).

By `swole`, in instructions:

| | kodecs | Port |
|---|---|---|
| H.264, all units of a [progressive stream](https://github.com/moq-dev/kodecs/tree/17f1035e79815a7bc54e1acd9493c00362af6ce7/kodecs-h264/tests/data), 40 frames | 542,875 | 189,849 |
| An interlaced one with 4:2:2, 6 frames | 128,043 | 38,324 |
| A 1080i broadcast's headers | 947,023 | 610,828 |
| Small slices, 5 frames | 41,259 | 17,944 |

Most of what kodecs takes longer for in H.264 is finding start codes, unescaping and Exp-Golomb codes.

The structs are plain in Rust, with public fields. What differs from kodecs:

- **A slice comes without its parameter sets**, which kodecs shares by `Arc`. A caller asks `Parser::sps` and `Parser::pps`, which copy them.
- `Parser::next` and `Nalu::next` give back the rest of the stream, instead of moving the caller's slice. `unescape_prefix` says with a `bool` whether it got to the end.
- `Error` has only what these functions give, and `Debug` prints some fields in another order.
- Not ported: the writers and the bit reader's public functions. So CAVLC and CABAC still read with kodecs' own.
