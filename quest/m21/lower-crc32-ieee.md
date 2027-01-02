# [M] Lower proven IEEE 802.3 CRC32 primitive in mir2llvm, mir2rs, and mir2llvm-tv

## Goal

Thread the proven `kixel-ai/rattle` IEEE 802.3 CRC32 word-step primitive (reflected polynomial `0xedb88320`, strictly distinct from Castagnoli CRC32C `0x82f63b78`) through [`rattle/mirtext`](/rattle/mirtext), [`rattle-ir`](/rattle-ir), [`rattle-lower`](/rattle-lower), [`mir2llvm`](/mir2llvm) (ARMv8 `@llvm.aarch64.crc32*` gated on `Arm64Feature::Crc` + startup `HWCAP_CRC32`/`hw.optional.armv8_crc32` probe; x86-64 `PCLMULQDQ` / table fallback), [`mir2rs`](/mir2rs)/[`mir2rs-rt`](/mir2rs-rt) (hoisted runtime-detected ARMv8 `crc` / x86 `pclmulqdq` + `--cfg mir2rs_scalar` fallback), and [`mir2llvm-tv`](/mir2llvm-tv) (pre-`opt` SMT validation + negative controls), benchmarking against [`rattle/snek_archive/src/framing.rt`](/rattle/snek_archive/src/framing.rt) and `moq-dev/robots#99` workloads across `x86_64`, `aarch64`, and `wasm32`.

Non-goals: conflating IEEE CRC32 (`0xedb88320`) with SSE4.2 Castagnoli CRC32C (`0x82f63b78`), re-implementing `widening_carryless_mul` (already wired end-to-end to `@llvm.x86.pclmulqdq` / `@llvm.aarch64.neon.pmull64`), shipping host-injected `crc32fast` FFI callbacks (violates `AGENTS.md`), or claiming Rattle MIR proofs cover runtime CPU probing, `mir2rs-rt` intrinsics, or benchmark throughput.

## Plan

