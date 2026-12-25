# [M] Replace mir2llvm IR text rewriting with typed emission, close safety gaps, and add SIMD fallback diagnostics

## Goal

Eliminate fragile post-hoc LLVM IR string-rewriting passes in `mir2llvm`, fix the live atomic-pointer `Fetch(Add|Sub)` divergence and `mir2rs` alignment/SIMD runtime safety traps, replace `mir2llvm`'s `x86-64-v` CPU-prefix check with explicit target features, and expose opt-in SIMD scalar-fallback diagnostics across `mir2llvm` and `mir2rs`.

Non-goals: refactoring `mir2rs`'s monomorphizer or `mir2rs/src/fold.rs` deduplication (owned by [`mir2rs-on-rattle-ir.md`](/quest/m13/mir2rs-on-rattle-ir.md)), closing `Bulk::Compare`/`roundeven`/`runtime.c` UB (owned by [`mir2llvm-soundness-and-tv.md`](/quest/m12/mir2llvm-soundness-and-tv.md)), or changing `mir2llvm-tv` verdict output (owned by [`mir2llvm-tv-diagnostics-and-contract.md`](/quest/m12/mir2llvm-tv-diagnostics-and-contract.md)).

## Plan

Culprit PR for the `mir2llvm` atomic pointer `Fetch` mismatch and `cpu.starts_with("x86-64-v")` `pshufb` fallback: [PR #184](https://github.com/kixel-ai/rattle2/pull/184).

Decided 2026-12-25:
- ✅ Replace `mir2llvm`'s `.replace('%', ...)` arm renaming, `"{\nentry:\n"` debug injection, `" i128 "` `wide.c` grep, unmemoized `has_cell`, and `triple().starts_with("a")` check with typed IR construction and explicit flags/matches (rejected: keeping text-scanning/rewriting passes on rendered LLVM IR).
- ✅ Keep SIMD scalar-fallback diagnostics opt-in (via a report hook / CLI flag) so normal builds stay quiet while kernel authors get exact `.rt` line, op/mode, and fallback-reason visibility on demand (rejected: printing warnings unconditionally during normal builds).

Implementation:

- **Typed LLVM IR emission in [`mir2llvm`](/mir2llvm):**
  - [`mir2llvm/src/emit.rs`](/mir2llvm/src/emit.rs): give each `dyn` dispatch arm its own scoped register prefix/allocator in `Code` instead of rewriting rendered IR via `.replace('%', ...).replace(&format!("%{label}.a"), "%a")`.
  - [`mir2llvm/src/debug.rs`](/mir2llvm/src/debug.rs): attach `!dbg` metadata through structured instruction emission (or explicit instruction records) rather than splitting rendered IR on `"{\nentry:\n"` and checking `line.starts_with("  ")`; memoize `has_cell()` with a visited/result map so recursive/deep types are walked once.
  - [`mir2llvm/src/library.rs`](/mir2llvm/src/library.rs): track an explicit `needs_wide_rt: bool` flag whenever codegen emits an `i128` helper-requiring op (`div`, `rem`, `itofp`, `fptoi`) instead of grepping emitted IR text for `" i128 "`.
  - [`mir2llvm/src/target.rs`](/mir2llvm/src/target.rs): implement `Target::is_arm()` with an exhaustive `match` over `Target` variants instead of `self.triple().starts_with("a")`.
- **Close live backend divergences & runtime safety traps:**
  - [`mir2llvm/src/intrinsic.rs`](/mir2llvm/src/intrinsic.rs): support `Intrinsic::Fetch(Binary::Add(Mode::Wrapping) | Binary::Sub(Mode::Wrapping), order)` on `Scalar::Pointer` with a `usize` byte-delta operand (matching [`mir2rs/src/body.rs`](/mir2rs/src/body.rs) instead of forcing `self.same(own, ty)` on the pointer type).
  - [`mir2rs/src/emit.rs`](/mir2rs/src/emit.rs): explicitly refuse types with `align > 4096` instead of emitting uncompilable `rt::Blob<{ align }, ...>` references beyond `Unit4096`.
  - [`mir2rs/src/simd.rs`](/mir2rs/src/simd.rs) (or `mir2rs-rt/src/simd.rs` if [`snek-test-caching-and-rt.md`](/quest/m9/ci-speedup/snek-test-caching-and-rt.md) lands first): enforce `const { assert!(R::BYTES <= 32) }` and `const { assert!(S::Narrow::BYTES == 16) }` next to the `[0u8; 32]` / `[0xffu8; 32]` / `[0u8; 16]` scratch buffers, and eliminate `.expect("every register can be kept")` by making `kept_in` infallible (`[T; N]` instead of `Option<[T; N]>`).
- **Explicit target features & opt-in SIMD fallback diagnostics:**
  - [`mir2llvm/src/vector.rs`](/mir2llvm/src/vector.rs) & [`mir2llvm/src/target.rs`](/mir2llvm/src/target.rs): replace `options.cpu.starts_with("x86-64-v")` with explicit target-feature flags (e.g., `has_ssse3` derived from known x86-64 microarchitectures and explicit `+ssse3`/feature overrides) so `--cpu haswell`, `skylake`, `znver4`, etc. emit `llvm.x86.ssse3.pshuf.b.128` instead of silently falling back to a 16-lane extract/select loop.
  - Add an opt-in SIMD lowering report in `mir2llvm` and `mir2rs` (exposed through `snek rs` / `snek c` diagnostic options) recording every vector op that lowers to scalar lanes with `.rt` `file:line`, MIR op/mode, lane type/count, and exact reason (e.g., `Add(Strict)` vs `Wrapping`, missing `ssse3`, unsupported lane width, `select_by_bits`).
  - Enrich [`mir2rs/src/fold.rs`](/mir2rs/src/fold.rs)'s `"no export that could use AVX2 or FMA"` refusal to list which internal functions use vectors and why none reached an export (e.g., callback wrappers suppressing `pick!`).
- **Proven vs tested & verification:**
  - **Proven:** only input Rattle MIR (64-bit). **Tested only:** `mir2llvm`, `mir2rs` / `mir2rs-rt`, and emitted LLVM IR / Rust code.
  - Add unit/integration tests for: `dyn` dispatch arm with `%a`-prefixed local registers; `needs_wide_rt` flag parity; `mir2llvm` atomic pointer `fetch_byte_add`/`fetch_byte_sub` parity against Rattle's interpreter; `mir2llvm` `pshufb` emission under `--cpu haswell` and `x86-64-v2`; `mir2rs` refusal on `align > 4096`; and SIMD fallback report output on a strict-mode vector add.
  - Run `just ci` on `linux` or `macos`.

## Related

- [Close mir2llvm, runtime.c, and mir2llvm-tv UB and float-rounding gaps](/quest/m12/mir2llvm-soundness-and-tv.md) - complementary `mir2llvm` UB fixes
- [Upgrade mir2llvm-tv diagnostics, solver error reporting, and shared LLVM contract](/quest/m12/mir2llvm-tv-diagnostics-and-contract.md) - shares LLVM IR contract with `mir2llvm`
- [Eliminate snek test translation, cross-compile, and cache-bust overhead](/quest/m9/ci-speedup/snek-test-caching-and-rt.md) - may extract `mir2rs/src/simd.rs` into `mir2rs-rt/src/simd.rs`
- [Migrate mir2rs onto rattle-ir's shared middle-end and sever snek-ffi from mir2rs](/quest/m13/mir2rs-on-rattle-ir.md) - retires `mir2rs/src/fold.rs` control-character protocols

## Hosts

- linux - runs from fetched MIR on `azure-arm`, `fedora`, or `desktop`
- macos - `mini`, for the same checks
