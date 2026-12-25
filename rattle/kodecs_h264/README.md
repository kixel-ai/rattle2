# H.264 and Opus

<!-- proven: opus_range -->
| Claim | How we know |
|---|---|
| [kodecs' H.264 parser and its Opus range decoder](#h264-and-opus), `kodecs_h264` and `opus_range`, never panic, overflow or read out of bounds, whatever the bytes, and always end | **Proven** by Rattle, about their MIR |
| They read the same as kodecs' own | **Tested**, [in detail](#h264-and-opus) |
<!-- /proven -->

What kodecs' decoders of H.264 and Opus read first of a stranger's bits, from kodecs at [`17f1035`](https://github.com/moq-dev/kodecs/tree/17f1035e79815a7bc54e1acd9493c00362af6ce7). [`kodecs_h264`](src) is all that `kodecs-h264` parses before a slice's macroblocks: NAL units, parameter sets and slice headers. [`opus_range`](../opus_range/src/decoder.rt) is the decoder of `kodecs-opus`'s range coder. The rest of both decoders stays in Rust, and is not proven. H.264 and H.265 share [one reader of bits](../rbsp/src).

| Claim | How we know |
|---|---|
| Every function ends, and none panics, overflows, or reads out of bounds, whatever the bytes and the calls | **Proven** by Rattle, for `usize` of 32 and 64 bits. The standard library below it is only proven for x86-64 Linux |
| Every SPS, PPS and slice header that [`Parser`](src/parser.rt) gives has its sizes within [what a decoder relies on](specs/Lib.antt): a picture and its decoded picture buffer fit the level (or level 6.2, if the standard has no such level), a crop leaves something, a slice starts in the picture of the SPS that the parser has for it, each of its lists has up to 32 references, and it has as many weights as references | **Proven** |
| Opus's range is above 2^23 after every call, so it is never 0, and a table's symbol is an index of the table | **Proven**, for any table and any calls |
| A read past either end of an Opus frame gives zeros, as [RFC 6716](https://www.rfc-editor.org/rfc/rfc6716#section-4.1) says | **Proven** of [the two functions](../opus_range/src/decoder.rt) that take a byte from it. That a symbol is then what it would be with zeros there is **tested** |
| Both answer as kodecs' own do, errors included | **Tested** by [`just parity kodecs_h264 opus_range`](../../parity/kodecs_syntax/src): once 430,000 H.264 streams, mutated from kodecs' fixtures or made up, and 18 million scripts of calls to the range decoder, and 100,000 of each in every run. `just kodecs-syntax-streams` compares all units of kodecs' 99 conformance streams from ITU-T H.264.1, with 16,645 slices |
| kodecs-opus decodes the same with our range decoder in it | **Tested** by [`just opus-range`](../../generated/opus_range/kodecs.sh): all of its tests pass in debug, release and AddressSanitizer |

**No contract says that a value is the one that was sent**, for H.264 or Opus. Only the comparisons do. **The Rust is tested** on 549 recorded inputs: it, Rattle's interpreter and kodecs agree in debug, release and AddressSanitizer ([only built](../../docs/testing.md#which-tests-run-on-32-bits) for wasm32 and armv7). Miri takes some of the short ones.

By `swole`, in instructions:

| | kodecs | Port |
|---|---|---|
| H.264, all units of a [progressive stream](https://github.com/moq-dev/kodecs/tree/17f1035e79815a7bc54e1acd9493c00362af6ce7/kodecs-h264/tests/data), 40 frames | 542,875 | 189,849 |
| An interlaced one with 4:2:2, 6 frames | 128,043 | 38,324 |
| A 1080i broadcast's headers | 947,023 | 610,828 |
| Small slices, 5 frames | 41,259 | 17,944 |
| All of kodecs-opus, SILK in wide band | 37,978,397 | 37,284,795 (-1.8%) |
| Hybrid in full band | 66,070,410 | 65,357,715 (-1.1%) |
| CELT in full band, stereo | 74,187,286 | 74,353,683 (+0.2%) |
| The same with losses | 74,427,162 | 74,579,966 (+0.2%) |

Most of what kodecs takes longer for in H.264 is finding start codes, unescaping and Exp-Golomb codes.

The structs are plain in Rust, with public fields. What differs from kodecs:

- **A slice comes without its parameter sets**, which kodecs shares by `Arc`. A caller asks `Parser::sps` and `Parser::pps`, which copy them.
- `Parser::next` and `Nalu::next` give back the rest of the stream, instead of moving the caller's slice. `unescape_prefix` says with a `bool` whether it got to the end.
- `Error` has only what these functions give, and `Debug` prints some fields in another order.
- The range decoder's `decode`, `icdf`, `uint` and `bits` give `None` where kodecs panics on a wrong table or total. How many bits were read counts modulo 2^32.
- Not ported: the writers, the range encoder, and the bit reader's public functions. So CAVLC and CABAC still read with kodecs' own.
