# [S] Add runtime-detected hardware AES SIMD lowering in mir2rs

## Goal

Add runtime-detected x86-64 AES-NI (`_mm_aesenc_si128`, `_mm_aesenclast_si128`, `_mm_aesdec_si128`, `_mm_aesdeclast_si128`, `_mm_aesimc_si128`, `_mm_aeskeygenassist_si128`) and little-endian ARMv8 AES (`vaeseq_u8`/`vaesmcq_u8`/`vaesdq_u8`/`vaesimcq_u8`) lowering with hoisted `#[target_feature(enable = "aes")]` specialization in [`mir2rs`](/mir2rs) and [`mir2rs-rt`](/mir2rs-rt) — retaining the table-free algebraic scalar fallback under `--cfg mir2rs_scalar` and on CPUs lacking hardware AES — so `kixel-ai/klaw` can retire `unsafe` Rust `src/hash/aes.rs` without regressing its benchmark floor, verified against NIST FIPS-197 KATs, Rattle's interpreter, and `swole bench`.

This explicitly amends the 2026-12-28 scalar-only `mir2rs` crypto non-goal in [`lower-crypto-simd-and-zeroize.md`](/quest/m21/lower-crypto-simd-and-zeroize.md) (lines 12, 18) on concrete `kixel-ai/klaw` consumer pull, following the same precedent as the 2026-12-30 codec SIMD upgrade in [`quest/m21/README.md:35`](/quest/m21/README.md).

Non-goals: duplicating SHA-512 hardware intrinsics in `mir2rs` before a consumer pulls them, removing the table-free scalar fallback, or claiming formal constant-time / side-channel proofs for `mir2rs-rt` or `rustc` codegen.

## Plan

Verified baseline on `main`:
- `simd::aes::*` MIR ops are introduced and lowered with a table-free scalar baseline in [`lower-crypto-simd-and-zeroize.md`](/quest/m21/lower-crypto-simd-and-zeroize.md) (`Waiting` on `kixel-ai/rattle#39`).
- [`mir2rs-rt/src/rt.rs:430-495`](/mir2rs-rt/src/rt.rs#L430-L495) establishes the x86-64/ARM64 hardware crypto dispatch pattern (`sha256_rounds_x86` / ARMv8 SHA-2), while [`mir2rs-simd-dispatch-and-runtime-limits.md`](/quest/m23/mir2rs-simd-dispatch-and-runtime-limits.md) eliminates per-call `is_*_feature_detected!` overhead by hoisting feature specialization to entry/loop wrappers.

Implementation steps:

1. **Implement x86-64 AES-NI and ARMv8 AES helpers in `mir2rs-rt`:**
   - Add x86-64 AES-NI (`#[target_feature(enable = "aes")]` using `_mm_aesenc_si128`, `_mm_aesenclast_si128`, `_mm_aesdec_si128`, `_mm_aesdeclast_si128`, `_mm_aesimc_si128`, `_mm_aeskeygenassist_si128`) and little-endian ARMv8 Crypto (`#[target_feature(enable = "aes")]` using `vaeseq_u8`/`vaesmcq_u8`/`vaesdq_u8`/`vaesimcq_u8`) implementations in [`mir2rs-rt/src/rt.rs`](/mir2rs-rt/src/rt.rs) (or `simd.rs` alongside hoisted feature sets).
   - Mind the ARMv8 vs x86 round-key ordering carefully: ARMv8 `aese`/`aesd` applies `AddRoundKey` *before* `SubBytes`/`ShiftRows`, whereas x86 `aesenc`/`aesdec` XORs the round key *after* `MixColumns`, and ARMv8 has no single `aeskeygenassist` instruction (implement via S-box `aese` + rotate/XOR matching `kixel-ai/rattle#39`'s exact lane/key-XOR semantics).
   - Preserve the table-free algebraic scalar fallback cleanly under `--cfg mir2rs_scalar`, big-endian / `wasm32` / 32-bit targets, and CPUs where runtime feature detection reports no hardware AES.
2. **Hoist AES `#[target_feature(enable = "aes")]` specialization in `mir2rs`:**
   - Ensure functions calling `simd::aes::*` in hot loops hoist CPU feature detection out of per-round calls (sharing the hoisted dispatch mechanism from [`mir2rs-simd-dispatch-and-runtime-limits.md`](/quest/m23/mir2rs-simd-dispatch-and-runtime-limits.md) rather than checking `is_x86_feature_detected!("aes")` / `is_aarch64_feature_detected!("aes")` on every round).
3. **Verification (proven vs tested):**
   - **Proven (64-bit Rattle MIR) / SMT-validated (`mir2llvm-tv`):** unchanged (covered by `kixel-ai/rattle#39` and [`lower-crypto-simd-and-zeroize.md`](/quest/m21/lower-crypto-simd-and-zeroize.md)).
   - **Tested only:**
     - Run NIST FIPS-197 AES-128/256 KATs and differential interpreter parity across x86-64 (AES-NI and `--cfg mir2rs_scalar` / no-aes), AArch64 (ARMv8 AES and `--cfg mir2rs_scalar`), `wasm32`, and Miri.
     - Benchmark with `swole bench` (≥5 alternating A/B trials) verifying hardware AES throughput matches expected AES-NI / ARMv8 AES instruction counts and removes per-round dispatch overhead.
     - Run `just fix` and `nix develop --command quest gate just ci`.

## Required

- [Lower crypto SIMD (AES, SHA-512) and zeroize_bytes in mir2llvm and mir2rs](/quest/m21/lower-crypto-simd-and-zeroize.md) - introduces the `simd::aes::*` MIR ops and table-free scalar `mir2rs` baseline

## Closes

- [mir2rs: add runtime-detected hardware AES (AES-NI / ARMv8 AES) lowering for simd::aes::*](https://github.com/kixel-ai/snek/issues/947)

## Related

- [Push mir2rs and mir2rs-rt SIMD lowering, dispatch, and runtime primitives to hardware limits](/quest/m23/mir2rs-simd-dispatch-and-runtime-limits.md) - shared hoisted `#[target_feature]` dispatch pattern in `mir2rs`
- [Port mir2rs to proven native Rattle (preserving crates.io publication)](/quest/m24/rattle-mir2rs.md) - native Rattle `mir2rs` carries forward AES lowering (`mir2rs-rt` stays permanent)

## Hosts

- linux - runs `swole bench`, Miri, FIPS-197 KATs, and `just ci`
- x86_64 - verifies AES-NI hardware lowering and `--cfg mir2rs_scalar` fallback
- aarch64 - verifies ARMv8 AES (`vaeseq_u8`/`vaesmcq_u8`) ordering and scalar fallback
