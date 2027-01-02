# [M] Unlock modern ISA features, CPU dispatch, and vectorized SIMD/bit lowering in mir2llvm

## Goal

Stop locking shipped `snek c` / `snek ffi` libraries and hosted ARM64 executables to 2003-era baseline SSE2 / ARMv8.0 LL/SC atomics, and eliminate scalarized SIMD and 64/128-step unrolled scalar bit loops in [`mir2llvm`](/mir2llvm) — pushing native library and hosted binary hot paths toward hardware lane and atomic-instruction limits, with full [`mir2llvm-tv`](/mir2llvm-tv) validation for every new lowering.

Non-goals: adding unproved MIR operations (codec/crypto MIR ops remain in `quest/m21/lower-codec-simd-and-masked-ops.md` and `lower-crypto-simd-and-zeroize.md`), breaking portable baseline binary compatibility by emitting AVX2/LSE unconditionally on baseline targets without opt-in flags or runtime dispatch, or enabling wasm32 `+simd128` before LLVM 23's narrow `lshr` miscompilation (`#873`) is resolved.

## Plan

Decided 2027-01-02 (maintainer, `/quest-plan` root-causes & physics-limits audit):
- ✅ Add ARM64 `lse`/`dotprod`/`crc`/`sha3`/`fp16` and x86-64 AVX-512 (`avx512f`/`bw`/`vl`/`dq`/`vbmi`) + `vaes`/`vpclmulqdq` in `mir2llvm/src/processor.rs`, expose opt-in `--cpu`/`--features` and runtime CPU dispatch (starting with x86-64 SSE2/AVX2 and ARM64 LSE where portable distribution requires one binary) in `snek c` and hosted builds, and eliminate scalarized `swizzle`/`Shuffle`/`Fold`/`FromArray`/`ToArray` and 64/128-step unrolled scalar bit loops in `mir2llvm/src/vector.rs` and `code/bits.rs` (rejected: permanently shipping SSE2-only C/Python/Go/Swift/Kotlin/Node FFI libraries and LL/SC-only ARM64 binaries while `mir2rs` already dispatches AVX2).

