# [M] Fix mir2rs enum discriminant drop, 32-bit NonZero UB, AVX2 helpers, and mir2rs-rt soundness

## Goal

Close verified Critical/High soundness, UB, codegen, and fail-closed bugs in [`mir2rs`](/mir2rs), [`mir2rs-rt`](/mir2rs-rt), and [`snek rs`](/snek/src/rs):

1. **Fix silent enum discriminant drop in [`mir2rs/src/boundary.rs`](/mir2rs/src/boundary.rs#L655) and lock discriminants in `layout_check` (`boundary.rs:736-782`):**
   - `value_text` drops ` = <discriminant>` (`{number}`) whenever any field of an enum variant carries doc comments, producing an exact `#[repr(uN/iN)]` Rust enum whose discriminants silently disagree with MIR (invalid-discriminant UB on writes from MIR, `unreachable_unchecked` UB on reads from Rust).
   - Emit `    {end}{number},` and add compile-time `const` assertions in `layout_check` verifying every variant's Rust discriminant equals `layout.tags[index]`.
2. **Close 32-bit `NonZero` zero-value UB bypasses in [`mir2rs/src/body.rs`](/mir2rs/src/body.rs#L460-L470,L693-L702,L1270-L1274,L1629-L1645):**
   - On 32-bit targets (`wasm32`, `armv7`, `i686`), `mir2rs` only inserts `rt::non_zero` checks on top-level `Construct(NonZero)` and top-level `Transmute(_, NonZero)` — leaving container `Intrinsic::Transmute` (e.g. `Transmute<usize, Held>` where `Held` contains `NonZero<usize>`), raw/field `Store`, and `Bulk` writes free to write `0` into live Rust `NonZero<usize>` storage (instant UB under `rustc` and Miri).
   - Recursively check all `NonZero` slots inside container transmutes on 32-bit targets and fail closed (or check) on typed raw/field `Store` writes into `NonZero`-bearing layouts. Leave `Bulk` out because it carries only erased addresses and a byte count, so it has no type information from which to identify a `NonZero` destination.
3. **Fix AVX2 `#[inline(always)]` recursive/out-of-line helper codegen ([`mir2rs/src/fold.rs`](/mir2rs/src/fold.rs#L108-L116)), shift wrapper type drop ([`mir2rs/src/fuse.rs`](/mir2rs/src/fuse.rs#L313-L317)), and latent `mir2rs` bugs:**
   - Keep `#[inline(always)]` on non-recursive leaf helpers inside `mod avx2` (preserving [`mir2rs/tests/sets.rs:199-202`](/mir2rs/tests/sets.rs#L199-L202) and the SIMD instruction counts documented in [`docs/simd.md:132`](/docs/simd.md)), and replace `#[inline(always)]` with `#[target_feature(enable = "avx2,fma")] #[inline]` **only** on helpers that are directly/mutually recursive or otherwise compiled out-of-line (e.g., taken as function pointers), so LLVM never compiles an out-of-line AVX2 helper without `+avx2` while non-recursive vector helpers remain inlined. Preserve regenerated `.lines` in `emit.rs:354-361` (`outline`).
   - Preserve constant operand types in `fuse.rs` so `body.rs::shift_call` handles cross-type shift amounts (e.g. shifting `Simd<u8, 16>` by `256:u32`) without hard-erroring; wire `Scalar::Float` into `body.rs:1147` (`Vector::AllOnesIf`) to activate the already-tested hardware float SIMD comparisons in `mir2rs-rt/src/simd.rs`; bind `core::ptr::read({place})` to a temp in `boundary.rs:407` (`lent()`); and validate operand types in `Overflowing*` carry and `WideningMul` (`body.rs:1569-1586`).
4. **Fix [`mir2rs-rt`](/mir2rs-rt/src/rt.rs) soundness & portability bugs and Miri/unit coverage:**
   - Cast 32-bit `c_int`/`u32` arguments to `c_long` when calling variadic Linux `syscall(FUTEX, ...)` (`rt.rs:1270-1293`) for musl / AAPCS64 ABI soundness.
   - Add direct unit tests in `mir2rs-rt/src/test.rs` (`allocate`/`reallocate`/`deallocate`, `vec_parts`, `Items`, `no_unwind`, unaligned `tag`/`put_tag`) and wire 32-bit + `-Zmiri-strict-provenance` Miri coverage (`mir2rs/tests/runs.rs:314`) into CI or `just miri`.
5. **Fix `mir2rs::build()` Cargo watch gaps ([`mir2rs/src/config.rs`](/mir2rs/src/config.rs#L85-L106,L204-L221,L475-L503)) and `snek rs verify-package` stray-file gap ([`snek/src/rs/package.rs`](/snek/src/rs/package.rs#L245-L256)):**
   - Emit `rerun-if-env-changed` for `HOME` / `LOCALAPPDATA` and add cycle detection to `walk_chain`. Cargo already treats a watched source directory recursively, so no per-nested-directory watch or `source_paths` expansion is needed.
   - Reject any stray non-`.rs` file or subdirectory inside `src/generated/` during `snek rs verify-package` (`check_generated`), and verify `Cargo.toml` in `layout()` defines `[package]`.

Non-goals: opaque `Debug`/`PartialEq`/`#[non_exhaustive]` (tracked in `quest/m9/mir2rs-*`), `Simd::exp_faithful` 32-bit sentinel (tracked in [`/quest/m19/portable-faithful-simd-sentinel.md`](/quest/m19/portable-faithful-simd-sentinel.md)), or `snek rs emit` multi-crate support (`#648`).

## Plan

Decided 2026-12-31 (orchestrator, `/quest-plan` read-only bug hunt):
- ✅ Fix all five `mir2rs` / `mir2rs-rt` / `snek rs` soundness and fail-closed bugs together with Miri + unit regression tests, and enforce enum discriminants mechanically at compile time in `layout_check` (rejected: patching `boundary.rs:655` without a compile-time discriminant check in `layout_check`; leaving container `Transmute` / raw `Store` 32-bit `NonZero` UB open).

1. **Enum discriminants & `layout_check` ([`mir2rs/src/boundary.rs`](/mir2rs/src/boundary.rs#L640-L785)):**
   - Fix line 655 to `writeln!(declared, "    {end}{number},")`.
   - In `layout_check`, emit `const` discriminant assertions for every exact `#[repr(uN/iN)]` enum variant (e.g. comparing discriminant byte/word written for each variant tag against `layout.tags[index]`) so any future codegen drift is a compile error.
   - Add a regression test in `mir2rs/tests/runs.rs` with a `#[repr(u8)]` data-carrying enum having explicit non-sequential discriminants (`10`, `20`) and field doc comments.

2. **32-bit `NonZero` soundness ([`mir2rs/src/body.rs`](/mir2rs/src/body.rs#L460-L470,L693-L702,L1270-L1274,L1629-L1645)):**
   - Add a recursive type walker `contains_non_zero(ty)` / `check_non_zero_fields(ty, value)` emitted under `#[cfg(target_pointer_width = "32")]` for `Intrinsic::Transmute` into any type containing `NonZero<usize>` / `NonZero<isize>` (structs, enums, tuples, arrays) and for typed `Store` operations writing into `NonZero`-bearing types, checking or aborting on zero. Do not attempt `Bulk`, whose erased address and byte count cannot identify the destination type.
   - Add a 32-bit Miri regression test extending `nonzero_fixture` (`mir2rs/tests/runs.rs:1475`) for container `Transmute<usize, Held>` and typed field stores.

3. **AVX2 helpers, `fuse.rs`, SIMD float comparisons, `mir2rs-rt`, and `config.rs` / `package.rs`:**
   - Update `fold.rs` (computing recursive/address-taken helpers in `mod avx2` and keeping `#[inline(always)]` on non-recursive leaf helpers so [`mir2rs/tests/sets.rs:199-202`](/mir2rs/tests/sets.rs#L199-L202) and [`docs/simd.md:132`](/docs/simd.md) instruction counts hold), `emit.rs`, `fuse.rs`, `body.rs`, `boundary.rs:407`, `mir2rs-rt/src/rt.rs`, `mir2rs/src/config.rs`, and `snek/src/rs/package.rs` per the Goal.
   - Add regression tests for recursive `#[inline(always)]` in `mod avx2` (while verifying non-recursive `f1_g` in `sets.rs:199-202` keeps `#[inline(always)]` and SIMD instruction counts in `docs/simd.md` do not regress), cross-type shift wrapper (`u8` vector shifted by `256:u32`), hardware float SIMD comparison emission, cyclic `walk_chain`, and stray files in `verify-package`. Keep zero-size allocation behavior consistent with the native and web backends instead of adding an invalid-alignment rejection test.

## Related

- [`/quest/m9/mir2rs-preserve-non-exhaustive.md`](/quest/m9/mir2rs-preserve-non-exhaustive.md) - coordinate `mir2rs/src/boundary.rs` edits with PR #799
- [`/quest/m9/mir2rs-opaque-debug.md`](/quest/m9/mir2rs-opaque-debug.md) - coordinate `mir2rs/src/boundary.rs` edits with PR #832
