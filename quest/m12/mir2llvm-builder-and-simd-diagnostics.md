# [M] Replace mir2llvm IR text rewriting with typed emission, fix atomic pointer Fetch, and add SIMD fallback diagnostics

## Goal

Eliminate fragile post-hoc LLVM IR string-rewriting passes in `mir2llvm`, fix `mir2llvm`'s live atomic-pointer `Fetch(Add|Sub)` divergence, replace `mir2llvm`'s `x86-64-v` CPU-prefix check with explicit target features, and expose opt-in `mir2llvm` SIMD scalar-fallback diagnostics (reporting function path and MIR statement index, plus `.rt` `file:line` where `Lines` is present).

Non-goals: touching `mir2rs` (frozen during `m9/graduate` per [`mir2rs-on-rattle-ir.md`](/quest/m13/mir2rs-on-rattle-ir.md); `mir2rs` safety fixes live in [`mir2rs-mirtext-and-rattle-ir-soundness.md`](/quest/m12/mir2rs-mirtext-and-rattle-ir-soundness.md)), generating `lines.sha256` for crates that lack it, closing `Bulk::Compare`/`roundeven`/`runtime.c` UB (owned by [`mir2llvm-soundness-and-tv.md`](/quest/m12/mir2llvm-soundness-and-tv.md)), or changing `mir2llvm-tv` verdict output (owned by [`mir2llvm-tv-diagnostics.md`](/quest/m12/mir2llvm-tv-diagnostics.md)).

## Plan

Culprit PR for the `mir2llvm` atomic pointer `Fetch` mismatch and `cpu.starts_with("x86-64-v")` `pshufb` fallback: [PR #184](https://github.com/kixel-ai/rattle2/pull/184).

Decided 2026-12-25:
- ✅ Replace `mir2llvm`'s `.replace('%', ...)` arm renaming, `"{\nentry:\n"` debug injection, `" i128 "` `wide.c` grep, unmemoized `has_cell`, and `triple().starts_with("a")` check with typed IR construction and explicit flags/matches (rejected: keeping text-scanning/rewriting passes on rendered LLVM IR).
- ✅ Keep `mir2llvm` SIMD scalar-fallback diagnostics opt-in (via a report hook / CLI flag) reporting function path + MIR statement index (with `.rt` `file:line` only when a crate has `lines.sha256`), and keep this quest strictly `mir2llvm`-only so it respects the `m9/graduate` `mir2rs` freeze (rejected: emitting warnings unconditionally; adding non-bug-fix `mir2rs` work here).

Implementation:

- **Typed LLVM IR emission in [`mir2llvm`](/mir2llvm):**
  - [`mir2llvm/src/emit.rs`](/mir2llvm/src/emit.rs): give each `dyn` dispatch arm its own scoped register prefix/allocator in `Code` instead of rewriting rendered IR via `.replace('%', ...).replace(&format!("%{label}.a"), "%a")`.
  - [`mir2llvm/src/debug.rs`](/mir2llvm/src/debug.rs): attach `!dbg` metadata through structured instruction emission (or explicit instruction records) rather than splitting rendered IR on `"{\nentry:\n"` and checking `line.starts_with("  ")`; memoize `has_cell()` with a visited/result map so recursive/deep types are walked once.
  - [`mir2llvm/src/library.rs`](/mir2llvm/src/library.rs): track an explicit `needs_wide_rt: bool` flag whenever codegen emits an `i128` helper-requiring op (`div`, `rem`, `itofp`, `fptoi`) instead of grepping emitted IR text for `" i128 "`.
  - [`mir2llvm/src/target.rs`](/mir2llvm/src/target.rs): implement `Target::is_arm()` with an exhaustive `match` over `Target` variants instead of `self.triple().starts_with("a")`.
- **Fix live atomic pointer `Fetch(Add|Sub)` divergence ([`mir2llvm/src/intrinsic.rs`](/mir2llvm/src/intrinsic.rs)):**
  - Support `Intrinsic::Fetch(Binary::Add(Mode::Wrapping) | Binary::Sub(Mode::Wrapping), order)` on `Scalar::Pointer` with a `usize` byte-delta operand (matching [`mir2rs/src/body.rs`](/mir2rs/src/body.rs) instead of forcing `self.same(own, ty)` on the pointer type).
- **Explicit target features & opt-in SIMD fallback diagnostics ([`mir2llvm/src/vector.rs`](/mir2llvm/src/vector.rs), [`mir2llvm/src/target.rs`](/mir2llvm/src/target.rs)):**
  - Replace `options.cpu.starts_with("x86-64-v")` with explicit target-feature flags (e.g., `has_ssse3` derived from known x86-64 microarchitectures and explicit `+ssse3`/feature overrides) so `--cpu haswell`, `skylake`, `znver4`, etc. emit `llvm.x86.ssse3.pshuf.b.128` instead of silently falling back to a 16-lane extract/select loop.
  - Add an opt-in SIMD lowering report in `mir2llvm` (exposed through `snek c` diagnostic options) recording every vector op that lowers to scalar lanes with function path, MIR statement index (plus `.rt` `file:line` when `Lines` data is present for the crate, never failing when absent), MIR op/mode, lane type/count, and exact reason (e.g., missing `ssse3`, unsupported swizzle width, non-hardware reduction).
- **Proven vs tested & verification:**
  - **Proven:** only input Rattle MIR (64-bit). **Tested only:** `mir2llvm` and emitted LLVM IR.
  - Add unit/integration tests for: `dyn` dispatch arm with `%a`-prefixed local registers; `needs_wide_rt` flag parity; `mir2llvm` atomic pointer `fetch_byte_add`/`fetch_byte_sub` parity against Rattle's interpreter; `mir2llvm` `pshufb` emission under `--cpu haswell` and `x86-64-v2`; and opt-in SIMD fallback report output on a scalar-lowered swizzle/fold both with and without `Lines`.
  - Run `just ci` on `linux` or `macos`.

## Related

- [Close mir2llvm, runtime.c, and mir2llvm-tv UB and float-rounding gaps](/quest/m12/mir2llvm-soundness-and-tv.md) - complementary `mir2llvm` UB fixes
- [Upgrade mir2llvm-tv diagnostics, solver error reporting, and typed LLVM opcodes](/quest/m12/mir2llvm-tv-diagnostics.md) - validates emitted `-O0` LLVM IR independently

## Hosts

- linux - runs from fetched MIR on `azure-arm`, `fedora`, or `desktop`
- macos - `mini`, for the same checks
