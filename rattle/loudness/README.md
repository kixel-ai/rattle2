# Loudness, and the low-level helpers

<!-- proven -->
| Claim | How we know |
|---|---|
| [`loudness`](#loudness-and-the-low-level-helpers), the decibels and gains of a sound compressor, never panics or goes out of bounds, and always ends | **Proven** by Rattle, about its MIR, [in detail](#loudness-and-the-low-level-helpers) |
<!-- /proven -->

Two loops gained from Rattle's less known helpers. [`loudness`](src/levels.rt) has the decibels and gains that [moq-audio's compressor](https://github.com/moq-dev/moq/blob/da3c0153f2554a0b0aa4e2e6bf4fc0e09675f284/rs/moq-audio/src/filter/dynamics.rs#L174) works out for each sample. Nothing calls it yet, and it is only worth it on a CPU with FMA. The other is the search for start codes in [`rbsp`](https://github.com/moq-dev/kodecs/tree/b1bdd46b74bd151ac62ec91a73fdcd7dbb747470/rattle/rbsp), which is now kodecs' own. [What we measured of it](https://github.com/kixel-ai/snek/blob/65bdc95e46fbc5c814e98677200a03c19e1af860/rattle/rbsp/README.md#a-start-code-and-the-low-level-helpers) is from when it was here.

| Claim | How we know |
|---|---|
| It never panics, overflows or reads out of bounds, and it ends | **Proven** |
| Each logarithm and power is one of the two floats around the true value | **Proven** in Rattle's `core`. We prove nothing of the product around it |
| The Rust does what Rattle's interpreter does | **Tested** on 13 recorded inputs, and against `f64` maths on 2,000 lengths, only on 64-bit hosts |

Instructions, and the median time of five runs, on a shared Xeon 6973P-C:

| | SSE2 | AVX2 | AVX2 and FMA | By hand, in a build for any x86-64 |
|---|---:|---:|---:|---:|
| Decibels of 480 samples | 65,319, 10,640 ns | 60,821, 10,912 ns | **3,418, 406 ns** | `log10`: 29,456, 2,376 ns |
| Gains of 480 levels | 43,416, 7,922 ns | 41,774, 7,971 ns | **2,491, 235 ns** | `powf`: 36,536, 3,534 ns |

- **`*_faithful` needs FMA.** Without it each `mul_add` of a lane is a call to libm, which is 2 to 4 times slower than `log10` and `powf` themselves. A build for any x86-64 [picks it as it runs](../../docs/simd.md#avx2-and-fma-in-a-build-for-any-x86-64), so only a CPU without it has the slow ones.
- **ARM64 always has it.** There the default build takes 884 ns for the decibels and 559 ns for the gains, against 4,608 ns and 4,081 ns with musl's `log10` and `powf`, on Azure's Neoverse V3.
- **No 32-bit target can build it, wasm32 included.** Rattle proves its MIR for 64 bits, where `core`'s `*_faithful` on lanes uses `usize::MAX`. `mir2rs` refuses a number that doesn't fit, so a browser can't have these loops.
- **An `asm fn` gained nothing** for the start codes. [The same search in AVX2 by hand](https://github.com/kixel-ai/snek/blob/adc3fb55dae9e1c1d8718bcff135cd8162edac14/rattle/start_code_asm/src/main.rt) is **proven** to meet the contract of the `Simd` one. It runs 12 instructions for 32 places and not 16, but takes 1,275 ns for 30,000 bytes, and `Simd` 1,150 ns in the same executable. Rattle now records the routine and reference bodies in the MIR verdict. That verdict says nothing about a translation to another architecture.

[The guide](../GUIDE.md#cores-low-level-helpers) says which of the other helpers are worth it. `just rs-bench loudness --wall` repeats the last two columns, but for picking the registers.

[`width`](src/width.rt) has nothing to do with sound. Nothing calls it: it has each way to write a width that Rattle folds to 64 bits, for a **test** that [the package records them](../../docs/proving.md#the-package-of-a-crate). [`vary`](src/vary.rt) has types whose lifetimes vary in each way, for a **test** of what the package says of them.
