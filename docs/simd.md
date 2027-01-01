# Kernels on vectors

<!-- proven: wire_simd -->
| Claim | How we know |
|---|---|
| [`wire_simd`](../rattle/wire_simd/src/main.rt) reads QUIC varints and applies repeating masks with `Simd`, matching its scalar implementations | **Proven** by Rattle, about its MIR |
| The vectors become the expected SSE2, AVX2, NEON and `simd128` instructions | **Tested** by the backend and assembly tests |
<!-- /proven -->

`wire_simd` reads runs of QUIC varints and XORs bytes with a repeating four-byte key. The vector and scalar implementations share contracts, and the recorded interpreter cases exercise both paths. Its `blend` helper tests clamping and averaging byte lanes.

| Claim | How we know |
|---|---|
| No kernel panics, overflows or reads out of bounds, and each ends (`#![never_panics]`, `#![total]`) | **Proven** |
| A run of varints has as many values as fit and stops only at the end of either slice | **Proven** by `ReadsAll` |
| A mask changes each byte by the matching key byte | **Proven** by `masked` |
| `blend` clamps and averages each byte sample | **Proven** by `blended` |
| The Rust answers match Rattle's interpreter on each register set | **Tested** in the replay, scalar, SIMD and sanitizer suites |
| The generated instructions use the expected vector operations | **Tested** by [the assembly checks](../mir2rs/tests/sets.rs) on x86-64 and ARM64 |

**Rattle's proof says nothing about the instructions.** They are tested by `mir2llvm`, `mir2rs`, LLVM and the target runtimes.

## AVX2 and FMA in a build for any x86-64

With `avx2 = true` in the `[rs]` of [a crate's `snek.toml`](proving.md#a-crates-snektoml), `mir2rs` writes each export that reaches a vector or a `mul_add` twice, with all that it calls. One copy targets the build's own registers, and the other has `#[target_feature(enable = "avx2,fma")]`. The export picks one at each call. A build without those features and other architectures have no second copy.

For parsers and other slice-heavy code, `avx2 = "leaves"` places the dispatch at the first function that reaches a SIMD operation. `avx2-roots` can move that check outside a loop. Each path must name a function reached from an eligible export.

| Claim | How we know |
|---|---|
| Both copies give what Rattle's interpreter gives | **Tested** on recorded inputs in debug, release and AddressSanitizer |
| A CPU without AVX2 or FMA never reaches the second copy | **Tested** with the no-AVX2 and no-FMA targets |
| The second copy has vector instructions and the first has none | **Tested** by [assembly checks](../mir2rs/tests/sets.rs) for `wire_simd` and `loudness` |
