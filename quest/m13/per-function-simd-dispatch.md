# [M] Replace crate-wide avx2 duplication with per-function SIMD dispatch and scalarization diagnostics

## Goal

Stop crate-wide `avx2 = true` from cloning cold non-vector code across an entire crate so parser crates that call SIMD leaves (such as `kodecs_h264`, `kodecs_h265`, and `moq_mux_core` calling `rbsp::start_code::find`) get runtime AVX2+FMA dispatch without doubling binary size or compile time, add SSSE3/SSE4.1 register lowering and native 256-bit AVX2 widen/narrow where measured faster, and add a `snek rs inspect --scalar-fallbacks` diagnostic that reports every MIR vector op falling back to scalar loops on a target.

Non-goals: adding AVX-512 dispatch (previously retired), changing Rattle's MIR semantics, or introducing silent behavior changes across register sets.

## Plan

Decided 2026-12-25:
- ✅ Build per-function SIMD dispatch on top of `rattle-ir`'s `EffectTable` (`EffectFlags::USES_SIMD`) after [`mir2rs-on-rattle-ir`](/quest/m13/mir2rs-on-rattle-ir.md) lands rather than duplicating analysis inside `mir2rs/src/fold.rs`'s legacy text rewriter (rejected: hacking per-function cloning into `fold.rs` right before `mir2rs-on-rattle-ir` deletes it).
- ✅ Outline runtime AVX2+FMA dispatch at minimal `USES_SIMD` leaf/boundary functions (with an optional `[rs] avx2_roots = [...]` override when a caller wants whole-export dispatch to avoid per-iteration dispatch overhead, as in `h264_transform`/`h264_mc_spike`), rather than always cloning from every top-level export down (rejected: keeping crate-wide `avx2 = true` all-or-nothing, which forced `kodecs_h264` and `kodecs_h265` to disable AVX2 entirely).
- ✅ Keep SSSE3/SSE4.1 as compile-time `target_feature`-gated tiers inside `mir2rs-rt`/`simd.rs` (accelerating builds targeting `x86-64-v2`+ without multiplying runtime dispatch copies), reserving runtime multiversioning for `AVX2+FMA` (rejected: emitting 4 runtime x86-64 dispatch copies per function, which bloats binaries).

Implementation:

- **Per-function AVX2+FMA dispatch via `EffectTable` ([`mir2rs/src/emit.rs`](/mir2rs/src/emit.rs), [`mir2rs/src/config.rs`](/mir2rs/src/config.rs), [`mir2rs/src/library.rs`](/mir2rs/src/library.rs)):**
  - Use `EffectTable` (`EffectFlags::USES_SIMD`) to distinguish hot vector subtrees from cold callers: when `avx2 = true`, emit `mod avx2` only for functions inside `USES_SIMD` subtrees (dispatching once at the boundary from non-SIMD callers into each `USES_SIMD` entry, or at explicit `[rs] avx2_roots` for tight export-level kernels) so cold parser/control-flow functions stay compiled once and `Library::join` no longer forces every crate in a multi-crate library to double its non-SIMD exports.
  - Enable `avx2 = true` on `kodecs_h264` (and `kodecs_h265` if still in tree) and verify via `just size` and `just rs-bench` that binary growth stays bounded to the SIMD leaves while start-code scanning gets AVX2 speedups.
- **Missing x86-64 register ops in [`mir2rs/src/simd.rs`](/mir2rs/src/simd.rs) (or `mir2rs-rt/src/simd.rs`):**
  - When `target_feature = "ssse3"` / `"sse4.1"` is enabled at compile time (and in `Avx2`), lower `look_up` (`_mm_shuffle_epi8`), `Mul` on `I32 | U32` (`_mm_mullo_epi32`), `Min`/`Max` on `I8 | U16 | I32 | U32`, and `Eq` on `I64 | U64` (`_mm_cmpeq_epi64`) instead of falling back to scalar loops.
  - Implement native 256-bit AVX2 `widen` (`_mm256_cvtepu8_epi16`, `_mm256_cvtepi8_epi16`, `_mm256_cvtepu16_epi32`, `_mm256_cvtepi16_epi32`) where benchmarked faster than 128-bit split + `kept()` `asm!` barriers on `h264_transform`, `h264_mc_spike`, and `wire_simd` (keep only changes that win on `just rs-bench`).
- **Loud SIMD scalarization diagnostics ([`mir2rs/src/body.rs`](/mir2rs/src/body.rs), [`snek/src/rs/inspect.rs`](/snek/src/rs/inspect.rs)):**
  - Record each MIR vector op that lowers to a scalar `core::array::from_fn` fallback (function name, MIR op, lane type, lane count, target register set) and expose it via `snek rs inspect --scalar-fallbacks CRATE` (and an optional `--fail-on-scalar` flag for kernel benchmarks/tests) so authors see immediately when a SIMD op silently scalarizes.
- **Verification (proven vs tested):**
  - **Proven:** only input 64-bit Rattle MIR. **Tested only:** `mir2rs` dispatch outlining, SSSE3/SSE4.1/AVX2 intrinsics, and scalarization diagnostics.
  - Verify bit-exact parity with Rattle's interpreter across debug, release, ASan, QEMU `no-avx2`/`no-fma`, `x86-64-v2` (SSE4.1), AVX2+FMA, NEON, `simd128`, and `--cfg mir2rs_scalar`.
  - Verify via assembly tests ([`mir2rs/tests/sets.rs`](/mir2rs/tests/sets.rs)) that `avx2` parser crates emit `%ymm` inside `rbsp::start_code::find` without duplicating cold parser functions, and benchmark `h264_transform`, `h264_mc_spike`, `wire_simd`, `rbsp`, and `kodecs_h264` with `just rs-bench` and `just size`.
  - Run `just ci`.

## Required

- [Migrate mir2rs onto rattle-ir's shared middle-end and sever snek-ffi from mir2rs](/quest/m13/mir2rs-on-rattle-ir.md) - provides `EffectTable` and removes `mir2rs/src/fold.rs` duplication before changing AVX2 dispatch

## Related

- [Fuse clamp-narrow and rounding-average SIMD ops in mir2rs and add dual-plane H.264 chroma](/quest/m9/consumer-seams/h264-mc-simd-fusion.md) - earlier `m9` SIMD fusion work
- [Retire kodecs_h265 and rbsp shadow ports after kodecs graduation](/quest/m9/graduate/retire-kodecs-h265.md) - graduated `kodecs` crates benefit directly once updated to the new `snek`
