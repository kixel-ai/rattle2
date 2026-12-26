# [M] Close mir2llvm, runtime.c, and mir2llvm-tv UB and float-rounding gaps

## Goal

Eliminate the UB, allocator-alignment, and float-rounding divergences between Rattle's proven MIR semantics and `mir2llvm` / `mir2llvm/src/runtime.c`, tighten `mir2llvm-tv` so it catches null-pointer `memcmp` and self-overlapping `llvm.memcpy` UB, and align float/NaN and translation-validation scope documentation across `mir2llvm` and `mir2llvm-tv`.

Non-goals: upgrading `mir2llvm-tv` from uninterpreted floats to SMT `FloatingPoint` theory (`QF_FPBV`), validating post-`opt` LLVM IR, or proving `runtime.c` in AnTT.

## Plan

Culprit PR for the translation-validator modeling gaps: [PR #321](https://github.com/kixel-ai/rattle2/pull/321).

Decided 2026-12-25: ✅ lower `Rounding::TiesEven` to `@llvm.roundeven.*` (with fallback if a target lacks libm `roundeven`), document the default IEEE-754 FP-environment precondition and fix NaN docs, and keep `mir2llvm-tv`'s fast uninterpreted-float model while explicitly scoping its verdict claims to exact integer/memory semantics plus syntactic float-op matching (rejected: upgrading `mir2llvm-tv` to `QF_FPBV`; keeping ambient-mode `@llvm.rint`).

- **Guard zero-length `@memcmp` against C/LLVM null-pointer UB:**
  - Rattle's formal `Memory.antt` / `Bulk.antt` allows `Bulk::Compare(null, p, 0) == 0`, whereas libc `@memcmp(NULL, p, 0)` is C/LLVM UB (`nonnull` inference in `opt`).
  - In [`mir2llvm/src/body.rs`](/mir2llvm/src/body.rs), guard `Bulk::Compare` with a branch on `icmp eq i64 {size}, 0` returning `0` (or route through a `mir2llvm_compare_bytes` helper in [`mir2llvm/src/runtime.c`](/mir2llvm/src/runtime.c) that returns `0` when `size == 0`) so libc `@memcmp` is never called with `size == 0`.
  - In [`mir2llvm-tv/src/target.rs`](/mir2llvm-tv/src/target.rs), require target calls to libc `@memcmp` to prove `size != 0` and non-null `first`/`second` (or `first != 0 && second != 0` whenever reachable), so an unguarded `@memcmp` fails translation validation.
- **Tighten `llvm.memcpy` non-overlap check in `mir2llvm-tv`:**
  - In [`mir2llvm-tv/src/target.rs`](/mir2llvm-tv/src/target.rs) (`are_apart` and `may_overlap`), remove the `from == to` (`is_one`) exemption so `llvm.memcpy(p, p, size)` with `size > 0` is rejected per LLVM LangRef.
- **Lower `Rounding::TiesEven` to `@llvm.roundeven.*` and align float/NaN docs:**
  - In [`mir2llvm/src/code.rs`](/mir2llvm/src/code.rs), emit `@llvm.roundeven.*` instead of ambient-mode `@llvm.rint.*` (verify lowering on x86-64, ARM64, Windows, and Android; add a target-specific inline/runtime fallback only if any supported target emits an unresolved `roundeven` libcall).
  - Document the required default IEEE-754 floating-point environment (round-to-nearest-even, no FTZ/DAZ) for C/foreign callers in [`mir2llvm/src/lib.rs`](/mir2llvm/src/lib.rs) and the committed C/CPython axiom headers where applicable.
  - Fix [`mir2llvm/src/lib.rs`](/mir2llvm/src/lib.rs) to match Rattle's `Floats.antt`/`Value.antt` (a `Ty::Float` value may hold NaN bit patterns; only strict float operations prove non-NaN results).
  - Document explicitly in `mir2llvm-tv` (and [`README.md`](/README.md) if referenced there) that `mir2llvm-tv` models IEEE 754 float ops as uninterpreted functions in [`mir2llvm-tv/src/smt.rs`](/mir2llvm-tv/src/smt.rs) and validates exact integer/memory/control-flow semantics plus syntactic float-op correspondence on pre-`opt` IR.
- **Harden allocator alignment & reallocation bounds in `mir2llvm/src/runtime.c`:**
  - Strengthen `is_plain(size, align)` to `align <= MALLOC_ALIGN && size != 0 && (size & (align - 1)) == 0` (keeping `size != 0` so `mir2llvm_reallocate(..., 0, ...)` does not fall into `realloc(block, 0)`) so non-multiple `(size, align)` allocations allowed by Rattle `Memory.antt` (e.g. `(24, 16)`) cannot receive 8-byte-aligned blocks under allocators like `mimalloc` or `tcmalloc`.
  - Match `allocate`'s `size <= (size_t)INT64_MAX - (align - 1)` check in `mir2llvm_reallocate` instead of `new_size <= INT64_MAX`.
- **Proven vs tested & verification:**
  - **Proven:** only input Rattle MIR (64-bit). **SMT-validated (pre-`opt`, uninterpreted floats):** `mir2llvm-tv` targets. **Tested only:** `mir2llvm`, `runtime.c`, `opt`/`llc`, and `mir2llvm-tv` itself.
  - Add unit/TV regression tests for `Bulk::Compare(null, null, 0)` (passing on guarded `mir2llvm` and rejected by `mir2llvm-tv` on synthetic unguarded `@memcmp`), `llvm.memcpy(p, p, 4)` rejected by `mir2llvm-tv`, `Rounding::TiesEven` under non-default `fesetround(FE_TOWARDZERO)` returning ties-to-even, and `mir2llvm_allocate(24, 16)` / `mir2llvm_reallocate` boundary cases.
  - Run `cargo test -p mir2llvm -p mir2llvm-tv` and relevant `just ci` checks.

## Hosts

- linux - runs from fetched MIR on `azure-arm`, `fedora`, or `desktop`
- macos - `mini`, for the same checks
