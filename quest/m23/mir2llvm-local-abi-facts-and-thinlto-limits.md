# [M] Push mir2llvm local fastcc ABI, IR facts, ThinLTO internalization, and wasm32 linking to hardware limits

## Goal

Close [`mir2llvm`](/mir2llvm)'s measured codegen gap against Rattle `-O3` (+37% instructions on `moq_wire`, +12% on `moq_track`, and +5.1% insns / 2.37× binary bloat under multi-CGU ThinLTO per [`docs/mir2llvm.md`](/docs/mir2llvm.md#what-it-builds)) using 100% locally sound MIR facts and linker/pipeline fixes that require **zero** upstream `kixel-ai/rattle` changes — mirroring every new IR attribute/fact in [`mir2llvm-tv`](/mir2llvm-tv) with negative controls and keeping only levers with measured wins across `x86-64`, `aarch64`, and `wasm32`.

Non-goals: emitting unproven/heuristic `noalias` or `inbounds` on general `&mut`/pointer parameters (tracked in [`/quest/m21/mir2llvm-consume-mir-opt-metadata.md`](/quest/m21/mir2llvm-consume-mir-opt-metadata.md) behind `kixel-ai/rattle#54`), adding `allockind`/`alloc-family` to allocator declarations (unsound with `fallible_allocations`), or enabling any lever without `mir2llvm-tv` validation and measured A/B wins.

## Plan

Decided 2027-01-02 (maintainer, `/quest-plan` root-causes & physics-limits audit):
- ✅ Harvest all locally sound LLVM IR attributes, internal `fastcc` ABI facts, higher SSA leaf scalarization (`MOST_LEAVES`), multi-CGU ThinLTO symbol internalization, wasm32 `llvm-link` runtime inlining, and `Intrinsic::Prefetch` lowering now in `mir2llvm` + `mir2llvm-tv` rather than waiting on upstream `kixel-ai/rattle#54` (rejected: leaving locally provable `fastcc` `sret`/`noalias`/`noundef`/stack-`inbounds`/`willreturn`, 2-leaf `Vec`/`String` stack spills, and 2.37× ThinLTO bloat unaddressed until `m21`).

