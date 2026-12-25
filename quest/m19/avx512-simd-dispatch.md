# [M] Add opt-in AVX-512 3-tier SIMD runtime dispatch to mir2rs and mir2llvm

## Goal

Vector-heavy Rattle crates opt into 3-tier x86-64 runtime dispatch (`SSE2` / `AVX2+FMA` / `x86-64-v4`) in both `mir2rs` and `mir2llvm`, compiling `Simd<T, N>` up to 64 bytes (`i16x32`, `u8x64`, `u32x16`, `f32x16`) into native 512-bit AVX-512 instructions without bloating non-vector crates (`moq_wire`, etc.) and falling back cleanly on CPUs without `x86-64-v4` or AVX2.

Non-goals: hand-written `asm fn` leaves (owned by [asm2obj leaf bridge](/quest/m19/asm2obj-leaf-bridge.md)), widening existing crate algorithms to 64 bytes (owned by [avx512-simd-kernels](/quest/m19/avx512-simd-kernels.md)), VBMI/VBMI2 instructions outside `x86-64-v4`, or changing ARM64/WASM behavior.

## Plan

Settled decisions:
- ✅ Opt-in 3-tier runtime dispatch (`SSE2` / `AVX2+FMA` / `x86-64-v4`) per crate via `snek.toml` in both `mir2rs` and `mir2llvm` (rejected: static `-mcpu=x86-64-v4` only, `mir2llvm` only — `avx2 = true` doubled `moq_wire`'s size and compile time, so vector dispatch stays opt-in per crate while shipping portable binaries everywhere, including `windows-x64`).

Implementation:
- **Manifest & config:** extend `[rs]` and `[c]`/`mir2llvm` crate options in [`snek`](/snek) (`avx512 = true` alongside `avx2 = true`, or a unified tier list) so only opt-in crates emit the third `x86-64-v4` copy. Keep non-vector exports single-copy.
- **Unified `x86-64-v4` feature contract:** require the exact same complete predicate in both translators — `avx512f`, `avx512bw`, `avx512vl`, `avx512dq`, `avx512cd`, `avx2`, `fma` (plus `OSXSAVE` and XCR0 opmask+ZMM state bits) — and emit no `avx512vbmi` (`vpermb`) instructions in this tier so Skylake-X / Cascade Lake `x86-64-v4` CPUs run safely.
- **`mir2rs` 512-bit backend:** add an `Avx512` `Set` and `zmm` (`__m512i` / `__m512` / `__m512d`) `Register` implementation in [`mir2rs/src/simd.rs`](/mir2rs/src/simd.rs) gated on `target_feature(enable = "avx512f,avx512bw,avx512vl,avx512dq,avx512cd,avx2,fma")`, supporting 64-byte `zip`, `shift`, `shift_each`, `top_bits` (via `_mm512_movepi8_mask` / `k`-masks), `widen`, `narrow`, `select`, `fold`, and `kept`. Extend [`mir2rs/src/fold.rs`](/mir2rs/src/fold.rs) to emit the 3-tier runtime selector (caching the chosen tier in one atomic byte, matching today's 7–12 instruction dispatch cost) and skip duplicate copies when the build already targets `x86-64-v4`.
- **`mir2llvm` 3-tier dispatch:** extend [`mir2llvm/src/vector.rs`](/mir2llvm/src/vector.rs) and [`mir2llvm`](/mir2llvm) module emission to emit per-tier `target-cpu` / `target-features` (`+avx512f,+avx512bw,+avx512vl,+avx512dq,+avx512cd,+avx2,+fma`) function clones for opt-in exports with a cached `cpuid` + `xgetbv` selector (keeping `pshufb` lowering within `x86-64-v4` without `vpermb`).
- **Testing, CI caching & trust boundary:** Rattle proves the MIR; `mir2rs` and `mir2llvm` lowering and runtime dispatch are **tested**:
  - When implementing this quest, add a dedicated `[tests.avx512]` gate test in [`quest.toml`](/quest.toml) with **`cache = false`** so a pass from a non-AVX-512 x86-64 host (such as Core Ultra 7 270K) can never be reused to skip AVX-512 execution on an AVX-512 host (`desktop` Ryzen 9 9950X). On hosts lacking `x86-64-v4`, print clearly that AVX-512 execution was not tested on this CPU while still running the unit/QEMU fallback tests.
  - Differential parity against Rattle's interpreter across all three tiers (`SSE2`, `AVX2+FMA`, `x86-64-v4`) in debug, release, and ASan on an AVX-512 host, plus feature-override testing via Cargo feature `sets`.
  - **Feature-predicate testing:** test the pure CPUID/XCR0 tier-selection function with injected synthetic bitmasks missing **one required bit at a time** (including XCR0 ZMM/opmask state bits and each of `avx512f`, `bw`, `vl`, `dq`, `cd`, `avx2`, `fma`), since `qemu-user` TCG lacks AVX-512 and cannot distinguish individual AVX-512 sub-features. Keep QEMU (`qemu64`, Haswell `no-fma`) for end-to-end "no AVX-512 at all / no AVX2 / no FMA" execution checks.
  - Disassembly checks in [`mir2rs/tests/sets.rs`](/mir2rs/tests/sets.rs) and `mir2llvm` tests confirming `%zmm` appears only in the `x86-64-v4` copy.
  - Planted mistakes: missing `target_feature`, CPUID predicate ignoring one required bit (`avx512bw`, `avx512vl`, or XCR0), AVX2 copy calling into AVX-512 copy, and wrong `zmm` lane order — verify CI catches every one.
  - Measure code-size and compile-time delta on opt-in crates (`h264_transform`, `wire_simd`).

## Related

- [Widen h264_transform and rbsp::find to 512-bit Simd kernels](/quest/m19/avx512-simd-kernels.md) - exercises 64-byte vectors on this 3-tier dispatch

## Hosts

- linux - requires x86-64 Linux with `x86-64-v4` AVX-512 (e.g. `desktop` Ryzen 9 9950X) and `qemu-user` for fallback tests
- x86_64
