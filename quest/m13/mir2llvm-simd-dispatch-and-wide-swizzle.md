# [M] Add leaf-outlined runtime AVX2+FMA dispatch and 32-byte hardware swizzles to mir2llvm

## Goal

Bring native `mir2llvm` libraries (`snek c` and `snek ffi` across C, C++, Python, Go, Swift, Kotlin, Node, and React Native) up to parity with `mir2rs` on x86-64 and ARM64 SIMD kernels: emit leaf-outlined runtime AVX2+FMA dispatch clones on x86-64 (zero code emitted for non-SIMD crates, no re-dispatch inside hot loops, and freestanding CPUID+XGETBV detection across Linux/macOS/Android/Windows), lower 32-byte and 32-lane `Vector::Swizzle` ops to hardware NEON `tbl1`/`tbl2` and x86-64 `pshufb`/`avx2.pshuf.b` instead of 32-iteration scalar loops, and SMT-validate both the AVX2 clones and the new swizzle intrinsics in `mir2llvm-tv`.

Non-goals: adding AVX-512 dispatch (retired), touching `mir2rs` (leaf-outlined dispatch in `mir2rs` is owned by [`per-function-simd-dispatch.md`](/quest/m13/per-function-simd-dispatch.md)), replacing `mir2llvm`'s IR text rewriters or adding scalar-fallback reports (owned by [`mir2llvm-builder-and-simd-diagnostics.md`](/quest/m12/mir2llvm-builder-and-simd-diagnostics.md)), or proving `runtime.c`/`opt`/`llc` in AnTT.

## Plan

