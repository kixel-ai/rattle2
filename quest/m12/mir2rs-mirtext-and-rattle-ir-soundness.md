# [M] Close mir2rs, rattle/mirtext, and rattle-ir soundness and parity gaps

## Goal

Fix the verified soundness, safety, attribute-scoping, layout, parser/walker, and effect-analysis bugs across `rattle/mirtext`, `rattle-ir`, and `mir2rs`: stop `mirtext` from leaking `#![total]` across modules, missing `mod.rt` submodules, or omitting custom `Hash` impls; fail closed on missing `Shape` in `rattle-ir::ExportSchema`; mark `Rvalue::MulAdd` as `USES_SIMD`; align `rattle-ir` layout rules with Rattle's `Layout/Rules.antt`; fix `rattle-ir`'s `parse::vector` wrong-token refusal, `flow::operands` missing `Generic::Table*`, and `types::in_rattle` raw substring replacement; fix `mir2rs` 128-bit shift truncation, unchecked 32-bit/debug float-to-int casts, custom `Hash` overrides, missing `#[target_feature]` attributes inside `mod avx2`, unchecked `align > 4096` blobs, and unchecked `simd.rs` stack buffer bounds/`.expect()`.

Non-goals: migrating `mir2rs` onto `rattle-ir` (owned by [`mir2rs-on-rattle-ir.md`](/quest/m13/mir2rs-on-rattle-ir.md)) or proving `mirtext` / `rattle-ir` / `mir2rs` in AnTT.

## Plan