Verified baseline on `main`:
- `widening_carryless_mul` / `carryless_mul` already exist end-to-end in [`rattle-ir/src/syntax.rs#L267,L299`](/rattle-ir/src/syntax.rs#L267), [`rattle-ir/src/words.rs#L100,L140`](/rattle-ir/src/words.rs#L100), [`mir2llvm/src/code/bits.rs#L71-L151`](/mir2llvm/src/code/bits.rs#L71-L151) (`@llvm.aarch64.neon.pmull64` at L132, `@llvm.x86.pclmulqdq` at L145), [`mir2rs/src/ops.rs#L268`](/mir2rs/src/ops.rs#L268), [`mir2rs-rt/src/rt.rs#L337-L379`](/mir2rs-rt/src/rt.rs#L337-L379), and [`mir2llvm-tv/src/source.rs#L976,L1435`](/mir2llvm-tv/src/source.rs#L976). Once [`/quest/m23/mir2rs-simd-dispatch-and-runtime-limits.md`](/quest/m23/mir2rs-simd-dispatch-and-runtime-limits.md) hoists per-call `product()` feature detection and [`/quest/m23/mir2llvm-isa-features-and-vector-lowering.md`](/quest/m23/mir2llvm-isa-features-and-vector-lowering.md) adds `Arm64Feature::Crc` + library dispatch, sanity-check pure-Rattle `PMULL`/`PCLMULQDQ` folding alongside ARMv8 `CRC32` on 384-byte vs large chunks.
- [`mir2llvm/src/hosted.c#L830-L868`](/mir2llvm/src/hosted.c#L830-L868) probes x86 `pclmul` and ARM64 `has_pmull`, but does not yet probe `HWCAP_CRC32` (Linux) or `hw.optional.armv8_crc32` (Darwin).
- [`rattle/snek_archive/src/framing.rt#L7-L21`](/rattle/snek_archive/src/framing.rt#L7-L21) currently computes IEEE CRC32 byte-at-a-time for gzip and zip framing.
- [`rattle/sha256/README.md`](/rattle/sha256/README.md#compiler-hashing) documents the critical lesson: hardware crypto/CRC ops slow down unless target feature selection/hoisting actually emits the hardware instruction rather than per-call dispatch overhead.

Implementation steps once `Waiting` clears (bumping `[rattle].commit`, rebuilding per-arch `stdlib` bundles, and refreshing `rattle/mirtext` + ARM64 helper bundle if not already past the merged commit):

1. **Thread the proven `core` IEEE CRC32 primitive through `rattle/mirtext`, `rattle-ir`, and `rattle-lower`:**
   - Update [`rattle/mirtext`](/rattle/mirtext), [`rattle-ir/src/words.rs`](/rattle-ir/src/words.rs), [`rattle-ir/src/syntax.rs`](/rattle-ir/src/syntax.rs), `pkg/{wire,decode,text}.rs`, `parse.rs`, and [`rattle-lower`](/rattle-lower) for the exact proven IEEE 802.3 CRC32 word-step op(s) (`u8`/`u16`/`u32`/`u64`, polynomial `0xedb88320`) exported by `kixel-ai/rattle`, preserving deduplication keys and operand validation.

2. **Lower in [`mir2llvm`](/mir2llvm) with ARMv8 `CRC32` hardware gating + startup probe:**
   - Wire `Arm64Feature::Crc` (coordinating with [`/quest/m23/mir2llvm-isa-features-and-vector-lowering.md`](/quest/m23/mir2llvm-isa-features-and-vector-lowering.md)) and add startup probing of `HWCAP_CRC32` (`getauxval(AT_HWCAP)`) on ARM64 Linux and `hw.optional.armv8_crc32` (`sysctlbyname`) on Apple Silicon in [`mir2llvm/src/hosted.c#L840-L868`](/mir2llvm/src/hosted.c#L840-L868).
   - Lower the IEEE CRC32 op to `@llvm.aarch64.crc32{b,h,w,x}` when `Arm64Feature::Crc` is enabled, and emit an exact bit-identical scalar/table fallback (or `PCLMULQDQ` folding where appropriate on x86-64; never SSE4.2 Castagnoli `crc32`!) when hardware IEEE CRC32 is unavailable (including `x86_64`, baseline ARMv8.0, and `wasm32`).

3. **Lower in [`mir2rs`](/mir2rs) and [`mir2rs-rt`](/mir2rs-rt) with hoisted dispatch:**
   - Implement ARMv8 `crc` (`__crc32{b,h,w,d}`) + x86 `pclmulqdq` / scalar fallback in [`mir2rs-rt`](/mir2rs-rt), honoring `--cfg mir2rs_scalar` and hoisting runtime feature detection outside inner loops (coordinating with [`/quest/m23/mir2rs-simd-dispatch-and-runtime-limits.md`](/quest/m23/mir2rs-simd-dispatch-and-runtime-limits.md)) so per-word dispatch never stalls hot loops.

4. **Validate in [`mir2llvm-tv`](/mir2llvm-tv):**
   - Model exact IEEE 802.3 (`0xedb88320`) bitvector semantics in [`mir2llvm-tv/src/source.rs`](/mir2llvm-tv/src/source.rs) and target `@llvm.aarch64.crc32*` / fallback lowering in `mir2llvm-tv/src/target.rs`.
   - Add planted-bug negative controls in `mir2llvm-tv/tests/controls.rs` (including a Castagnoli `0x82f63b78` polynomial swap!) proving `mir2llvm-tv` rejects wrong-polynomial or wrong-width lowerings.

5. **Benchmark and adopt in [`rattle/snek_archive/src/framing.rt`](/rattle/snek_archive/src/framing.rt) (proven vs SMT-validated vs tested):**
   - **Proven (64-bit Rattle MIR):** `kixel-ai/rattle`'s `core` IEEE CRC32 primitive and updated `rattle/snek_archive` framing proofs (`just mir --upload snek_archive`).
   - **SMT-validated (`mir2llvm-tv`, pre-`opt` LLVM IR):** IEEE CRC32 lowering on covered targets + wrong-polynomial negative control.
   - **Tested only:**
     - Differential interpreter parity (`mir/cases.txt`) and standard IEEE 802.3 KATs (`"123456789"` -> `0xcbf43926`, empty, unaligned, 384-byte MCAP chunks, 64 KiB buffers) across `mir2llvm` (hardware + fallback), `mir2rs` (hardware + `--cfg mir2rs_scalar`), `x86_64`, `aarch64`, and `wasm32`.
     - Sanity-check pure-Rattle `PMULL`/`PCLMULQDQ` folding via `widening_carryless_mul` (once `m23`'s hoisted `product()` dispatch lands) alongside ARMv8 `CRC32` on `rattle/snek_archive/src/framing.rt` and `moq-dev/robots#99`-shaped 384-byte and large-chunk workloads (`>= 5` alternating A/B trials via `quest gate`). Keep only measured wins.
     - Pass `just fix` and `nix develop --command quest gate just ci`.

## Waiting

- kixel-ai/rattle: [`#271`](https://github.com/kixel-ai/rattle/issues/271) (proven `core` IEEE 802.3 CRC32 word-step primitive `0xedb88320`, distinct from CRC32C) lands on `kixel-ai/rattle` `main`. Check `gh issue view 271 --repo kixel-ai/rattle --json state`.

## Closes

- [Add proven hardware-accelerated IEEE CRC32 primitive (ARMv8 CRC32 / x86 PCLMULQDQ)](https://github.com/kixel-ai/snek/issues/992)

## Related

- [Unlock modern ISA features, CPU dispatch, and vectorized SIMD/bit lowering in mir2llvm](/quest/m23/mir2llvm-isa-features-and-vector-lowering.md) - adds `Arm64Feature::Crc` and `snek c` runtime CPU dispatch
- [Push mir2rs and mir2rs-rt SIMD lowering, dispatch, and runtime primitives to hardware limits](/quest/m23/mir2rs-simd-dispatch-and-runtime-limits.md) - hoists per-call `product()` / `#[target_feature]` dispatch in `mir2rs-rt`
- [Lower crypto SIMD (AES, SHA-512) and zeroize_bytes in mir2llvm and mir2rs](/quest/m21/lower-crypto-simd-and-zeroize.md) - template for upstream-gated MIR hardware-op lowering in `m21`

## Hosts

- linux
- macos - verifies `hw.optional.armv8_crc32` startup probe and Apple Silicon `@llvm.aarch64.crc32*` execution
- x86_64 - runs `mir2llvm-tv`, x86 `PCLMULQDQ` / scalar fallback parity, `wasm32` parity, and benchmarks
- aarch64 - verifies `HWCAP_CRC32` startup probe, ARMv8 `CRC32` hardware lowering, and `robots#99`-shaped benchmarks
