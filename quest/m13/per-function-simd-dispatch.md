# [M] Add leaf-outlined AVX2 dispatch, SSSE3/SSE4.1 register ops, and SIMD scalarization diagnostics

## Goal

Let parser crates that call SIMD leaves (such as `kodecs_h264`, `kodecs_h265`, and `moq_mux_core` calling `rbsp::start_code::find`) opt into runtime AVX2+FMA dispatch without cloning cold non-vector parser code, add compile-time SSSE3/SSE4.1 register lowering and native 256-bit AVX2 widen where measured faster, and add a `snek rs inspect --scalar-fallbacks` diagnostic reporting every MIR vector op falling back to scalar loops on a target.

Non-goals: changing default whole-export behavior for existing `avx2 = true` SIMD kernels (`h264_transform`, `h264_mc_spike`, `wire_simd`, `rbsp`, `loudness`), adding AVX-512 dispatch (previously retired), or changing Rattle's MIR semantics.

## Plan

Decided 2026-12-25:
- ✅ Build leaf-outlined SIMD dispatch on **non-transitive** pre-`settle` per-function flags (`own_effects(id)` alongside settled transitive `effects[id]`) in [`rattle-ir/src/mono/effects.rs`](/rattle-ir/src/mono/effects.rs) after [`mir2rs-on-rattle-ir`](/quest/m13/mir2rs-on-rattle-ir.md) lands, because `EffectFlags::USES_SIMD` after `settle` is transitive and marks every parser caller of `rbsp::start_code::find` (rejected: dispatching at transitive `USES_SIMD` boundaries, which still clones the entire parser chain; rejected: hacking per-function cloning into `mir2rs/src/fold.rs` right before `mir2rs-on-rattle-ir` deletes it).
- ✅ Keep `avx2 = true` as whole-export dispatch (preserving zero regression on tight vector kernels like `h264_transform`/`h264_mc_spike`) and add opt-in leaf-outlined dispatch (`avx2 = "leaves"`, plus optional `avx2_roots = [...]` for explicit dispatch boundaries) that clones only functions whose `own_effects` has `USES_SIMD` (plus their transitive callees) while leaving cold non-SIMD callers compiled once (rejected: replacing `avx2 = true` globally, which risks moving runtime dispatch checks inside hot loops of tight SIMD kernels).
- ✅ Keep SSSE3/SSE4.1 as compile-time `target_feature`-gated tiers inside `mir2rs-rt`/`simd.rs` (accelerating `x86-64-v2`+ builds without multiplying runtime dispatch copies), reserving runtime multiversioning for `AVX2+FMA` (rejected: emitting 4 runtime x86-64 dispatch copies per function, which bloats binaries).

Implementation:

- **Non-transitive `own_effects` in [`rattle-ir/src/mono/effects.rs`](/rattle-ir/src/mono/effects.rs):**
  - Preserve each `MonoFuncId`'s pre-`settle` `own` `EffectFlags` alongside its settled transitive `EffectFlags` (`own_effects(id)` vs `effects[id]`), so backends can identify exact functions whose own locals (`Type::Simd`) or bodies (`Statement::Vector`) use SIMD (such as `rbsp::start_code::find`) without pulling in cold non-SIMD callers (`nal::split_annex_b`, `Nalu::next`).
- **Leaf-outlined AVX2+FMA dispatch ([`mir2rs/src/emit.rs`](/mir2rs/src/emit.rs), [`mir2rs/src/config.rs`](/mir2rs/src/config.rs), [`mir2rs/src/library.rs`](/mir2rs/src/library.rs), [`snek/src/manifest.rs`](/snek/src/manifest.rs)):**
  - Extend `[rs] avx2` to accept `false`, `true` (existing whole-export dispatch), or `"leaves"` (leaf-outlined dispatch: enter `mod avx2` at each call from a non-direct-SIMD caller to a function whose `own_effects` has `USES_SIMD`, or at explicit `[rs] avx2_roots = [...]` entries, cloning only those entry functions and their transitive callees into `mod avx2` so calls inside `mod avx2` stay inside `mod avx2` without re-dispatching while cold non-SIMD callers compile once).
  - Preserve per-crate dispatch mode cleanly in `Library::join` so joining a leaf-outlined crate with a non-SIMD crate does not double unrelated exports.
  - Enable `avx2 = "leaves"` on `kodecs_h264` (and `kodecs_h265` if still in tree) and verify via `just size` and `just rs-bench` that binary growth stays bounded to SIMD leaves while start-code scanning gets AVX2 speedups.