Culprit PRs: [PR #309](https://github.com/kixel-ai/rattle2/pull/309) (`rattle/mirtext`), [PR #336](https://github.com/kixel-ai/rattle2/pull/336) (`rattle-ir/src/export.rs`, `rattle-ir/src/typed/flow.rs`), [PR #61](https://github.com/kixel-ai/rattle2/pull/61) (`rattle-ir/src/parse.rs`), [PR #50](https://github.com/kixel-ai/rattle2/pull/50) (`rattle-ir/src/types.rs`).

- **Fix `rattle/mirtext/src/interface.rt` extraction bugs:**
  - Save and restore `Reader.is_total` around `ItemKind::Module` recursion (and reset before reading `expansion`) so `#![total]` inside a nested submodule never leaks to sibling/parent functions or macro output.
  - When `ItemKind::Module { name, items: None }` resolves a submodule file, fall back to `{folder}/{name}/mod.rt` if `{folder}/{name}.rt` does not exist (matching Rattle and `snek_standing`).
  - Record `("core::hash", "Hash")` in `Shape.implements` alongside `Clone`/`Debug`/`PartialEq`/`Eq`.
- **Fix `mir2rs` codegen and boundary soundness:**
  - In [`mir2rs/src/ops.rs`](/mir2rs/src/ops.rs), replace `{b} as u64` on `Binary::Shl(Mode::Strict)` / `Shr(Mode::Strict)` and `ops::funnel` with `u64::try_from({b}).unwrap_or(u64::MAX)` so `u128`/`i128` shift amounts like `1u128 << 64` do not truncate to `0` and bypass `rt::must`.
  - In [`mir2rs/src/ops.rs`](/mir2rs/src/ops.rs) and [`mir2rs/src/rt.rs`](/mir2rs/src/rt.rs), route all `Cast::Exact | Cast::Truncating` float-to-int casts (not just `isize`/`usize`) through an `rt::float_to_int` helper that checks finiteness and integer bounds via `rt::must(...)` on 32-bit targets and debug builds before calling `to_int_unchecked`.
  - In [`mir2rs/src/boundary.rs`](/mir2rs/src/boundary.rs), suppress `#[derive(Hash)]` when `shape.implements` reports a manual (non-derived) `Hash` impl, matching the existing `PartialEq`/`Eq`/`Clone`/`Debug` suppression rules.
  - In [`mir2rs/src/fold.rs`](/mir2rs/src/fold.rs), emit `#[target_feature(enable = "avx2,fma")] #[inline]` (instead of bare `#[inline(always)]` without `target_feature`) on all helpers inside `mod avx2` so out-of-line emission cannot cause ABI/ISA mismatch.
  - In [`mir2rs/src/emit.rs`](/mir2rs/src/emit.rs), refuse types with `align > 4096` explicitly instead of emitting uncompilable `rt::Blob<{ align }, ...>` references beyond `Unit4096`.
  - In [`mir2rs/src/simd.rs`](/mir2rs/src/simd.rs) (or `mir2rs-rt/src/simd.rs` if [`snek-test-caching-and-rt.md`](/quest/m9/ci-speedup/snek-test-caching-and-rt.md) lands first), add `const { assert!(R::BYTES <= 32) }` and `const { assert!(S::Narrow::BYTES == 16) }` next to the fixed stack scratch buffers and make `kept_in` infallible so the included runtime contains no `.expect(...)`.
- **Fix `rattle-ir` export, effect, layout, parser, walker, and doc gaps:**
  - In [`rattle-lower/src/export.rs`](/rattle-lower/src/export.rs), make `ExportSchema::check_safe()` fail closed on `Structure::Hidden` when `it.shape.is_none()` instead of treating missing shapes as non-linear and destructor-free.
  - In [`rattle-lower/src/mono/effects.rs`](/rattle-lower/src/mono/effects.rs), set `EffectFlags::USES_SIMD` for `Rvalue::MulAdd(..)` so upcoming `mir2rs-on-rattle-ir` migration preserves AVX2+FMA dispatch.
  - In [`rattle-ir/src/layout.rs`](/rattle-ir/src/layout.rs), parameterize `int_max_align` per target in `tag_size` (matching Rattle `Layout/Rules.antt:203`), use `checked_mul` and verify `count.is_power_of_two()` for `Type::Simd`, and validate that `repr.orders` entries are valid permutations.
  - In [`rattle-ir/src/parse.rs`](/rattle-ir/src/parse.rs) (`vector()`), refuse the already-consumed `word` in the fallback arm instead of calling `self.next()?` and refusing the following token.
  - In [`rattle-typed/src/flow.rs`](/rattle-typed/src/flow.rs) (`operands`, `in_callee`, `in_rvalue`), visit operands inside `Generic::Table(op)` and `Generic::TablePart(op, _)` across `Callee::Function`, `Callee::Method`, `Statement::ReadConstant`, `Rvalue::SizeFrom`, `Rvalue::AlignFrom`, and `Rvalue::IsSame`.
  - In [`rattle-ir/src/types.rs`](/rattle-ir/src/types.rs) (`in_rattle`), replace raw substring `.replace("usize", "u64").replace("isize", "i64")` with whole-token/segment replacement so identifiers containing `"usize"` or `"isize"` as substrings (e.g. `disize`) are not corrupted.
  - Align the float/NaN doc comment in [`rattle-ir/src/interface.rs`](/rattle-ir/src/interface.rs) with [`rattle-ir/src/surface.rs`](/rattle-ir/src/surface.rs) and Rattle `Floats.antt`.
- **Proven vs tested & verification:**
  - **Proven:** only input Rattle MIR. **Tested only:** `mirtext` (`#![dialect(Rust)]`), `rattle-ir`, and `mir2rs`.
  - Add targeted unit/refusal tests for: submodule `#![total]` non-leakage, `foo/mod.rt` extraction, manual `impl Hash` not overridden by `mir2rs`, `1u128 << 64` strict shift trapping in debug/32-bit, `f64::NAN`/`1e30` exact cast to `i32` aborting in debug/32-bit, `mir2rs` refusal on `align > 4096`, `ExportSchema::check_safe` rejecting `Structure::Hidden` with `shape: None`, `EffectTable` setting `USES_SIMD` on `MulAdd`, `layout.rs` SIMD overflow / non-power-of-2 / invalid `repr.orders` rejection, `parse::vector` refusing the unknown keyword, `flow::operands` reporting `Generic::Table*` reads, and `in_rattle` preserving `foo::disize`.
  - Rebuild `mirtext` and run `just ci` on x86-64 Linux.

## Related

- [Migrate mir2rs onto rattle-ir's shared middle-end and sever snek-ffi from mir2rs](/quest/m13/mir2rs-on-rattle-ir.md) - relies on `EffectFlags::USES_SIMD` for `MulAdd` and fail-closed `ExportSchema::check_safe`
- [Eliminate snek test translation, cross-compile, and cache-bust overhead](/quest/m9/ci-speedup/snek-test-caching-and-rt.md) - may extract `mir2rs/src/simd.rs` into `mir2rs-rt/src/simd.rs`

## Hosts

- linux - `rattle/mirtext` builds with Rattle on x86-64 Linux
- x86_64
