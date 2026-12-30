# [S] Consume proved kixel-ai/rattle noalias and inbounds MIR metadata in mir2rs

## Goal

Close [#728](https://github.com/kixel-ai/snek/issues/728) (paired with hardware `mir2rs` codec-SIMD lowering in [`lower-codec-simd-and-masked-ops.md`](/quest/m21/lower-codec-simd-and-masked-ops.md)) so [`mir2rs`](/mir2rs) consumes `kixel-ai/rattle`'s proved separation-logic `noalias` and `inbounds` MIR metadata on 64-bit targets — letting `rustc`/LLVM auto-vectorize and hoist pointer reloads across all 14 `moq-dev/kodecs` crates shipping to `crates.io` and `wasm32` (closing the profiled 5.7x `lpc_analysis_filter` / 1.9x FFT / `Output::write` reload gap against `opurs`).

Non-goals: emitting heuristic or unproved `noalias`/`inbounds` without `kixel-ai/rattle` proof metadata, emitting 64-bit proved `noalias`/`inbounds` on 32-bit targets (`wasm32`/`armv7`/`i686` keep raw/checked pointer ops until [`kixel-ai/rattle#11`](https://github.com/kixel-ai/rattle/issues/11)), or duplicating `mirtext`/`rattle-ir` plumbing already landed by [`mir2llvm-consume-mir-opt-metadata.md`](/quest/m21/mir2llvm-consume-mir-opt-metadata.md).

## Plan

Decided 2026-12-30 (maintainer, `/quest-plan` 24h PR audit):
- ✅ Reverse the earlier `mir2llvm`-only metadata/SIMD scope for `#728`: all 14 `moq-dev/kodecs` crates ship to `crates.io` via `mir2rs`, so `mir2rs` must also consume proved `noalias`/`inbounds` metadata here (and emit hardware SIMD in [`lower-codec-simd-and-masked-ops.md`](/quest/m21/lower-codec-simd-and-masked-ops.md)) once `kixel-ai/rattle#54` lands (rejected: keeping `mir2rs` excluded from proved optimization metadata and closing `#728` as `WontFix`).

Implementation steps (after `mir2llvm-consume-mir-opt-metadata.md` threads the additive metadata through `rattle/mirtext` and `rattle-ir`):

1. **Consume proved `noalias` parameter metadata on 64-bit in `mir2rs`:**
   - For MIR parameters carrying proved whole-call `noalias` metadata on 64-bit targets (`cfg(target_pointer_width = "64")`), emit typed Rust `&T`/`&mut T` or proved-disjoint `slice::from_raw_parts{,_mut}` reborrows (or `#[noalias]`-carrying helper boundaries) in generated `mir.rs` instead of raw `*const u8`/`*mut u8` pointers, while preserving exact aliasing soundness under Rust's Stacked/Tree Borrows model (verified with **Miri**!).
   - Keep 32-bit targets strictly on conservative raw-pointer lowering without 64-bit-only aliasing assumptions.
2. **Consume proved `inbounds` pointer-offset metadata on 64-bit in `mir2rs`:**
   - Where MIR offset/index ops carry proved `inbounds` provenance metadata on 64-bit targets, emit `ptr::add`/`ptr::sub` (which carry LLVM `getelementptr inbounds`) rather than `wrapping_add`/`wrapping_byte_add`, keeping 32-bit targets conservative.
3. **Profiled verification & negative controls (proven vs tested):**
   - **Proven:** 64-bit Rattle MIR and separation-logic `noalias`/`inbounds` metadata proved by `kixel-ai/rattle`.
   - **Tested only:** run **Miri** (both Stacked Borrows and Tree Borrows where supported, plus 32-bit `i686` and `s390x`) over translated crates with proved metadata to confirm zero UB/provenance violations, verify differential parity against Rattle's interpreter, measure before/after auto-vectorization and cycle/wall speedups on slice-heavy DSP loops (`x86_64` and `aarch64`), and run `just ci`.

## Required

- [Consume proved kixel-ai/rattle MIR optimization metadata in mir2llvm](/quest/m21/mir2llvm-consume-mir-opt-metadata.md) - threads the proved `noalias`/`inbounds` schema through `rattle/mirtext` and `rattle-ir`

## Closes

- [mir2rs: consume proved noalias/inbounds metadata and emit hardware SIMD for codec-simd-mir-ops (not just mir2llvm)](https://github.com/kixel-ai/snek/issues/728)

## Related

- [Lower codec SIMD MIR ops and masked vector loads/stores in mir2llvm and mir2rs](/quest/m21/lower-codec-simd-and-masked-ops.md) - companion `mir2rs` hardware SIMD lowering for `#728`
- [`kixel-ai/rattle#54`](https://github.com/kixel-ai/rattle/pull/54) - upstream PR exporting proved `noalias`/`inbounds` metadata

## Hosts

- linux
- x86_64
- aarch64
