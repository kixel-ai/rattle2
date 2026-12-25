# kodecs' parsers

<!-- proven: kodecs_rtmp_wire -->
| Claim | How we know |
|---|---|
| [kodecs' H.265 and RTMP parsers](#kodecs-parsers), `kodecs_h265` and `kodecs_rtmp_wire`, never panic, overflow or read out of bounds, whatever the bytes, and always end | **Proven** by Rattle, about their MIR |
| They read the same as kodecs' own | **Tested**, [in detail](#kodecs-parsers) |
<!-- /proven -->

Two parsers of [kodecs](https://github.com/moq-dev/kodecs) at [`17f1035`](https://github.com/moq-dev/kodecs/tree/17f1035e79815a7bc54e1acd9493c00362af6ce7) that read what a stranger sends: [`kodecs_h265`](src), for NAL units, parameter sets and slice headers, and [`kodecs_rtmp_wire`](../kodecs_rtmp_wire/src), for RTMP's handshake, chunks and AMF0, without its sessions.

| Claim | How we know |
|---|---|
| Every function ends, and none panics, overflows, or reads out of bounds, whatever the bytes | **Proven** by Rattle, for `usize` of 32 and 64 bits. The standard library below it is only proven for x86-64 Linux |
| AMF0 containers nest at most 64 deep, and so does our recursion | **Proven.** How much stack that takes isn't |
| A peer's unfinished RTMP messages promise at most 64 MiB, on at most 256 chunk streams | **Proven**, as invariants of [`Decoder`](../kodecs_rtmp_wire/src/chunk.rt) |
| Both read the same as kodecs' own, errors included | **Tested** by [`just parity kodecs_h265 kodecs_rtmp_wire`](../../parity/kodecs/src): once 63 million RTMP inputs and a million H.265 streams, and 100,000 of each in every run, both mutated from kodecs' own fixtures and made up |
| AMF0 that was decoded once reads again without an error, and the distances between pictures fit in 32 bits | **Tested.** If not, it is an error and no panic |

**The Rust is tested** on 504 recorded inputs, with kodecs' H.265 fixtures and RTMP captures among them: it, Rattle's interpreter and kodecs' own crates give the same answers in debug, release and AddressSanitizer ([only built](../../docs/testing.md#which-tests-run-on-32-bits) for wasm32 and armv7). Miri takes some of the short ones.

A few things differ from kodecs:

- An H.264 or H.265 payload of over 256 MiB is refused, so that a bit's position fits in 32 bits. Only an H.265 slice may be longer.
- An H.265 slice has its first 256 bytes unescaped, and twice as many each time that its header goes on. So a header's length, and not its slice's, bounds what is allocated. Finding slice data after the header reads on in place, up to the first byte that isn't zero.
- An SPS that comes again always has its PPSs read again, where kodecs compares it first. The result is the same.
- RTMP's decoder waits for a whole chunk header, so an unfinished one counts towards the 64 MiB that can wait to be read.
- A caller passes in the handshake's random numbers, and a message copies its data.
- AMF0 is written to the caller's buffer, so an error leaves what came before it there. kodecs then returns nothing.
- In Rust, the H.265 structs are plain and have kodecs' own fields, but a `Pps` comes without its SPS, which kodecs shares by `Arc`. `Parser::vps`, `sps` and `pps` give copies. `Sps::visible_rectangle` and `max_dpb_size` take the SPS by value, as `mir2rs` doesn't lend MIR a struct with a `Vec` of structs.