Verified baseline on `main`:
- **Missing locally sound IR & `fastcc` ABI attributes ([`mir2llvm/src/emit.rs:470-517, 670-717, 911-927`](/mir2llvm/src/emit.rs#L470-L517), [`mir2llvm/src/body.rs:94, 315-322, 429-436, 780-818, 1335-1340, 1429-1444`](/mir2llvm/src/body.rs#L780-L818), [`mir2llvm/src/code.rs:598-602, 647-656, 1109`](/mir2llvm/src/code.rs#L598-L602), [`mir2llvm/src/value.rs:28-55`](/mir2llvm/src/value.rs#L28-L55)):**
  - `noundef` never appears anywhere in `mir2llvm/src/`.
  - Internal `fastcc` indirect returns (`%a0`) point to a fresh caller stack `alloca` or non-operand destination, yet emit bare `ptr %a0` without `noalias`, `sret`, `dereferenceable(N)`, `nonnull`, `align N`, or `writable`; indirect aggregate arguments emit bare `ptr %aN` without `dereferenceable(N)`, `align N`, `readonly`, or `captures(none)` where sound.
  - `willreturn` is emitted only on `@mir2llvm_compare_bytes` (`emit.rs:193, 204`), never on proven `#[total]` / `#![total]` functions recorded in the package interface.
  - `getelementptr inbounds` never appears in `mir2llvm/src/`, not even for constant/bounded field offsets into function-owned fixed-size stack `alloca`s.
  - `llvm.assume` covers only nonzero divisors (`code.rs:598-602`), omitting strict shift bounds (`b < width`) and signedness-changing same-width `exact_cast` non-negativity (`from.is_signed() != to.is_signed() => a >= 0`; same-signedness casts like `isize -> i64` preserve negative values per `mir2llvm-tv/src/source.rs:1108-1125`); `!range` covers only `bool` and non-niche enum tags, omitting `NonZero<T>`, `char`, and niche enums.
  - All statics emit mutable `global` (`emit.rs:911-927`); multi-unit shared statics become `hidden global`, blocking pre-ThinLTO constant folding.
- **2-scalar register cap ([`mir2llvm/src/form.rs:28-31`](/mir2llvm/src/form.rs#L28-L31)):** `MOST_LEAVES = 2` and `MOST_WORDS = 2` force 3-word structs like `Vec<T>` and `String` into `[N x i8]` stack allocas copied via `@llvm.memcpy` and passed by bare `ptr`.
- **Pipeline & intrinsic gaps ([`mir2llvm/src/whole.rs:40-46, 88-138`](/mir2llvm/src/whole.rs#L88-L138), [`mir2llvm/src/tools.rs:384`](/mir2llvm/src/tools.rs#L384), [`mir2llvm/src/web/package.rs:88-98, 152-186`](/mir2llvm/src/web/package.rs#L88-L98), [`mir2llvm/src/intrinsic.rs:47-58, 155`](/mir2llvm/src/intrinsic.rs#L47-L58)):**
  - Multi-CGU ThinLTO (`ld.lld -r`) does not internalize non-public symbols (measured +5.1% insns / 2.37× binary size on `moq_wire`).
  - Wasm32 compiles `module.o` and `runtime.o` separately instead of `llvm-link`ing before `opt`, blocking inlining of `mir2llvm_allocate`/`mir2llvm_compare_bytes`.
  - `runtime.c` compiles at `-O2` even in `-O3` builds, and `whole::settle` strips `target-cpu`/`target-features`/`tune-cpu`.
  - `Intrinsic::Prefetch` is a no-op; `Intrinsic::BlackBox` spills scalars to stack `alloca` with `~{memory}` clobber.

Implementation steps:

1. **Emit locally sound IR & internal `fastcc` ABI facts + `mir2llvm-tv` rules:**
   - Gate each fact cleanly under `mir2llvm::Facts` (64-bit / universal soundness distinguished strictly; never emit 64-bit-only assumptions on `wasm32`):
     - `noundef` on defined scalar/register params & returns; `nonnull` on `Type::NonNull` params/returns; `willreturn` on proven `#[total]` functions.
     - `noalias`, `dereferenceable(N)`, `nonnull`, `align N`, `writable` (and `sret` where valid) on internal `fastcc` indirect returns when the caller guarantees disjointness; `dereferenceable(N)` / `align N` on internal indirect aggregate params.
     - `getelementptr inbounds` strictly on verified-in-bounds offsets into function-owned fixed-size stack `alloca`s.
     - `llvm.assume` for strict shifts (`b < width`) and signedness-changing same-width `exact_cast` (`from.is_signed() != to.is_signed() => a >= 0`, never emitting `a >= 0` on same-signedness casts such as `isize -> i64`); `!range` for `NonZero<T>`, `char`, and niche enums; `constant` on immutable statics.
   - Extend [`mir2llvm-tv`](/mir2llvm-tv) to validate each new attribute/assumption and add planted-bug negative controls in [`mir2llvm-tv/tests/controls.rs`](/mir2llvm-tv/tests/controls.rs) proving spurious `noundef`/`noalias`/`inbounds`/`!range` and an erroneous `a >= 0` assumption on a negative `isize -> i64` exact cast fail validation.

2. **Benchmark raising `MOST_LEAVES` / `MOST_WORDS` (`form.rs:28-31`):**
   - Measure `MOST_LEAVES` / `MOST_WORDS` ∈ `{2, 3, 4}` (so `Vec<T>`/`String` and 3-field parser states live in SSA registers instead of `[N x i8]` stack allocas + `@llvm.memcpy`) across `moq_wire`, `moq_track`, `h264_transform`, `wire_simd`, and `wasm32` (cycles, instructions, stack frame bytes, register spills, and `.wasm` size). Keep the best measured value.

3. **Fix multi-CGU ThinLTO internalization, wasm32 runtime linking, `runtime.c` `-O3`, and `Prefetch`/`BlackBox`:**
   - Internalize non-exported symbols in multi-CGU ThinLTO (e.g., via linker export list / `--export-dynamic-symbol` / `llvm-lto2` resolution, verifying ELF, Mach-O, and COFF) so multi-CGU codegen matches single-unit instructions and binary size.
   - `llvm-link` wasm32 user + `runtime.bc` before `opt` so hot runtime helpers inline cleanly before `wasm-opt`, measuring `.wasm` size and runtime throughput via `just web-bench`.
   - Compile `runtime.c` at `-O3` for `-O3` builds without stripping `target-cpu`/`target-features` when targeting a non-baseline CPU.
   - Lower `Intrinsic::Prefetch` to `@llvm.prefetch` and keep scalar `Intrinsic::BlackBox` in registers (no `~{memory}` clobber).

4. **Per-lever physics-limit iteration and A/B verification:**
   - For each lever independently, run ≥5 alternating A/B trials via `quest gate` on `just llvm-bench run` (`x86-64` and `aarch64`) and `just web-bench` (`wasm32`), reporting median and range of instructions, cycles, wall time, and binary size; keep only measured wins and update [`docs/mir2llvm.md`](/docs/mir2llvm.md).

5. **Verification (proven vs SMT-validated vs tested):**
   - **Proven (64-bit Rattle MIR):** unchanged.
   - **SMT-validated (`mir2llvm-tv`, pre-`opt` LLVM IR):** `mir2llvm-tv --check-coverage --all-targets` passes with all new IR/ABI facts enabled and negative controls green.
   - **Tested only:** LLVM `-O3` codegen & ThinLTO, `just llvm`, `just llvm-web`, `just llvm-bench`, `just web-bench`, ASan/UBSan + differential interpreter parity, and `nix develop --command just ci`.

## Required

- [Redesign mir2llvm-tv pointer provenance around explicit MIR bases](/quest/m9/fix-mir2llvm-tv-provenance-soundness.md) - new `noalias` and `inbounds` facts rely on a sound pointer-provenance validator

## Related

- [Consume proved kixel-ai/rattle MIR optimization metadata in mir2llvm](/quest/m21/mir2llvm-consume-mir-opt-metadata.md) - upstream-gated general `noalias`/`inbounds` metadata (`#595`)
- [Close 8%-39% runtime gap vs Rattle O3](https://github.com/kixel-ai/snek/issues/595) - parent tracking issue
- [Port mir2llvm core to native Rattle](/quest/m24/rattle-mir2llvm-core.md) - native Rattle port inherits these IR/ABI rules

## Hosts

- linux - runs `mir2llvm-tv`, `just llvm-bench`, `just web-bench`, and `just ci`
- x86_64 - measures x86-64 instruction/cycle gap vs Rattle `-O3`
- aarch64 - measures ARM64 ThinLTO size/cycle gap and `just ci`