Verified baseline on `main`:
- **Baseline-locked `snek c` / `snek ffi` ([`snek/src/c.rs:160-169`](/snek/src/c.rs#L160-L169)):** always constructs `NativeOptions::new(target)` with zero `--cpu`/`--features` flags and zero runtime CPU dispatch — every C/C++/Go/Swift/Python/Kotlin/Node library ships strictly baseline SSE2 on x86-64 (no SSSE3 `pshufb`, SSE4.1, AVX2/FMA, BMI2, PCLMUL, SHA-NI) and baseline ARMv8.0 on ARM64 (no LSE, AES, SHA2, dotprod).
- **Missing modern ISA features ([`mir2llvm/src/processor.rs:161-189, 244-264`](/mir2llvm/src/processor.rs#L161-L189), [`mir2llvm/src/tools.rs:297-302`](/mir2llvm/src/tools.rs#L297-L302), [`mir2llvm/src/hosted.rs:84-93`](/mir2llvm/src/hosted.rs#L84-L93)):**
  - `Arm64Feature` only models `Aes` and `Sha2` — no `lse` (single-instruction `ldadd`/`cas`/`swp`, while `tools.rs:297-302` also forces `-mno-outline-atomics`), `dotprod`, `crc`, `sha3`, or `fp16`. `hosted.rs:84-93` (guarded by `mir2llvm/src/hosted/test.rs:69`) intentionally rejects named processors whose implicit LLVM extensions are not runtime-probed by `mir2llvm_features` at startup, so hosted ARM64 executables can only enable features explicitly modeled and startup-probed through `over_baseline()`.
  - `X64Feature` lacks AVX-512 (`X86_64V4` at `L248` registers only AVX2 bits), `vaes`, `vpclmulqdq`, and `sha512`.
- **Scalarized vector and bit ops ([`mir2llvm/src/vector.rs:76-119, 163-232, 334-380`](/mir2llvm/src/vector.rs#L163-L232), [`mir2llvm/src/code/bits.rs:50-66, 108-127`](/mir2llvm/src/code/bits.rs#L50-L66)):**
  - `swizzle` scalarizes lane-by-lane on x86-64 without `+ssse3`, on ARM64 when `count` isn't `8|16` or table != 16B (missing `tbl2`/`tbl4`), and on x86-64 for 32B tables.
  - `Shuffle` scalarizes whenever `left != right` lane counts instead of padding the shorter vector and emitting `shufflevector`.
  - `Fold` scalarizes all float folds and non-associative integer ops; `FromArray`/`ToArray` scalarizes small `Value::Leaves` arrays.
  - `BitDeposit`/`BitExtract` without `+bmi2` and `CarrylessMul` without `+pclmul`/`+aes` emit fully unrolled 64- or 128-iteration scalar shift/mask/XOR chains.

Implementation steps:

1. **Extend `mir2llvm/src/processor.rs`, hosted builds, and `snek c` ISA targeting:**
   - Add `Lse`, `Dotprod`, `Crc`, `Sha3`, `Fp16` to `Arm64Feature` and `Avx512f`/`Avx512bw`/`Avx512vl`/`Avx512dq`/`Avx512vbmi`, `Vaes`, `Vpclmulqdq` to `X64Feature` (wiring `X86_64V4` accurately and keeping fail-closed feature/target validation).
   - Keep `hosted.rs:84-93`'s `over_baseline()` startup safety guard intact (`mir2llvm/src/hosted/test.rs:69`): never accept unprobed named CPUs in hosted executables; instead wire startup CPU feature probing (`mir2llvm_features`) for newly modeled features (starting with ARM64 `+lse`) so hosted binaries enable them safely via explicit `--features` (and expose `--cpu` / `--features` on `snek c`, translating or validating against startup probes wherever runtime checks apply).
   - Design and implement portable runtime CPU feature dispatch for `snek c` / `snek ffi` libraries (e.g. `ifunc` or one-time atomic init thunk dispatching hot SIMD/crypto/bit-op entries to `x86-64-v3` on x86-64 and `+lse,+aes,+sha2` on ARM64 when supported, with safe baseline fallback — matching `mir2rs`'s dispatch contract and zero per-call overhead).

2. **Eliminate scalarized SIMD and bloated bit-op lowerings (`mir2llvm/src/vector.rs`, `mir2llvm/src/code/bits.rs`):**
   - Vectorize mismatched-width `Shuffle` (pad shorter vector to max length + `shufflevector`), ARM64 `tbl2`/`tbl4` (`@llvm.aarch64.neon.tbl2`/`tbl4`) & x86-64 32B `swizzle` (`vpshufb` + high-bit select), small `Value::Leaves` `FromArray`/`ToArray`, and ordered/exact vector `Fold` reductions.
   - Replace 64/128-step unrolled scalar bit loops in `code/bits.rs` with compact loop/SWAR fallback (measuring code size + cycle counts) when `+bmi2`/`+pclmul` are absent, and emit direct hardware instructions inside dispatched/enabled targets.
   - Investigate the `#628` AVX2 32B store-forwarding stall (`docs/mir2llvm.md:328-336`) across C boundaries (`forward` -> `quant`: 384M vs 265M cycles) and fix alignment/vector-store width if cleanly addressable in `mir2llvm`.

3. **Mirror every new lowering in `mir2llvm-tv`:**
   - Extend `mir2llvm-tv` to validate every new LLVM intrinsic/vector lowering (including mismatched-width `shufflevector`, `tbl2`/`tbl4`, 32B `swizzle`, and compact `BitDeposit`/`BitExtract`/`CarrylessMul`), adding planted-bug negative controls in `mir2llvm-tv/tests/controls.rs`.

4. **Measure against hardware limits:**
   - Compute theoretical SIMD lane throughput (bytes/cycle) and atomic latency (LSE vs LL/SC); run ≥5 alternating A/B trials via `quest gate` on `wire_simd`, `h264_transform`, `bit_loops`, `moq_wire`, and contended atomic benchmarks on `x86_64` and `aarch64`. Keep only measured wins.

5. **Verification (proven vs SMT-validated vs tested):**
   - **Proven (64-bit Rattle MIR):** unchanged.
   - **SMT-validated (`mir2llvm-tv`, pre-`opt` LLVM IR):** all new vector/bit/target-feature lowerings pass `mir2llvm-tv --check-coverage --all-targets` + negative controls.
   - **Tested only:** runtime CPU dispatch on both baseline and AVX2/LSE CPUs (plus forced baseline fallback), `just llvm`, `just llvm-bench`, differential interpreter parity, and `nix develop --command just ci`.

## Related

- [Lower codec SIMD MIR ops and masked vector loads/stores in mir2llvm and mir2rs](/quest/m21/lower-codec-simd-and-masked-ops.md) - upstream-gated codec MIR ops
- [Lower crypto SIMD (AES, SHA-512) and zeroize_bytes in mir2llvm and mir2rs](/quest/m21/lower-crypto-simd-and-zeroize.md) - upstream-gated crypto MIR ops
- [Close 8%-39% runtime gap vs Rattle O3](https://github.com/kixel-ai/snek/issues/595) - parent tracking issue
- [Port mir2llvm core to native Rattle](/quest/m24/rattle-mir2llvm-core.md) - native Rattle port inherits these feature/vector lowerings

## Hosts

- linux - runs `mir2llvm-tv`, `just llvm-bench`, and `just ci`
- x86_64 - benchmarks SSE2 vs dispatched AVX2 / `x86-64-v3` and AVX-512 where available
- aarch64 - benchmarks ARMv8.0 LL/SC vs `+lse` and `tbl2`/`tbl4`
