# [M] Push mir2rs and mir2rs-rt SIMD lowering, dispatch, and runtime primitives to hardware limits

## Goal

Close every locally actionable SIMD, runtime-dispatch, and runtime-primitive gap in [`mir2rs`](/mir2rs) and permanent [`mir2rs-rt`](/mir2rs-rt) (which ship to `crates.io` for `moq-dev/kodecs` and `moq-dev/moq` even after `m24`) — including 8×8 transpose half-register byte interleaves ([`#977`](https://github.com/kixel-ai/snek/issues/977)), missing FMA/float/32B-AVX2/NEON-reduction vectorizations, removing `kept()` `asm!` loop-unroll barriers, hoisting per-call CPU feature detection, fixing the 20% SSE2→AVX2 boundary copy penalty, replacing the 64-bucket `Mutex+Condvar` non-Linux futex table with native OS futexes, and eliminating indirect function-pointer decoding in `rt::Items`.

Non-goals: adopting unshipped upstream MIR ops (`m21/lower-codec-simd-and-masked-ops.md`, `m21/lower-crypto-simd-and-zeroize.md`, `#947`), emitting unproven `noalias`/`inbounds` (`m21/mir2rs-consume-mir-opt-metadata.md`), breaking 32-bit checked-overflow soundness (`m21/adopt-32bit-stdlib-proofs.md`), or unblocking LLVM 23 wasm32 `+simd128` miscompilation (`#887`).

## Plan

Decided 2027-01-02 (maintainer, `/quest-plan` root-causes & physics-limits audit):
- ✅ Fix all directly actionable `mir2rs` / `mir2rs-rt` SIMD, dispatch, and runtime bottlenecks together in one focused `m23` quest closing `#977` (keeping `#970` inline-submodule CGU measurement in its own `[S]` quest) and validate every gain with `swole sim` + `swole bench` (≥5 alternating A/B trials) plus full differential parity and Miri (rejected: keeping scalarized `MulAdd`/`Sqrt`/64-bit float casts/`select_by_bits`, `asm!` barriers blocking unrolling, per-call `is_*_feature_detected!`, and 64-bucket `Mutex+Condvar` macOS/Windows futexes in permanent `mir2rs-rt`).

Verified baseline on `main`:
- **Missed SIMD lowerings ([`mir2rs/src/body.rs:849-861, 965-1047, 1837-1847`](/mir2rs/src/body.rs#L965-L1047), [`mir2rs-rt/src/simd.rs:311, 1509-1513, 1622-1633, 1674-1689, 1780-1806, 1886-1968`](/mir2rs-rt/src/simd.rs#L1886-L1968)):**
  - `EachLane::in_registers()` omits `Rvalue::MulAdd` (FMA), `Unary::{Sqrt, Neg, ToWhole, LeadingZeros, TrailingZeros, CountOnes, SwapBytes, ReverseBits}`, and `Binary::{Minimum, Maximum, CopySign, RotateLeft, RotateRight, Shl/Shr(Strict)}`.
  - `simd::select_by_bits` is unconditionally scalar `core::array::from_fn`; `simd::cast` omits `f64 <-> i64/u64/i32/u32` and `f32 <-> f64`; `narrowed()` and `simd::fold` hardcode 16B `S::Narrow` (missing 32B AVX2 and NEON `vaddvq_*`/`vmaxvq_*`/`vminvq_*`, plus `<16B` scalar fallbacks); `simd::look_up` misses `(16, 8)` NEON `tbl1` and 32B AVX2 lookups.
  - `blend` always emits 3 ops (`xor`/`and`/`xor`) instead of SSE4.1/AVX2 `pblendvb`, NEON `vbslq`, or wasm `v128_bitselect`; integer `abs` emits 2 ops (`Sub(0,a)+Max`) instead of SSSE3 `pabs*` / NEON `vabsq` / wasm `i*x*_abs`; x86 `Gt` for `I64/U64` gates on AVX2 instead of SSE4.2 `pcmpgtq`.
  - Half-register 8-byte interleaves (`[0,8,1,9,2,10,3,11]` and `[4,12,5,13,6,14,7,15]`) miss `interleaves()` (`body.rs:1837-1847`), causing scalar shifts in 8×8 transposes (`#977`: codec workaround saved 270M insns on `kodecs-h264` 720p).
- **`kept()` `asm!` barriers ([`mir2rs-rt/src/simd.rs:566, 658, 724, 1210, 1726, 2005-2023`](/mir2rs-rt/src/simd.rs#L2005-L2023)):** emits `asm!("/* {0} */", ...)` on x86-64/ARM64 (preventing LLVM from unrolling loops per [`docs/simd.md`](/docs/simd.md) line 72) and real `u8x16_avgr(self, self)` instructions on wasm32.
- **Per-call feature detection & dispatch overhead ([`mir2rs-rt/src/rt.rs:318-478`](/mir2rs-rt/src/rt.rs#L318-L478), [`mir2rs/src/ops.rs:255-268`](/mir2rs/src/ops.rs#L255-L268), [`mir2rs/src/fold.rs:13-35`](/mir2rs/src/fold.rs#L13-L35), [`docs/simd.md`](/docs/simd.md) lines 155–156):**
  - `move_bits`, `product`, `sha256_rounds`, and `sha256_schedule` call `is_*_feature_detected!` + out-of-line `#[target_feature]` functions on every call, and `ops.rs` widens `u32`/`u64` operands to `u128`.
  - SSE2→AVX2 dispatch callers copy large arguments 16B at a time across the dispatch boundary, staying up to 20% behind `-Ctarget-cpu=x86-64-v3`.
- **Runtime primitive gaps ([`mir2rs-rt/src/rt.rs:1168-1266, 1388-1444`](/mir2rs-rt/src/rt.rs#L1388-L1444), [`mir2rs/src/body.rs:1622`](/mir2rs/src/body.rs#L1622)):**
  - Non-Linux futexes use a 64-bucket `Mutex + Condvar` table with `notify_all()` instead of native macOS `os_sync_wait_on_address` and Windows `WaitOnAddress` (already implemented in `mir2llvm/src/runtime.c:130-248`).
  - `rt::Items<'a, T>` decodes every non-exact view element through an indirect `unsafe fn(*const u8) -> T` function pointer.
  - `Intrinsic::Prefetch` emits `()` (no-op).

Implementation steps:

1. **Vectorize missing SIMD operations & close `#977`:**
   - Recognize half-register 8-byte byte-interleave shuffles (`#977`) and lower to exact-footprint register unpacks (`punpcklbw`/`vpunpcklbw`/`vzip1_u8`) without widening loads past the 8-byte inputs; add a synthetic 8×8 transpose fixture verifying scalar, SSE2, AVX2, and NEON against Rattle's interpreter.
   - Lower `Rvalue::MulAdd`, `Unary::{Sqrt, Neg, LeadingZeros, TrailingZeros, CountOnes, SwapBytes, ReverseBits}`, `Binary::{Minimum, Maximum, CopySign, RotateLeft, RotateRight, Shl/Shr(Strict)}`, `simd::select_by_bits`, `f64`/`f32<->f64` casts, 32B AVX2 `fold`/`narrowed`/`look_up`, NEON horizontal reductions (`vaddvq_*`/`vmaxvq_*`/`vminvq_*`) + `(16, 8)` `tbl1`, single-op `blend` (`pblendvb`/`vbslq`/`v128_bitselect`) & `abs` (`pabs*`/`vabsq`/`i*x*_abs`), and SSE4.2 `pcmpgtq`.

2. **Re-test and remove `kept()` `asm!` / `u8x16_avgr` workarounds where LLVM 23 no longer needs them:**
   - Audit every `kept()` callsite on pinned rustc/LLVM 23 across x86-64, ARM64, and wasm32 (verifying generated asm and `swole sim` instruction counts + loop unrolling). Remove every barrier that is no longer needed; keep only minimal, targeted guards backed by a live reproducer test if an LLVM bug still triggers.

3. **Eliminate per-call feature checks, boundary copy overhead, and `mir2rs-rt` runtime bottlenecks:**
   - Hoist feature detection / inline target-feature intrinsics for `sha256_rounds`, `sha256_schedule`, `move_bits`, and `product` (and keep `u32`/`u64` widths native instead of widening to `u128` in `ops.rs:255-268`).
   - Pass large arguments by reference across SSE2→AVX2 dispatch wrappers (or hoist dispatch to entry wrappers) to eliminate the measured up-to-20% 16B-copy penalty ([`docs/simd.md`](/docs/simd.md) lines 155–156).
   - Replace the 64-bucket `Mutex + Condvar` non-Linux futex table in `mir2rs-rt/src/rt.rs` with native macOS `os_sync_wait_on_address` and Windows `WaitOnAddress` (with a safe fallback only on OS versions/targets lacking them, matching `mir2llvm/src/runtime.c:130-248`).
   - Replace the indirect function pointer in `rt::Items<'a, T>` with a zero-sized monomorphized decoder trait, and lower `Intrinsic::Prefetch` on x86-64/ARM64.

4. **Measure against hardware limits:**
   - Compute expected hardware instruction counts / throughput per op; run `swole sim` and `swole bench` (≥5 alternating A/B trials via `quest gate`) on `h264_transform`, `simd_tiles`, `wire_simd`, `bit_loops`, `loudness`, `wait`, and the synthetic 8×8 transpose benchmark across `x86_64` and `aarch64`. Keep only measured wins.

5. **Verification (proven vs SMT-validated vs tested):**
   - **Proven (64-bit Rattle MIR) / SMT-validated (`mir2llvm-tv`):** unchanged.
   - **Tested only:** differential parity against Rattle's interpreter across scalar, SSE2, AVX2, no-avx2, no-fma, NEON, 32-bit (`wasm32`/`i686`/`armv7`), Miri (Stacked Borrows), ASan/TSan, macOS/Windows futex tests, `just rs-bench`, and `nix develop --command just ci`.

## Closes

- [mir2rs: keep half-register byte interleaves in SIMD for 8×8 transposes](https://github.com/kixel-ai/snek/issues/977)

## Related

- [Measure inline submodules for parallel mir2rs release code generation](/quest/m23/mir2rs-parallel-cgu-submodules.md) - sibling `mir2rs` compile-time speedup (`#970`)
- [mir2rs: add runtime-detected hardware AES lowering](https://github.com/kixel-ai/snek/issues/947) - hardware AES follow-up once `m21` crypto ops land
- [Lower codec SIMD MIR ops and masked vector loads/stores in mir2llvm and mir2rs](/quest/m21/lower-codec-simd-and-masked-ops.md) - upstream-gated codec MIR ops (`#728`)
- [Port mir2rs to native Rattle](/quest/m24/rattle-mir2rs.md) - native Rattle port inherits these lowerings (`mir2rs-rt` stays permanent)

## Hosts

- linux - runs `swole sim`, `swole bench`, Miri, and `just ci`
- x86_64 - verifies SSE2/SSE4.2/AVX2/FMA/BMI2/SHA-NI dispatch and `#977` 8×8 transpose
- aarch64 - verifies NEON `vaddvq`/`tbl1`/`vbslq`/`vabsq` and ARMv8 SHA2/PMULL
- macos - verifies native `os_sync_wait_on_address` futexes in `mir2rs-rt`
- windows - verifies native `WaitOnAddress` futexes in `mir2rs-rt`
