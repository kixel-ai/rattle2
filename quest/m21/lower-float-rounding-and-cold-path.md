# [S] Lower IEEE float rounding ops and core::hint::cold_path in mir2rs and mir2llvm

## Goal

Once [`kixel-ai/rattle#155`](https://github.com/kixel-ai/rattle/issues/155) lands on `kixel-ai/rattle` `main`, thread scalar & SIMD IEEE-754 rounding ops (`round_ties_even`, `floor`, `trunc` on `f32`/`f64` and `Simd<f32, N>`/`Simd<f64, N>`) and `core::hint::cold_path()` through [`rattle/mirtext`](/rattle/mirtext), [`rattle-ir`](/rattle-ir), [`rattle-lower`](/rattle-lower), **`mir2rs`** (`mir2rs-rt/src/simd.rs` + scalar Rust), **`mir2llvm`**, and **`mir2llvm-tv`** — closing [#729](https://github.com/kixel-ai/snek/issues/729) and removing `kodecs-opus`'s 27-instruction software `float2int` penalty and serial `fcsel` chains.

Non-goals: adding non-IEEE rounding modes, relaxing NaN or `-0.0` semantics, or enabling unproved branch-weight assumptions that alter observable semantics.

## Plan

Decided 2026-12-30 (maintainer, `/quest-plan` 24h PR audit):
- ✅ Plan a `Waiting` `[S]` quest closing `#729` (blocked on `kixel-ai/rattle#155`) that lowers both scalar/SIMD IEEE float rounding and `cold_path` to native hardware instructions in **both** `mir2rs` (shipping `kodecs` on `crates.io` and `wasm32 +simd128`) and `mir2llvm` (rejected: `mir2llvm`-only lowering or leaving `#729` untriaged).

Steps once `Waiting` clears (if `[rattle].commit` in [`snek.toml`](/snek.toml) does not yet contain `#155`'s merge commit, bump `[rattle]` and rebuild/upload the three per-arch `stdlib` bundles with updated `manifest` hashes; if `kixel-ai/rattle#56` is already an ancestor, coordinate with [`lower-relaxed-atomics-and-fences.md`](/quest/m21/lower-relaxed-atomics-and-fences.md)):

1. **MIR serialization, IR decoding, and lowering (`rattle/mirtext`, `rattle-ir`, `rattle-lower`):**
   - Serialize and decode the new scalar/vector rounding ops (`round_ties_even`, `floor`, `trunc`) and `cold_path` hint across `rattle/mirtext/src/print.rt`, `rattle-ir`, and `rattle-lower` (updating `EffectFlags::USES_SIMD` and deduplication keys cleanly; refusing unknown ops by name).
2. **Native hardware lowering in `mir2rs` + `mir2rs-rt`:**
   - **Scalar:** lower directly to `f32::round_ties_even`, `f32::floor`, `f32::trunc` (and `f64` equivalents), compiling to single hardware instructions (`frintn`/`frintm`/`frintz` on AArch64, `roundss`/`roundsd` on SSE4.1+, `f32.nearest`/`floor`/`trunc` on `wasm32`).
   - **SIMD (`mir2rs-rt/src/simd.rs`):** lower to NEON `vrndnq_f32`/`vrndmq_f32`/`vrndq_f32` (and `f64`), SSE4.1/AVX2 `_mm_round_ps`/`_mm256_round_ps` (with scalar fallback when SSE4.1 is unavailable), and `wasm32 +simd128` `f32x4_nearest`/`floor`/`trunc` (and `f64x2_*`).
   - **`cold_path`:** emit a `#[cold] #[inline(never)] fn cold_path() {}` helper call matching Rust `core::hint::cold_path`.
3. **LLVM lowering & TV validation (`mir2llvm`, `mir2llvm-tv`):**
   - Lower rounding ops to `@llvm.roundeven.*`, `@llvm.floor.*`, `@llvm.trunc.*` (scalar and vector) and `cold_path` to a `cold` empty helper call (preserving exact semantics).
   - Add `mir2llvm-tv` operator-congruence / UF rules and negative controls for the new rounding intrinsics and `cold_path` no-op semantics.
4. **Verification (proven vs validated vs tested):**
   - **Proven:** 64-bit Rattle MIR contracts in `kixel-ai/rattle`.
   - **SMT-validated:** `just tv` on pre-`opt` LLVM IR for the new rounding and `cold_path` ops.
   - **Tested only:** differential parity against Rattle's interpreter on ties-to-even (`0.5`, `1.5`, `-0.5`, `-1.5`), `-0.0`, `±inf`, NaNs, and large integers across `x86_64`, `aarch64`, `wasm32 +simd128`, `miri`, and `just ci`.

## Waiting

- kixel-ai/rattle: add scalar and `Simd` `round_ties_even`, `floor`, `trunc`, and `core::hint::cold_path` ([`kixel-ai/rattle#155`](https://github.com/kixel-ai/rattle/issues/155)) on `kixel-ai/rattle` `main`. Check `gh issue view 155 --repo kixel-ai/rattle --json state,stateReason` is `CLOSED`/`COMPLETED` and confirm the new ops exist in `rattle/library/core/` on `kixel-ai/rattle` `main`.

## Closes

- [mir2rs & mir2llvm: lower IEEE float rounding ops (round_ties_even, floor, trunc) and core::hint::cold_path](https://github.com/kixel-ai/snek/issues/729)

## Related

- [Lower float SIMD comparisons to hardware instructions in mir2rs](/quest/m9/mir2rs-float-simd-comparisons.md) - sibling `kodecs-opus` float SIMD performance quest
- [Lower codec SIMD MIR ops and masked vector loads/stores in mir2llvm and mir2rs](/quest/m21/lower-codec-simd-and-masked-ops.md) - sibling codec SIMD lowering quest

## Hosts

- linux
- x86_64 - SSE4.1/AVX2 + `wasm32` parity and `mir2llvm-tv`
- aarch64 - NEON parity and bundle rebuild
- macos - rebuilds/uploads `aarch64-darwin` `stdlib` bundle if `[rattle].commit` bumps
