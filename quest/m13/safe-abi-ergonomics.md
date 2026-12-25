# [M] Support fixed-array refs, scalar &mut, NonZero/Range, and non-mangled exports on safe Rust boundaries

## Goal

Eliminate repetitive consumer wrapper types and brittle mangled `snek.toml` export lists across `kodecs` and `moq` crates by extending `rattle-ir`'s canonical `ExportSchema` and `mir2rs`'s safe Rust boundary to accept zero-copy `&[T; N]` / `&mut [T; N]`, `&T` / `&mut T` on primitive scalars, `core::num::NonZero<T>`, and `core::ops::Range<T>`, and by resolving clean source-level `[rs].exports` selectors (`Type::method`, `mod::*`) alongside legacy mangled MIR paths.

Non-goals: allowing hidden allocations or copies behind `&Struct` for structs containing nested `Vec<NonExactStruct>` (keep refused per `AGENTS.md`'s explicit-cost rule), exporting functions with unchecked `requires` contracts without safe checking, or removing legacy mangled export paths before downstream repos migrate.

## Plan

Decided 2026-12-25:
- ✅ Land these surface additions on `rattle-ir::surface` + `ExportSchema` right after [`mir2rs-on-rattle-ir`](/quest/m13/mir2rs-on-rattle-ir.md) so `mir2rs` (and other backends consuming `ExportSchema`) share one canonical implementation instead of duplicating rules across `mir2rs/src/surface.rs` and `rattle-ir/src/surface.rs` (rejected: patching `mir2rs/src/surface.rs` ahead of `mir2rs-on-rattle-ir`).
- ✅ Restrict new reference crossings strictly to zero-copy, layout-exact representations (`&[T; N]`/`&mut [T; N]` with exact `T`, `&`/`&mut` to scalars, `NonZero<T>`, `Range<T>` of scalars), explicitly refusing `&mut u128` / `&[u128; N]` on 32-bit `armv7` where alignment differs from Rattle's 16-byte alignment (rejected: copying non-exact nested `Vec` structs behind `&T`, which hides allocations from callers).
- ✅ Keep backward compatibility with existing mangled `[rs].exports` paths (`impl-Units-a::new`) while supporting source-level selectors (`crate::mod::Type::method`, `crate::mod::*`, resolving unambiguously against `ExportSchema` and refusing ambiguous matches loudly) (rejected: flag-day rewrite of all existing `snek.toml` manifests).

Implementation:

- **Zero-copy surface types in [`rattle-ir/src/surface.rs`](/rattle-ir/src/surface.rs), [`rattle-ir/src/export.rs`](/rattle-ir/src/export.rs), and [`mir2rs/src/surface.rs`](/mir2rs/src/surface.rs) / [`mir2rs/src/boundary.rs`](/mir2rs/src/boundary.rs):**
  - **`&[T; N]` and `&mut [T; N]`**: Accept references to fixed-size arrays when `T` satisfies `check_element` (`is_exact` and `Copy` for crate types), lowering directly via pointer cast (`core::ptr::from_ref`/`from_mut`) with compile-time layout assertions (`check_layout`) and zero runtime length checks—eliminating witness wrappers like `comb`'s `Window<'a>` and `&[i16]` degradation in `h264_transform`.
  - **`&T` and `&mut T` to primitive scalars**: Accept references to integer, `bool`, `f32`/`f64`, and `MaybeNan<f32/f64>` scalars (enforcing `check_layout::<u128>(16, 16)` for 128-bit scalars), lowering directly to MIR `non_null` pointers—eliminating wrapper types like `h264_cabac_spike`'s `Context` around `u8`.
  - **`core::num::NonZero<T>` and `core::ops::Range<T>`**: Recognize `core::num::NonZero<T>` (for integer scalars, preserving niche layout / checking exact MIR representation) and `core::ops::Range<T>` (for scalars, converting two fields without allocation)—eliminating manual `(start, end)` parameter splits like `opus_range`'s adapter.
  - Ensure return-value borrow/lifetime rules remain strictly sound: refuse returning references tied to temporary/lent inputs or callbacks, and add negative refusal tests in [`mir2rs/tests/refuse.rs`](/mir2rs/tests/refuse.rs) for invalid array elements (`&[Enum; 4]`, `&[NonCopy; 2]`), non-scalar `Range<String>`, and escaping borrows.
- **Source-level `[rs].exports` selectors ([`rattle-ir/src/export.rs`](/rattle-ir/src/export.rs), [`mir2rs/src/config.rs`](/mir2rs/src/config.rs), [`snek/src/manifest.rs`](/snek/src/manifest.rs)):**
  - Allow `[rs].exports` entries to name inherent methods as `crate::mod::Type::method` (matching `signature.owner.ty.path() + "::" + short(path)`) and module wildcards as `crate::mod::*` (expanding all public exportable functions in that module except `interpreted` test harnesses), failing loudly if a selector matches zero items or is ambiguous.
  - Keep existing `impl-Type-a::method` paths working unchanged so no external repository breaks on upgrade.
- **Verification (proven vs tested):**
  - **Proven:** only input 64-bit Rattle MIR. **Tested only:** `rattle-ir` schema rules, `mir2rs` safe wrappers, and runtime crossing fidelity.
  - Add round-trip crossing tests in [`generated/boundary/tests/`](/generated/boundary/tests) exercising `&[u8; 16]`, `&mut [i16; 16]`, `&mut u8`, `&u32`, `NonZero<u32>`, `Range<u32>`, and source-level export selectors against Rattle's interpreter across debug, release, ASan, `wasm32`, `armv7`, and Miri, plus negative tests in [`mir2rs/tests/refuse.rs`](/mir2rs/tests/refuse.rs).
  - Run `just ci` and `just miri boundary`.

## Required

- [Migrate mir2rs onto rattle-ir's shared middle-end and sever snek-ffi from mir2rs](/quest/m13/mir2rs-on-rattle-ir.md) - consolidates `mir2rs` onto `rattle-ir::ExportSchema` first

## Related

- [Close mir2rs, rattle/mirtext, and rattle-ir soundness and parity gaps](/quest/m12/mir2rs-mirtext-and-rattle-ir-soundness.md) - prior soundness fixes in `ExportSchema` and `mir2rs`
- [Add accumulating .rt-spanned diagnostics and drop hardcoded closure hashes](/quest/m13/spanned-translator-diagnostics.md) - complementary `rattle-ir`/`mir2rs` ergonomics