- **Missing x86-64 register ops in [`mir2rs/src/simd.rs`](/mir2rs/src/simd.rs) (or `mir2rs-rt/src/simd.rs`):**
  - When `target_feature = "ssse3"` / `"sse4.1"` is enabled at compile time (and in `Avx2`), lower `look_up` (`_mm_shuffle_epi8`), `Mul` on `I32 | U32` (`_mm_mullo_epi32`), `Min`/`Max` on `I8 | U16 | I32 | U32`, and `Eq` on `I64 | U64` (`_mm_cmpeq_epi64`) instead of falling back to scalar loops.
  - Implement native 256-bit AVX2 `widen` (`_mm256_cvtepu8_epi16`, `_mm256_cvtepi8_epi16`, `_mm256_cvtepu16_epi32`, `_mm256_cvtepi16_epi32`) where benchmarked faster than 128-bit split + `kept()` `asm!` barriers on `h264_transform`, `h264_mc_spike`, and `wire_simd` (keep only changes that win on `just rs-bench`).
- **Loud SIMD scalarization diagnostics ([`mir2rs/src/body.rs`](/mir2rs/src/body.rs), [`snek/src/rs/inspect.rs`](/snek/src/rs/inspect.rs)):**
  - Record each MIR vector op that lowers to a scalar `core::array::from_fn` fallback (function name, MIR op, lane type, lane count, target register set) and expose it via `snek rs inspect --scalar-fallbacks CRATE` (plus an optional `--fail-on-scalar` flag for kernel tests/benchmarks) so authors see immediately when a SIMD op silently scalarizes.
- **Verification (proven vs tested):**
  - **Proven:** only input 64-bit Rattle MIR. **Tested only:** `rattle-ir` direct-effect tracking, `mir2rs` leaf-outlined dispatch, SSSE3/SSE4.1/AVX2 intrinsics, and scalarization diagnostics.
  - Verify bit-exact parity with Rattle's interpreter across debug, release, ASan, QEMU `no-avx2`/`no-fma`, `x86-64-v2` (SSE4.1), AVX2+FMA, NEON, `simd128`, and `--cfg mir2rs_scalar`.
  - Verify via assembly tests ([`mir2rs/tests/sets.rs`](/mir2rs/tests/sets.rs)) that `avx2 = "leaves"` parser crates emit `%ymm` inside `rbsp::start_code::find` while keeping cold parser functions single-copy, and benchmark `h264_transform`, `h264_mc_spike`, `wire_simd`, `rbsp`, and `kodecs_h264` with `just rs-bench` and `just size`.
  - Run `just ci`.

## Required

- [Migrate mir2rs onto rattle-ir's shared middle-end and sever snek-ffi from mir2rs](/quest/m13/mir2rs-on-rattle-ir.md) - provides `EffectTable` and removes `mir2rs/src/fold.rs` duplication before changing AVX2 dispatch

## Related

- [Fuse clamp-narrow and rounding-average SIMD ops in mir2rs and add dual-plane H.264 chroma](/quest/m9/consumer-seams/h264-mc-simd-fusion.md) - earlier `m9` SIMD fusion work
- [Retire kodecs_h265 and rbsp shadow ports after kodecs graduation](/quest/m9/graduate/retire-kodecs-h265.md) - graduated `kodecs` crates benefit directly once updated to the new `snek`
