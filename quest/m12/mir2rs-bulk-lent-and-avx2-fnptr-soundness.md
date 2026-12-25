# [S] Fix mir2rs zero-length bulk UB, shared-borrow Vec lent UB, and AVX2 function-pointer identity

## Goal

Eliminate three remaining Rust UB and semantic-divergence bugs in `mir2rs`: guard zero-length `Bulk::{Copy, CopyNonoverlapping, Fill}` calls against null-pointer UB, eliminate Stacked/Tree Borrows UB when `lent()` converts a shared `&T` containing `Vec`/`String` via `core::ptr::read` + `Vec::as_mut_ptr()`, and emit canonical `mir::` function-pointer addresses across `mod avx2` so `fn_ptr == fn_ptr` never diverges under `avx2 = true`.

Non-goals: refactoring `mir2rs` onto `rattle-ir` (frozen during `m9/graduate` per [`mir2rs-on-rattle-ir.md`](/quest/m13/mir2rs-on-rattle-ir.md)) or duplicating the `ops.rs` / `fold.rs` `#[target_feature]` fixes already claimed by [`mir2rs-mirtext-and-rattle-ir-soundness.md`](/quest/m12/mir2rs-mirtext-and-rattle-ir-soundness.md).

## Plan

Culprit PRs: [PR #7](https://github.com/kixel-ai/rattle2/pull/7) (`mir2rs/src/body.rs` unguarded `Bulk::{Copy, CopyNonoverlapping, Fill}`), [PR #52](https://github.com/kixel-ai/rattle2/pull/52) (`mir2rs/src/boundary.rs::lent` + `rt::vec_parts`), and [PR #234](https://github.com/kixel-ai/rattle2/pull/234) (`mir2rs/src/fold.rs` `mod avx2` duplicating function-pointer targets).

Decided 2026-12-25:
- ✅ Land these three targeted `mir2rs` soundness fixes directly in `m12` (respecting the `m9/graduate` refactor freeze, matching [`mir2rs-mirtext-and-rattle-ir-soundness.md`](/quest/m12/mir2rs-mirtext-and-rattle-ir-soundness.md)) and keep `mir2rs-on-rattle-ir.md` preserving them on migration (rejected: deferring live Rust/Miri UB behind `m9/graduate`, or editing the already-claimed PR #373 quest).
- ✅ Canonicalize `Rvalue::FunctionPointer` addresses to the single `mir::` copy rather than cloning a parallel vtable/fn-pointer identity table inside `mod avx2` (rejected: allowing `mir::avx2::f as *const () != mir::f as *const ()`).

Implementation:

- **Guard zero-length `Bulk::{Copy, CopyNonoverlapping, Fill}` ([`mir2rs/src/body.rs`](/mir2rs/src/body.rs), [`mir2rs/src/rt.rs`](/mir2rs/src/rt.rs)):**
  - Rattle's `Memory.antt` / `Bulk.antt` allows null pointers when `size == 0`, whereas `core::ptr::{copy, copy_nonoverlapping, write_bytes}` require non-null pointers even for zero bytes.
  - Add `#[inline(always)]` `rt::{copy_bytes, copy_bytes_nonoverlapping, fill_bytes}` helpers in `mir2rs/src/rt.rs` (matching `rt::compare_bytes`) that return early on `size == 0`, and emit them from `mir2rs/src/body.rs` for `Bulk::Copy`, `Bulk::CopyNonoverlapping`, and `Bulk::Fill`.
- **Eliminate shared-`&T` `core::ptr::read` + `Vec::as_mut_ptr()` UB in `lent()` ([`mir2rs/src/boundary.rs`](/mir2rs/src/boundary.rs), [`mir2rs/src/surface.rs`](/mir2rs/src/surface.rs), [`mir2rs/src/rt.rs`](/mir2rs/src/rt.rs)):**
  - When `is_mut == false` in `mir2rs/src/boundary.rs::lent()`, do not emit `core::ptr::read(place)` into `self.incoming(...)` -> `rt::vec_parts` (which constructs a duplicate owned `Vec` and calls `as_mut_ptr()`, asserting unique mutable provenance over a shared `&T`'s buffer).
  - Add `rt::vec_ref_parts<T>(items: &Vec<T>) -> (*const u8, usize, usize)` using `items.as_ptr().cast()` (and a shared-reference conversion path in `mir2rs/src/surface.rs` / `boundary.rs` that projects fields from `&*place` by reference without `core::ptr::read` or `as_mut_ptr()`), keeping `core::ptr::read` + `rt::vec_parts` + `core::ptr::write` strictly for `is_mut == true`.
- **Canonicalize `Rvalue::FunctionPointer` addresses across `mod avx2` ([`mir2rs/src/body.rs`](/mir2rs/src/body.rs), [`mir2rs/src/emit.rs`](/mir2rs/src/emit.rs)):**
  - Emit a canonical `mir::` path (e.g. `crate::mir::{name} as *const () as *mut u8`, matching `mir2rs/src/fold.rs`'s `$crate::mir::` convention — check whether any test includes generated code inside a nested module and use a module-relative canonical path if so) in `body.rs::function_pointer` and `emit.rs` `Purpose::Pointer` arms so taking a function pointer inside `mod avx2` yields the exact same address as outside `mod avx2`.
- **Proven vs tested & verification:**
  - **Proven:** only input Rattle MIR (64-bit). **Tested only:** `mir2rs`, `mir2rs/src/rt.rs`, and generated Rust.
  - Add Miri tests (`just miri`) covering zero-length `Bulk::{Copy, CopyNonoverlapping, Fill}` with null pointers and a shared `&T` containing `Vec`/`String` passed through `lent()` while another shared reference to its elements remains live across the call.
  - Add an `avx2 = true` test comparing a function pointer produced inside an AVX2-cloned function against one produced outside `mod avx2` (including `dyn` `Purpose::Pointer`).
  - Run `just ci` and `just miri`.

## Related

- [Close mir2rs, rattle/mirtext, and rattle-ir soundness and parity gaps](/quest/m12/mir2rs-mirtext-and-rattle-ir-soundness.md) - sibling `m12` `mir2rs` soundness quest (currently open PR)
- [Migrate mir2rs onto rattle-ir's shared middle-end and sever snek-ffi from mir2rs](/quest/m13/mir2rs-on-rattle-ir.md) - must preserve these fixes when migrating `mir2rs`
- [Eliminate snek test translation, cross-compile, and cache-bust overhead](/quest/m9/ci-speedup/snek-test-caching-and-rt.md) - may extract `mir2rs/src/rt.rs` into `mir2rs-rt`

## Hosts

- linux - runs from fetched MIR on `azure-arm`, `fedora`, or `desktop`
- macos - `mini`, for the same checks
