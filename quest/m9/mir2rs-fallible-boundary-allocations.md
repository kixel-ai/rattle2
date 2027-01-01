# [M] Make mir2rs boundary allocations explicit, fail-closed, and fallible

## Goal

Eliminate silent OOM-aborting heap conversions across `mir2rs`'s generated Rust boundary (`vec_incoming`, `vec_outgoing`, `TRef::to_owned`, and `zeroed_*`) by adding an opt-in fail-closed `[rs] no-boundary-alloc = true` manifest flag that refuses exports requiring hidden allocating `Vec<NonExact>` boundary conversions by name, plus fallible `TRef::try_to_owned() -> Result<T, std::collections::TryReserveError>` on views and `try_zeroed_box`/`try_zeroed_vec` on `[rs] zeroed` types, verified by allocation-failure sweeps, Miri leak checks, negative refusal tests, and native/`wasm32` runs.

Non-goals: wrapping every allocating Rust export signature in `Result<Ret, TryReserveError>`, extending `rattle-lower` to root MIR `Drop` impls for `Kind::Value` types (and the resulting generated-code bloat), rewriting already zero-alloc `is_exact` `Vec<T>` ownership transfers, or targeting deleted WasmGC (`m14`).

## Plan

Decided 2026-12-31 (maintainer, `/quest-import` for [`#868`](https://github.com/kixel-ai/snek/issues/868)):
- ✅ Add an opt-in fail-closed `[rs] no-boundary-alloc = true` flag refusing exports that require hidden allocating `Vec<NonExact>` boundary conversions (`vec_incoming`/`vec_outgoing`) by name — steering callers to zero-alloc opaque handles, `#[repr(C)]` `is_exact` types, or borrowed `TRef<'_>` views — AND add fallible `try_to_owned() -> Result<T, std::collections::TryReserveError>` on views plus `try_zeroed_box`/`try_zeroed_vec`, upholding `AGENTS.md`'s explicit-copies and fail-closed rules without breaking existing Rust export signatures or bloating generated code with `Kind::Value` MIR destructor roots (rejected: wrapping allocating exports in `Result<Ret, TryReserveError>` with `try_reserve_exact` + extending [`rattle-lower/src/safe.rs:488-503`](/rattle-lower/src/safe.rs#L488-L503) to root MIR destructors for `Kind::Value` types).

Verified baseline on `main`:
- Infallible boundary allocation sites in `mir2rs` and `mir2rs-rt`:
  - [`mir2rs/src/surface.rs:101-116`](/mir2rs/src/surface.rs#L101-L116): `vec_incoming` emits `.into_iter().map(|it| ...).collect::<Vec<_>>()` (`L110`) whenever `!is_exact`.
  - [`mir2rs/src/surface.rs:127-141`](/mir2rs/src/surface.rs#L127-L141): `vec_outgoing` emits `.into_iter().map(|it| ...).collect::<Vec<_>>()` (`L134`, chained onto `rt::vec_from` at `L139`) whenever `!is_exact`.
  - [`mir2rs/src/view.rs:434-480`](/mir2rs/src/view.rs#L434-L480): `Emitter::owned` emits infallible `String::from` (`L443`), `.to_vec()` (`L447`), and `.collect()` (`L450`), called from `view_text` (`L485-L626`) to generate `TRef::to_owned`.
  - [`mir2rs/src/boundary.rs:1113-1125`](/mir2rs/src/boundary.rs#L1113-L1125) and [`mir2rs-rt/src/rt.rs:1027-1056`](/mir2rs-rt/src/rt.rs#L1027-L1056): `zeroed_text` emits `zeroed_box`/`zeroed_vec` backed by `rt::zeroed_block`, which panics on capacity overflow and calls `std::alloc::handle_alloc_error` on OOM.
- Confirmed already-fallible / zero-alloc paths (no hidden conversion allocation):
  - [`mir2rs-rt/src/rt.rs:928-978`](/mir2rs-rt/src/rt.rs#L928-L978): `allocate`, `deallocate`, and `reallocate` return null on OOM or invalid layout so MIR's `fallible_allocations` handles failure directly.
  - [`mir2rs/src/surface.rs:105-108,130-131`](/mir2rs/src/surface.rs#L105-L108): `is_exact` `Vec<T>` transfers ownership zero-alloc via `rt::vec_parts`/`rt::vec_from`.
  - [`mir2rs/src/boundary.rs:346-410`](/mir2rs/src/boundary.rs#L346-L410) (and `is_apart` at `L303-L342`): `lent` moves shallow/borrowed values on the stack without heap allocation.
- Note: open [PR #858](https://github.com/kixel-ai/snek/pull/858) also edits `mir2rs/src/boundary.rs`, `mir2rs/src/surface.rs`, and `mir2rs-rt/src/rt.rs`; merge cleanly if it lands first.

Implementation steps:

1. **Add opt-in fail-closed `[rs] no-boundary-alloc = true` manifest flag:**
   - Add `#[serde(default)] pub no_boundary_alloc: bool` to `Rs` in [`snek-manifest/src/lib.rs:476-520`](/snek-manifest/src/lib.rs#L476-L520) (under `#[serde(deny_unknown_fields, rename_all = "kebab-case")]`).
   - Thread `no_boundary_alloc` through [`rattle-lower/src/library.rs`](/rattle-lower/src/library.rs) (alongside `zeroed`) and `snek/src/rs/cache.rs` (if translator-only `[rs]` settings are hashed into cache keys) into `mir2rs::emit::Request` / `Emitter`.
   - Audit every converter in [`mir2rs/src/surface.rs`](/mir2rs/src/surface.rs) and [`mir2rs/src/boundary.rs`](/mir2rs/src/boundary.rs) for hidden heap allocations (`collect`, `Vec::from_iter`, `to_vec`, `String::from`).
   - In [`mir2rs/src/boundary.rs:593-729`](/mir2rs/src/boundary.rs#L593-L729), `value_text` currently calls `incoming` and `outgoing` on every field and unconditionally emits `into_mir` and `from_mir` for every exported `Kind::Value` type, even when exports only expose a borrowed `TRef<'_>` view (such as `Entry` in `rattle/views`, which holds `Vec<Item>`). Under `no-boundary-alloc = true`, track which `Kind::Value` types are actually converted by value via an export parameter (`into_mir` reachable), export return (`from_mir` reachable), or exported `From`/`TryFrom` impl, skip emitting unused `into_mir`/`from_mir` converters for view-only types, and fail closed only when an allocating conversion (`vec_incoming` at `surface.rs:101-116`, `vec_outgoing` at `surface.rs:127-141`, or any other hidden heap converter) is reachable from an export or conversion impl — naming the offending export/impl, parameter or return position, and non-exact element/field type, and pointing callers to opaque handles, `#[repr(C)]` `is_exact` types, or borrowed `TRef<'_>` views.
2. **Add fallible `TRef::try_to_owned` and `try_zeroed_box`/`try_zeroed_vec`:**
   - In [`mir2rs-rt/src/rt.rs:1027-1056`](/mir2rs-rt/src/rt.rs#L1027-L1056), add stable-Rust fallible helpers (`try_zeroed_box<T>() -> Result<Box<T>, std::collections::TryReserveError>`, `try_zeroed_vec<T>(len: usize) -> Result<Vec<T>, std::collections::TryReserveError>`, plus fallible `String`/`Vec`/`Items` builders backed by `try_reserve_exact`) so both OOM and layout/capacity overflow return `TryReserveError` without aborting or panicking.
   - In [`mir2rs/src/boundary.rs:105-115,1113-1125`](/mir2rs/src/boundary.rs#L1113-L1125), reserve `"try_zeroed_box"` and `"try_zeroed_vec"` against method-name collisions and emit both on every `[rs] zeroed` type alongside existing `zeroed_box`/`zeroed_vec`.
   - In [`mir2rs/src/view.rs:434-626`](/mir2rs/src/view.rs#L434-L626), add a fallible counterpart to `Emitter::owned` (`try_owned`) and emit `pub fn try_to_owned(self) -> Result<T, std::collections::TryReserveError>` on both struct and enum views (reserving `"try_to_owned"` alongside `"to_owned"` at `L560` so field getters cannot collide). Ensure nested `String`, `Vec<Exact>`, `Vec<NonExact>`, arrays, tuples, `Option`, `Result`, and nested views allocate fallibly via `try_reserve_exact` + `?` and drop any partially built elements cleanly on failure at any allocation ordinal. Keep `to_owned(self) -> T` intact for callers that do not need fallible copies.
3. **Update docs and verification tests:**
   - Document `[rs] no-boundary-alloc = true`, `TRef::try_to_owned`, and `try_zeroed_box`/`try_zeroed_vec` in [`docs/mir2rs.md`](/docs/mir2rs.md) under `Large values of zeros` and `Borrowed views`, keeping verification tiers explicit.
   - Add negative refusal tests in [`mir2rs/tests/refuse.rs`](/mir2rs/tests/refuse.rs) (`cargo test -p mir2rs --test refuse`) proving that under `no-boundary-alloc = true`, exports requiring `vec_incoming` or `vec_outgoing` on `Vec<NonExact>` (directly or inside a by-value struct/enum/Result) fail closed by export and field/element name, while `is_exact` `Vec<T>`, opaque handles, and view-only `TRef<'_>` types (like `rattle/views`'s `Entry` holding `Vec<Item>` when only returned as `EntryRef<'_>`) continue to translate cleanly.
   - Add generated OOM sweep tests with a custom failing `#[global_allocator]` covering empty, single, and large outer/inner `Vec` and `String` fields, nested `Result`/`Option`/tuple/view shapes, OOM at every allocation ordinal (including partial collection mid-loop), `try_zeroed_box`, and `try_zeroed_vec`, asserting exact value/error agreement, zero aborts/panics, and zero leaks on native Rust, under `just miri`, and on `wasm32` (not WasmGC, deleted in `m14`).
   - Check every translated fixture function against Rattle's interpreter (`calls`/`interpreted`) and pass `just ci`.
   - **Verification tiers:** Rattle's `fallible_allocations` proof covers only 64-bit MIR; `mir2rs` translation, `no-boundary-alloc` refusal checks, `try_to_owned`, `try_zeroed_*`, `mir2rs-rt`, Miri leak checks, and native/`wasm32` OOM sweeps are **tested only**.

## Closes

- [mir2rs: converting nested Result/Vec values uses infallible collect() that aborts on OOM](https://github.com/kixel-ai/snek/issues/868)

## Related

- [PR #858](https://github.com/kixel-ai/snek/pull/858) - also edits `mir2rs/src/boundary.rs`, `mir2rs/src/surface.rs`, and `mir2rs-rt/src/rt.rs`

## Hosts

- linux - runs `mir2rs` refusal tests, custom-allocator OOM sweeps, `just miri`, `wasm32`, and `just ci`
