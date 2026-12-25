# A start code, and the low-level helpers

<!-- proven: loudness -->
| Claim | How we know |
|---|---|
| [`rbsp`](#a-start-code-and-the-low-level-helpers) finds the first `0 0 1` of a buffer with `Simd`, 32 places at a time | **Proven** by Rattle, about its MIR, [in detail](#a-start-code-and-the-low-level-helpers) |
| [`loudness`](#a-start-code-and-the-low-level-helpers), the decibels and gains of a sound compressor, never panics or goes out of bounds, and always ends | **Proven** by Rattle, about its MIR, [in detail](#a-start-code-and-the-low-level-helpers) |
<!-- /proven -->

Two loops gained from Rattle's less known helpers. [`rattle/rbsp`](src/start_code.rt) searches for `0 0 1`, which starts each unit of H.264 and H.265. `kodecs_h264`, `kodecs_h265` and `moq_mux_core` [all find their units by it](#whole-streams). [`rattle/loudness`](../loudness/src/levels.rt) has the decibels and gains that [moq-audio's compressor](https://github.com/moq-dev/moq/blob/da3c0153f2554a0b0aa4e2e6bf4fc0e09675f284/rs/moq-audio/src/filter/dynamics.rs#L174) works out for each sample. Nothing calls that one yet, and it is only worth it on a CPU with FMA.

| Claim | How we know |
|---|---|
| Neither panics, overflows or reads out of bounds, and both end | **Proven** |
| **`find` gives the first place where `0 0 1` begins,** or `None` if there is none | **Proven** ([`IsFirstCode`](specs/Lib.antt)) |
| Each logarithm and power is one of the two floats around the true value | **Proven** in Rattle's `core`. We prove nothing of the product around it |
| The Rust does what Rattle's interpreter does | **Tested** on 88 and 39 inputs, against `memchr` on 100,000 random buffers, [fewer in debug and on 32 bits](../../docs/testing.md#which-tests-run-on-32-bits), and against `f64` maths on 2,000 lengths. The search runs on wasm32, armv7 and each set of vector registers too, and `loudness` only on 64-bit hosts |

Instructions, and the median time of five runs, on a shared Xeon 6973P-C. "Loop" is what `moq_mux_core` had, and moq calls [`memchr`](https://github.com/BurntSushi/memchr), which picks AVX2 as it runs:

| | SSE2 | AVX2 | AVX2 and FMA | By hand, in a build for any x86-64 |
|---|---:|---:|---:|---:|
| Start code after 30,000 bytes | 23,534, 1,476 ns | 13,229, 1,165 ns | the same | loop: 110,375, 6,631 ns; `memchr`: 9,817, 899 ns |
| After 1,200 bytes | 1,034, 75 ns | 629, 59 ns | the same | loop: 4,463, 291 ns; `memchr`: 805, 70 ns |
| After 24 bytes | 124, 7 ns | 126, 8 ns | the same | loop: 129, 8 ns; `memchr`: 316, 38 ns |
| None in 30,000 bytes of 1 | 23,523, 1,757 ns | 13,218, 1,102 ns | the same | loop: 130,036, 8,608 ns; `memchr`: 9,774, 942 ns |
| Decibels of 480 samples | 65,319, 10,640 ns | 60,821, 10,912 ns | **3,418, 406 ns** | `log10`: 29,456, 2,376 ns |
| Gains of 480 levels | 43,416, 7,922 ns | 41,774, 7,971 ns | **2,491, 235 ns** | `powf`: 36,536, 3,534 ns |

- **`*_faithful` needs FMA.** Without it each `mul_add` of a lane is a call to libm, which is 2 to 4 times slower than `log10` and `powf` themselves. A build for any x86-64 [picks it as it runs](../../docs/simd.md#avx2-and-fma-in-a-build-for-any-x86-64), so only a CPU without it has the slow ones.
- **ARM64 always has it.** There the default build takes 884 ns for the decibels and 559 ns for the gains, against 4,608 ns and 4,081 ns with musl's `log10` and `powf`, on Azure's Neoverse V3. The start code after 30,000 bytes takes 2,641 ns, the loop 6,316 ns, and `memchr` 1,486 ns.
- **No 32-bit target can build it, wasm32 included.** Rattle proves its MIR for 64 bits, where `core`'s `*_faithful` on lanes uses `usize::MAX`. `mir2rs` refuses a number that doesn't fit, so a browser can't have these loops.
- **An `asm fn` gained nothing.** [The same search in AVX2 by hand](https://github.com/kixel-ai/rattle2/blob/adc3fb55dae9e1c1d8718bcff135cd8162edac14/rattle/start_code_asm/src/main.rt) is **proven** to meet the contract of the `Simd` one. It runs 12 instructions for 32 places and not 16, but takes 1,275 ns for 30,000 bytes, and `Simd` 1,150 ns in the same executable. Native Rattle assumes AVX2 and FMA, so its `Simd` has both already. Rattle also can't write a program with an `asm fn` to a file of MIR, so `just prove` fails on it.
- **`find_byte` alone is a trap.** A search for each 1 takes 21,920 instructions for the 30,000 random bytes, but 779,994 if all are 1, which is 6 times the loop's.

[The guide](../GUIDE.md#cores-low-level-helpers) says which of the other helpers are worth it. `just rs-bench rbsp loudness --wall` repeats its last two columns, but for picking the registers, and [an older commit](https://github.com/kixel-ai/rattle2/blob/adc3fb55dae9e1c1d8718bcff135cd8162edac14/generated/kernels/benches/helpers.rs) has the experiments that we didn't keep.

## Whole streams

Both readers had a loop over bytes that skips three at a time: `split` in `rbsp`, and `next_unit` in `moq_mux_core`. Cycles of the search for each 100 of that loop, to read all units of a stream:

| | SSE2 | AVX2 | ARM64 | `simd128` | wasm32 without it |
|---|---:|---:|---:|---:|---:|
| **`split`**, a keyframe of 60,000 bytes | 25 | 22 | 73 | 29 | 218 |
| A frame of 1,200 bytes | 35 | 36 | 80 | 38 | 222 |
| Frames of 20 to 275 bytes, each after a delimiter | 65 | 64 | 94 | 59 | 174 |
| Units of 1 to 4 bytes | 67 | 68 | 120 | 76 | 144 |
| Units of 1 byte | 221 | 225 | 313 | 166 | 313 |
| 30,000 bytes of `0 0 1` | 64 | 73 | 91 | 99 | 109 |
| 30,000 bytes of `0 0 2` | 33 | 26 | 76 | 27 | 244 |
| 30,000 bytes of 1 | 13 | 12 | 42 | 30 | 196 |
| **`next_unit`**, a keyframe of 60,000 bytes | 19 | 12 | 10 | 18 | 144 |
| A frame of 1,200 bytes | 25 | 25 | 12 | 31 | 155 |
| Frames of 20 to 275 bytes, each after a delimiter | 66 | 64 | 28 | 45 | 139 |
| Units of 1 to 4 bytes | 88 | 90 | 141 | 65 | 121 |
| Units of 1 byte | 319 | 337 | 197 | 188 | 368 |
| 30,000 bytes of `0 0 1` | 91 | 80 | 126 | 213 | 422 |
| 30,000 bytes of `0 0 2` | 19 | 12 | 10 | 19 | 160 |
| 30,000 bytes of 1 | 20 | 15 | 42 | 18 | 148 |

Medians of three runs in turn, by `perf`, on a shared Core Ultra 7 270K, with wasm32 in wasmtime, and on a shared Neoverse V3. Cycles varied by up to half from run to run, and instructions by almost none.

- **False starts are the search's best case.** It tests 32 places for the same price whatever is in them, so no bytes without a code cost more than others. A peer's worst is many units: in 30,000 bytes, 10,000 empty ones take `next_unit` 80,000 to 470,000 cycles with vectors, from 0.8 to 2.1 times the loop's.
- **Many tiny units in a row are where the loop wins,** most when all are alike: the CPU then guesses each branch of the loop right, but has to wait for the place that the vectors give. That is about 26 cycles more for a unit at most. A real stream has one or two of those for each frame, so it stays without a loop of its own.
- **`split` looks at the front first,** since each unit but the first is right behind its code. Without that it took twice the cycles on small units.
- **Without vector registers it loses:** 1.4 to 2.2 times the loop's cycles on frames on wasm32, and we didn't time armv7. So [the .wasm for browsers](../../docs/rust2.md#other-languages) has `simd128` on. Another build for wasm32 needs `-Ctarget-feature=+simd128`, until [`mir2rs` can call a loop there](https://github.com/kixel-ai/rattle2/issues/239).
- **To compare only the third byte first** takes up to half off the cycles on frames with registers. But it takes 10 to 34% more on frames of 20 to 275 bytes, about a third more for `split` on small units on ARM64, and nearly twice as many without registers. So each block compares all three.

`just rs-bench rbsp` counts the instructions of both readers beside that loop on five such streams. Both gave the same answers as before on 4 million random ones, once. kodecs' own streams of H.264 take 2 to 14% fewer instructions to parse.