Decided 2026-12-25:
- ✅ Use `EffectTable::has_direct_simd(id: MonoFuncId) -> bool` (adding it to [`rattle-ir/src/mono/effects.rs`](/rattle-ir/src/mono/effects.rs) if [`per-function-simd-dispatch.md`](/quest/m13/per-function-simd-dispatch.md) has not landed yet, or reusing it directly if present) so `mir2llvm` clones **only** direct SIMD/FMA functions and their transitive `FuncKind::Body` callees — emitting zero extra functions or dispatch checks on non-SIMD crates (`moq_wire`, `moq_auth`, `slab`) — and enable `Options.runtime_avx2` by default in `snek c` for x86-64 targets when `--cpu` is unset while keeping `Options::default().runtime_avx2 == false` (rejected: locking shipped native x86-64 libraries to SSE2 forever; rejected: cloning entire non-SIMD call graphs; rejected: adding AVX-512 tiers).
- ✅ Implement `bool mir2llvm_has_avx2_fma(void)` in freestanding [`mir2llvm/src/runtime.c`](/mir2llvm/src/runtime.c) using inline `cpuid` (leaf 1 OSXSAVE+AVX+FMA, leaf 7 subleaf 0 AVX2) + `xgetbv(0)` (XMM+YMM OS state) cached in an `_Atomic int` with relaxed loads, returning `false` on non-x86-64 targets so zero libc or compiler-rt `__cpu_model` symbols are needed on Linux, macOS, Android, or freestanding Windows MSVC (rejected: calling `__builtin_cpu_supports`, which pulls in compiler-rt `__cpu_model` and breaks freestanding Windows/cross builds).
- ✅ Lower 32-byte `Vector::Swizzle` on x86-64 SSSE3/AVX2 via two saturating-offset `pshufb` lookups combined with `or` (`uadd_sat(idx, 0x70)` on low 16B and `uadd_sat(idx ^ 0x10, 0x70)` on high 16B — exact for all 256 byte indices since `0..15` sets bit 7 on high, `16..31` maps to `0..15` on high and sets bit 7 on low, and `32..255` sets bit 7 on both) and on ARM64 NEON via `@llvm.aarch64.neon.tbl2`, SMT-validating every new intrinsic and dispatch clone in `mir2llvm-tv` (keeping `mir2llvm-tv/src/llvm.rs`'s allowlist independent of `mir2llvm`).

Implementation:

- **Direct-SIMD query on `EffectTable` ([`rattle-ir/src/mono/effects.rs`](/rattle-ir/src/mono/effects.rs), or `rattle-lower/src/mono/effects.rs` if split):**
  - If [`per-function-simd-dispatch.md`](/quest/m13/per-function-simd-dispatch.md) has not yet landed, add non-transitive `has_direct_simd(id: MonoFuncId) -> bool` on `EffectTable`, set strictly when a `FuncKind::Body` function's own `scope.locals` contains `Type::Simd(..)` or its own body contains `Statement::Vector` or `Rvalue::MulAdd` (never set by conservative `EffectFlags::ALL` seeds on stand-ins, foreign imports, or indirect calls). Reuse it unchanged if already present.
- **Freestanding CPUID+XGETBV probe ([`mir2llvm/src/runtime.c`](/mir2llvm/src/runtime.c), [`mir2llvm/src/emit.rs`](/mir2llvm/src/emit.rs)):**
  - Define `bool mir2llvm_has_avx2_fma(void)` in `mir2llvm/src/runtime.c` (atomic relaxed cache `0 = unknown, 1 = no, 2 = yes`; on `#if defined(__x86_64__) || defined(_M_X64)` verify max leaf >= 7, leaf 1 ECX bits 27 (`OSXSAVE`), 28 (`AVX`), and 12 (`FMA`), `xgetbv(0)` low bits `0x6`, and leaf 7 subleaf 0 EBX bit 5 (`AVX2`); return `false` on non-x86-64 targets).
  - Add `declare zeroext i1 @mir2llvm_has_avx2_fma() nounwind` to `DECLARATIONS` in `mir2llvm/src/emit.rs` (dead-stripped by `internalize,globaldce` on crates without SIMD leaves).
- **Leaf-outlined AVX2+FMA emission ([`mir2llvm/src/lib.rs`](/mir2llvm/src/lib.rs), [`mir2llvm/src/emit.rs`](/mir2llvm/src/emit.rs), [`mir2llvm/src/body.rs`](/mir2llvm/src/body.rs), [`snek/src/c.rs`](/snek/src/c.rs)):**
  - Add `pub runtime_avx2: bool` to `mir2llvm::Options` (default `false` in `Options::default()`). In `snek/src/c.rs`, add optional `--cpu` and default `runtime_avx2 = !target.is_arm() && task.cpu.is_none()`.
  - When `options.runtime_avx2 && !options.target.is_arm() && options.cpu.is_empty()`:
    - Compute `roots = { id | unit.effects.has_direct_simd(id) }` and `cloned` = transitive closure of `FuncKind::Body` direct callees reachable from `roots`. If `roots` is empty, emit identical IR to today (`#1` omitted).
    - Emit attribute group `#1 = { nounwind "target-features"="+avx2,+fma,+ssse3,+sse4.1,+sse4.2,+popcnt,+bmi,+bmi2" ... }` (matching `#0`'s `sanitize_address` and `traceable()` flags).
    - For each `id` in `cloned`: emit `@<sym>.base` (`#0`, calling `.base` for cloned direct callees) and `@<sym>.avx2` (`#1`, emitted with AVX2+FMA+SSSE3 features active in `vector.rs` and calling `.avx2` for cloned direct callees so hot loops never re-dispatch).
    - For each entry root `id` in `roots` (and any cloned callee directly exported or referenced by function pointer / `dyn` dispatch): emit `@<sym>` (`#0`) as a 2-branch dispatch stub calling `@mir2llvm_has_avx2_fma()` and forwarding exact parameters to `tail call fastcc @<sym>.avx2(...)` or `tail call fastcc @<sym>.base(...)`.
    - Coordinate cleanly with [`mir2llvm-builder-and-simd-diagnostics.md`](/quest/m12/mir2llvm-builder-and-simd-diagnostics.md)'s explicit target-feature flags (sharing one `Features { ssse3, avx2, fma, neon }` helper derived from `options.cpu` and active clone tier `#0`/`#1`).
- **32-byte and 32-lane hardware `Swizzle` lowering ([`mir2llvm/src/vector.rs`](/mir2llvm/src/vector.rs)):**
  - **ARM64 NEON** (baseline ARMv8-A, no runtime dispatch required):
    - `size == 16, count == 32`: split indices into two `<16 x i8>` halves, emit two `@llvm.aarch64.neon.tbl1.v16i8` calls, concatenate via `shufflevector`.
    - `size == 32, count in {8, 16, 32}`: split table into two `<16 x i8>` halves (`lo`, `hi`), emit `@llvm.aarch64.neon.tbl2.v8i8` / `@llvm.aarch64.neon.tbl2.v16i8` (twice + `shufflevector` for `count == 32`), relying on hardware zeroing for indices `>= 32`.
  - **x86-64 SSSE3/AVX2** (enabled inside `#1` AVX2 clones or static `--cpu` with SSSE3/AVX2):
    - `size == 16, count == 32` (when `avx2`): broadcast `<16 x i8>` table to `<32 x i8>` via `shufflevector`, saturating-add `0x70` (`@llvm.uadd.sat.v32i8`), emit `@llvm.x86.avx2.pshuf.b`.
    - `size == 32, count == 16` (when `ssse3`) and `size == 32, count == 32` (when `avx2`): split table into low/high 16-byte halves (broadcasting each half to `<32 x i8>` for `count == 32`), compute `lo = pshufb(lo_tbl, uadd_sat(idx, 0x70))` and `hi = pshufb(hi_tbl, uadd_sat(xor(idx, 0x10), 0x70))`, and combine with `or`.
- **Independent SMT validation in [`mir2llvm-tv`](/mir2llvm-tv):**
  - In `mir2llvm-tv/src/llvm.rs`, independently add `declare zeroext i1 @mir2llvm_has_avx2_fma() nounwind` to `DECLARATIONS`, accept the exact `#1` AVX2+FMA `target-features` attribute group, and accept `aarch64-unknown-linux-gnu`'s datalayout/triple in `TARGET` (preserving `mir2llvm-tv`'s strict independence from `mir2llvm`).
  - In `mir2llvm-tv/src/target.rs`, model `@llvm.x86.avx2.pshuf.b` (lane-local 128-bit `pshufb` on `<32 x i8>`), `@llvm.aarch64.neon.tbl1.v{8,16}i8`, and `@llvm.aarch64.neon.tbl2.v{8,16}i8`.
  - In `mir2llvm-tv/src/module.rs`, recognize a 2-branch `@mir2llvm_has_avx2_fma()` dispatch stub forwarding identical arguments to two callees (`base`, `avx2`) and enqueue both callees against the same MIR `Symbol::Function` so both SSE2 and AVX2+FMA clones are independently SMT-validated against MIR.
- **Proven vs SMT-validated vs tested & verification:**
  - **Proven** by Rattle: only the input 64-bit MIR (unchanged).
  - **SMT-validated (pre-`opt`, uninterpreted floats):** `mir2llvm-tv` validates `h264_transform` and `wire_simd` under `runtime_avx2 = true` (both `.base` and `.avx2` clones + dispatch stubs), plus a 32-byte/32-lane `Swizzle` MIR fixture under both x86-64 AVX2 and ARM64 NEON LLVM IR.
  - **Tested only:** `mir2llvm_has_avx2_fma` CPUID+XGETBV probe, `opt`/`llc`, cross-target linking, and execution parity:
    - Replay `h264_transform` and `wire_simd` compiled with `runtime_avx2 = true` on native AVX2+FMA **and** under `qemu-x86_64 -cpu qemu64` (`no-avx2`/`no-fma`) confirming zero `SIGILL` and exact parity against Rattle's interpreter.
    - Check emitted IR/disassembly confirming `%ymm`/FMA instructions inside `.avx2` clones for `h264_transform`/`wire_simd` and zero `.avx2` clones or `mir2llvm_has_avx2_fma` calls in `moq_wire`/`slab`.
    - Cross-compile `runtime.c` + a 32-byte swizzle library for all `Target::ALL` (including ARM64 and Windows MSVC) verifying zero undefined host symbols (`check_calls`), report before/after `mir2llvm/bench/bench.py` numbers on `h264_transform` and `wire_simd` (and ARM64 NEON via `just on azure-arm` where available), and run `just ci`.

## Related

- [Add leaf-outlined AVX2 dispatch, SSSE3/SSE4.1 register ops, and SIMD scalarization diagnostics](/quest/m13/per-function-simd-dispatch.md) - complementary `mir2rs` leaf-outlined dispatch sharing `EffectTable::has_direct_simd`
- [Replace mir2llvm IR text rewriting with typed emission, fix atomic pointer Fetch, and add SIMD fallback diagnostics](/quest/m12/mir2llvm-builder-and-simd-diagnostics.md) - also cleans up target-feature flags in `mir2llvm/src/vector.rs`
- [Scale mir2llvm-tv fact slicing, wide SIMD swizzles, and periodic large aggregates](/quest/m12/mir2llvm-tv-scaling.md) - keeps 32-byte swizzle SMT queries compact in `mir2llvm-tv`

## Hosts

- linux - verifies native AVX2+FMA execution alongside `qemu-x86_64` `no-avx2`/`no-fma` fallback and `mir2llvm-tv` on x86-64 Linux
- x86_64
