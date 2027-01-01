# [M] Lower codec SIMD MIR ops and masked vector loads/stores in mir2llvm and mir2rs

## Goal

Thread the six new codec SIMD operations (`avg_round`, `saturating_narrow`, `rounding_shr`, `dot_pairs`, `sum_abs_diff`, `widening_mul`) and MIR's masked vector loads/stores (`load_select`/`store_select`) from `kixel-ai/rattle` through [`rattle/mirtext`](/rattle/mirtext), [`rattle-ir`](/rattle-ir), [`rattle-lower`](/rattle-lower), [`mir2llvm`](/mir2llvm), [`mir2rs`](/mir2rs), and [`mir2llvm-tv`](/mir2llvm-tv):

- `mir2llvm` lowers each op to native hardware SIMD instructions on x86-64 (SSE/SSSE3/AVX2: `pavgb`/`pavgw`, `packuswb`/`packsswb`, `pmaddwd` and `pmaddubsw` where lane signs/saturation match, `psadbw`, masked loads/stores), AArch64 (NEON: `urhadd`, `sqxtun`/`sqxtn`, `smull`/`smull2` + `addp`, `uabd`+reduce), and `wasm32` (`simd128`), with explicit feature-gated scalar fallbacks when an instruction set extension is disabled.
- `mir2rs` (via [`mir2rs-rt/src/simd.rs`](/mir2rs-rt/src/simd.rs)) lowers all six codec SIMD ops to **native hardware `core::arch` SIMD** on AArch64 NEON (`vmull_s32`/`vqmovn_s32`/`urhadd`/`vabdq`/etc.), x86-64 SSE2/SSSE3/SSE4.1/AVX2 (`_mm_mul_epi32`/`_mm_packs_epi32`/`_mm_avg_epu8`/`_mm_sad_epu8`/`_mm_madd_epi16`/etc.), and `wasm32 +simd128` (`i64x2_extmul_*`/`i16x8_narrow_i32x4`/etc.), with explicit feature-gated scalar fallbacks (and lane-exact safe masked loads/stores that never dereference inactive lanes), reusing existing `Fused::PackU8`/`Fused::AvgU8` fusion in [`mir2rs/src/fuse.rs`](/mir2rs/src/fuse.rs#L44-L47) where applicable and explicitly refusing unsupported lane types by name.
- Differential interpreter parity tests pass across x86-64, AArch64, and `wasm32`, and `mir2llvm-tv` validates the `-O0` LLVM IR lowerings where SMT modeling applies.

Non-goals: lowering a separate `abs_diff` MIR op (dropped upstream in `kixel-ai/rattle` as a duplicate of existing `Simd::abs_diff`), adding verified x86-64 O3 instruction selection inside `kixel-ai/rattle`, or lowering crypto SIMD / `zeroize_bytes` / relaxed atomics (tracked in the two sibling quests in `quest/m21/`).

## Plan

Decided 2026-12-30 (maintainer, `/quest-plan` 24h PR audit, superseding the 2026-12-28 scalar-only `mir2rs` pick per [#728](https://github.com/kixel-ai/snek/issues/728)):
- ✅ Lower the six codec SIMD MIR ops to native hardware `core::arch` SIMD in **`mir2rs-rt/src/simd.rs` as well as `mir2llvm`** because all 14 `moq-dev/kodecs` crates (`kodecs-opus`, `kodecs-h264`, `kodecs-aac`, `kodecs-aec`, `kodecs_yuv`) ship to `crates.io` and `wasm32 +simd128` through `mir2rs`, where `kodecs-opus::f150_quantize` spends 42% of SILK encode emulating widening multiply/narrow ops (rejected: keeping `mir2rs` scalar-only for codec SIMD ops).

Decided 2026-12-28 (maintainer, `/quest-import` for [`kixel-ai/rattle2#596`](https://github.com/kixel-ai/rattle2/issues/596)):
- ✅ Split `#596` into three independently gated `Waiting` quests in `quest/m21/`, matching `kixel-ai/rattle`'s companion `m1`/`m2` quests and distinct correctness/security bars (rejected: single combined `[XL]` quest; deferring quest creation until `kixel-ai/rattle` PRs land).
- ✅ Drop upstream-dropped `abs_diff` and already-implemented direct atomic RMWs from `#596`; include the missing `rattle/mirtext` + `rattle-ir` + `rattle-lower` plumbing required to decode and lower the new MIR variants.

Exact JSON wire tags, operand orders, and lane-type signatures are provisional until `kixel-ai/rattle`'s `quest/m1/codec-simd-mir-ops.md` ([`kixel-ai/rattle#35`](https://github.com/kixel-ai/rattle/pull/35)) lands on `kixel-ai/rattle` `main`. If `[rattle].commit` in [`snek.toml`](/snek.toml) does not yet contain `#35`'s merge commit when this quest starts: if [`kixel-ai/rattle#56`](https://github.com/kixel-ai/rattle/pull/56) is already an ancestor of `#35`'s merge commit and [`/quest/m21/lower-relaxed-atomics-and-fences.md`](/quest/m21/lower-relaxed-atomics-and-fences.md) has not yet landed, land `lower-relaxed-atomics-and-fences.md` first (so `rattle-ir` accepts `.relaxed` when bumping the pin); otherwise bump `[rattle]` in [`snek.toml`](/snek.toml) to `#35`'s merge commit (or another commit containing `#35` without `#56`) and rebuild/upload per-arch `stdlib` bundles in this PR. Verify exact tags against the pinned compiler's `mirtext` output before coding.

- **MIR export, IR decoding, and shared middle-end (`rattle/mirtext`, `rattle-ir`, `rattle-lower`):**
  - Update `vector()` in [`rattle/mirtext/src/print.rt`](/rattle/mirtext/src/print.rt#L475-L510) (which today prints only `Sha256Rounds`/`Sha256Schedule` beyond core vector ops and routes masked loads/stores and new ops to `other`) to serialize all six codec ops and masked vector loads/stores explicitly; refresh MIR hashes across the repo via `just mir --upload` (no crate name, since `mirtext` is a tool bundled into `sources.sha256` rather than a crate) and rebuild the ARM64 helper bundle under `nix develop .#llvm` with updated `helpers.sha256` per [`docs/proving.md`](/docs/proving.md#the-arm64-bundle).
  - Add the new variants to `wire::Vector` ([`rattle-ir/src/pkg/wire.rs`](/rattle-ir/src/pkg/wire.rs#L169-L185)), `decode::vector()` ([`rattle-ir/src/pkg/decode.rs`](/rattle-ir/src/pkg/decode.rs#L297-L334)), `syntax::Vector` and `in_vector()` ([`rattle-ir/src/syntax.rs`](/rattle-ir/src/syntax.rs#L318-L338), [`L528-L540`](/rattle-ir/src/syntax.rs#L528-L540)), and `.mir` text round-trip formatting/parsing ([`rattle-ir/src/pkg/text.rs`](/rattle-ir/src/pkg/text.rs#L347-L372), [`rattle-ir/src/parse.rs`](/rattle-ir/src/parse.rs#L680-L718)).
  - Thread the new `Vector` variants through `rattle-lower` ([`rattle-lower/src/mono/effects.rs`](/rattle-lower/src/mono/effects.rs#L295-L300), [`rattle-lower/src/mono/lower.rs`](/rattle-lower/src/mono/lower.rs#L463), and [`rattle-lower/src/mono/share.rs`](/rattle-lower/src/mono/share.rs#L337-L358)) so `EffectFlags::USES_SIMD`, deduplication signatures, and operand/place walks remain exhaustive and sound (paying special attention to pointer/mask operands on masked vector loads and stores).
- **Hardware SIMD + scalar-fallback lowering in `mir2llvm`:**
  - Update `operands()` in [`mir2llvm/src/once.rs`](/mir2llvm/src/once.rs#L104-L122) so every operand of every new `Vector` variant is reported to single-use/liveness analysis.
  - Add feature-gated target helpers in [`mir2llvm/src/target.rs`](/mir2llvm/src/target.rs#L58-L103) (following `has_ssse3()` / `enabled()`, honoring explicit `-feature` disables and `wasm32` `simd128`) for AVX2/SSE4.1/SSSE3, AArch64 NEON/`dotprod`, and `wasm32` `simd128`.
  - Lower all six codec ops and masked vector loads/stores in [`mir2llvm/src/vector.rs`](/mir2llvm/src/vector.rs#L250-L296) (split into a submodule under `mir2llvm/src/vector/` if large, following [`mir2llvm/src/vector/sha256.rs`](/mir2llvm/src/vector/sha256.rs#L1-L145)):
    - Emit portable LLVM IR (`@llvm.masked.load`/`@llvm.masked.store`, widening `zext`/`sext` + `mul`/`add`, etc.) where LLVM lowers cleanly across targets, and target intrinsics where LLVM misses idiomatic instructions (x86 `pavgb`/`pavgw`, `packuswb`/`packsswb`, `pmaddwd`, `pmaddubsw` only if the pinned `u8×i8→i16` op matches its unsigned×signed saturating definition, `psadbw`; AArch64 `urhadd`, `sqxtun`/`sqxtn`, `smull`/`smull2` + `addp` for signed `i16×i16→i32` pairwise dot products, `uabd`+reduce; `wasm32` `simd128` equivalents).
    - Provide lane-exact scalar fallbacks (recording `goes_by_lane` diagnostics as in [`mir2llvm/src/vector.rs`](/mir2llvm/src/vector.rs#L262-L268)) when a target lacks the required SIMD feature, and refuse unsupported lane widths or types loudly with a named error.
    - Guard masked vector loads/stores carefully so inactive lanes never fault on out-of-bounds/unaligned memory (matching MIR's masked access semantics).
- **Hardware SIMD + scalar-fallback lowering in `mir2rs` and `mir2rs-rt`:**
  - Lower the six codec ops in [`mir2rs/src/body.rs`](/mir2rs/src/body.rs#L708-L906) and [`mir2rs-rt/src/simd.rs`](/mir2rs-rt/src/simd.rs) to native `core::arch` SIMD on AArch64 NEON (`vmull_s32`/`vqmovn_s32`/`vqmovun_s16`/`urhadd`/etc.), x86-64 SSE2/SSSE3/SSE4.1/AVX2 (`_mm_mul_epi32`/`_mm_packs_epi32`/`_mm_packus_epi16`/`_mm_avg_epu8`/`_mm_madd_epi16`/`_mm_sad_epu8`/etc.), and `wasm32 +simd128` (`i64x2_extmul_*`/`i16x8_narrow_i32x4`/`u8x16_avgr`/etc.) with lane-exact scalar fallbacks under `--cfg mir2rs_scalar` or disabled target features, reusing `Fused::PackU8`/`Fused::AvgU8` in [`mir2rs/src/fuse.rs`](/mir2rs/src/fuse.rs#L44-L47) where applicable.
  - Lower masked vector loads/stores in `mir2rs` to safe per-lane (or hardware-masked where sound) reads/writes that never dereference inactive lanes, and loudly refuse unsupported lane widths/types by name.
- **Translation validation in `mir2llvm-tv`:**
  - Add MIR source bitvector semantics for the six pure codec ops in [`mir2llvm-tv/src/source.rs`](/mir2llvm-tv/src/source.rs#L1156-L1260) and target LLVM intrinsic semantics in [`mir2llvm-tv/src/target.rs`](/mir2llvm-tv/src/target.rs#L1028-L1075).
  - Extend `Statement::Vector` handling in [`mir2llvm-tv/src/lockstep.rs`](/mir2llvm-tv/src/lockstep.rs#L364-L368) so masked vector loads/stores consume `@llvm.masked.load`/`@llvm.masked.store`, verify active-lane addresses and bounds (ignoring inactive lanes), and update symbolic memory for masked stores.
  - Add targeted unit tests covering both hardware-intrinsic and scalar-fallback LLVM IR.
- **Documentation updates:**
  - Update [`.agents/skills/rattle/references/features.md`](/.agents/skills/rattle/references/features.md#slices-slots-arithmetic-simd-and-verified-asm-fn) (lines 43–45) and [`rattle/GUIDE.md`](/rattle/GUIDE.md#cores-low-level-helpers) (line 214) to reflect that `masked_load`/`masked_store` and the six new codec SIMD ops are lowered instead of refused.
- **Verification (proven vs tested):**
  - **Proven:** 64-bit Rattle MIR of the `core::simd` contracts (proved by Rattle's compiler in `kixel-ai/rattle`).
  - **Tested only:** [`rattle/mirtext`](/rattle/mirtext) (unproved per [`docs/proving.md`](/docs/proving.md#the-package-of-a-crate)) and everything from `rattle-ir` decoding through `mir2llvm`, `mir2rs`, and `mir2llvm-tv`:
    1. Differential parity tests comparing `mir2llvm` (both hardware SIMD enabled and `-feature` scalar fallback) and `mir2rs` against Rattle's MIR interpreter on boundary lanes (min/max, signed/unsigned saturation, rounding ties, masked partial-tail buffers at page edges) across `x86_64-linux`, `aarch64-linux`, and `wasm32`. The `mir2llvm` tests with `wasm32` `simd128` stay gated on the [`llc` probe](/mir2llvm/src/web/simd128.rs) for [#873](https://github.com/kixel-ai/snek/issues/873), as `mir2llvm` refuses `simd128` until an LLVM 23.1.x has it fixed. For `mir2rs`, gate `wasm32 +simd128` parity on the [rustc probe](/mir2rs-rt/src/wasm.rs) for #887. Scalar `wasm32`, `x86_64` and `aarch64` tests go ahead independently.
    2. `mir2llvm-tv` SMT validation of `-O0` LLVM IR against MIR for each lowered codec op (and explicit refusal tests for unsupported lane types).
    3. Full `just ci` (`nix develop --command quest gate just ci`).

## Waiting

- kixel-ai/rattle: `quest/m1/codec-simd-mir-ops.md` ([`kixel-ai/rattle#35`](https://github.com/kixel-ai/rattle/pull/35)) lands on `kixel-ai/rattle` `main`. Check `gh pr view 35 --repo kixel-ai/rattle --json state,mergeCommit` (if `[rattle].commit` in [`snek.toml`](/snek.toml) does not yet contain that merge commit, bumping `snek.toml` and rebuilding per-arch `stdlib` bundles is part of this quest's Plan).

## Related

- [rustc miscompiles vectorized narrow right shifts on wasm32 +simd128](https://github.com/kixel-ai/snek/issues/887) - `mir2rs` parity requires a passing rustc probe
- [mir2rs: consume proved noalias/inbounds metadata and emit hardware SIMD for codec-simd-mir-ops (not just mir2llvm)](https://github.com/kixel-ai/snek/issues/728) - companion `mir2rs` hardware SIMD requirement (closed by [`mir2rs-consume-mir-opt-metadata.md`](/quest/m21/mir2rs-consume-mir-opt-metadata.md))
- [Consume proved kixel-ai/rattle noalias and inbounds MIR metadata in mir2rs](/quest/m21/mir2rs-consume-mir-opt-metadata.md) - sibling `mir2rs` `#728` metadata quest
- [mir2llvm & mir2rs: lower new Rattle MIR ops (codec SIMD, AES/SHA-512, zeroize_bytes, Relaxed/RMW atomics)](https://github.com/kixel-ai/rattle2/issues/596) - parent issue (closed by the final sibling quest)
- [Lower crypto SIMD (AES, SHA-512) and zeroize_bytes in mir2llvm and mir2rs](/quest/m21/lower-crypto-simd-and-zeroize.md) - sibling `m21` MIR-lowering quest
- [Lower Order::Relaxed and ordered fences in mir2llvm, mir2rs, and mir2llvm-tv](/quest/m21/lower-relaxed-atomics-and-fences.md) - sibling `m21` MIR-lowering quest that closes `#596`

## Hosts

- linux
- x86_64 - runs x86 SSE/AVX2 hardware & scalar-fallback parity, `wasm32` `simd128` web tests, and `mir2llvm-tv`
- aarch64 - runs AArch64 NEON hardware & scalar-fallback parity
