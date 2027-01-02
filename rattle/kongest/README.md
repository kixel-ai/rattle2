# kongest

<!-- proven -->
| Claim | How we know |
|---|---|
| [`kongest`](#kongest), our port of moq's congestion control, never panics, overflows or reads out of bounds | **Proven** by Rattle, about its 64-bit MIR, [in detail](#kongest) |
<!-- /proven -->

This library stays here as an internal dependency of `kuic_*` and [`webrtc_rate`](../webrtc_rate). On x86-64 and ARM64 Linux, `just prove --check` checks the proofs of those crates and their dependencies. `just stand-ins` records the answers of the two stand-ins and tests them against the original Rust crates.

| Claim | How we know |
|---|---|
| No function in [`kongest`](src) panics, overflows, divides by zero or indexes out of bounds, and no float operator gives a NaN | **Proven** by Rattle, for its 64-bit MIR on x86-64 Linux |
| Every function in it ends, except `clone_box`, which copies a controller behind a `dyn` | **Proven** |
| BBR3's window is never below 4 datagrams, nor CUBIC's below 2. BBR3's send quantum is 1,200 bytes to 64 KiB | **Proven** |
| A bucket never holds more than its burst, and holds no credit while it is in debt. At a given rate, a packet only leaves once all before it are paid for. The time to earn some bytes is rounded up, by less than a nanosecond | **Proven** |
| The pinned external [`kio::clock::Instant`](https://github.com/moq-dev/moq/tree/9dd3241656edb30e1981e8c5eaa56519959e6092/rattle/kio) and local [`rand_pcg`](../rand_pcg) stand in for the real crates | **Tested** against them on [557 calls](../../parity/stand_ins.txt). Three planted mistakes all fail that test |
| BBR3 and CUBIC are good congestion controllers | Neither |

A few things differ from moq's code. The struct that holds each bandwidth, gain or time also states how large it can be, which is what rules out a NaN. Many counters saturate where moq's would panic in a debug build. CUBIC takes an MTU of 0 as 1. Its cube root is the nearest float, where Rust's depends on the platform. `lab`'s controllers aren't ported. Unlike moq's code, the port keeps what several packets or ACKs would work out again: the pacing rate in whole bytes, the burst, the bytes a delayed ACK may hold back, and CUBIC's curves.

## Inside moq (historical)

At [`e54eebe`](https://github.com/moq-dev/moq/tree/e54eebe875009541acfb8c8ca45a0dfe40c4c987), all 2,594 debug tests passed with the translated controllers running alongside moq's own. That comparison only tested the translation. moq kept its Rust implementation, and we retired the standalone Rust facade, comparison harness and drift tracking for `kongest`.
