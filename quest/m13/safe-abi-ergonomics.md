# [M] Support zero-copy fixed-array refs, scalar &mut, and NonZero/Range on safe Rust boundaries

## Goal

Eliminate repetitive consumer wrapper types across `kodecs` and `moq` crates by extending `rattle-ir`'s canonical `ExportSchema` and `mir2rs`'s safe Rust boundary to accept zero-copy `&[T; N]` / `&mut [T; N]`, `&T` / `&mut T` on primitive scalars, `core::num::NonZero<T>`, and `core::ops::Range<T>`.

Non-goals: adding wildcard or non-mangled `[rs].exports` selector syntax (which spans `snek/src/plan.rs`, `rattle/mirtext`, `snek/src/answers.rs`, and `mir2wasmgc/src/config.rs`, and where wildcards weaken explicit export opt-in), allowing hidden allocations or copies behind `&Struct` for structs containing nested `Vec<NonExactStruct>` (keep refused per `AGENTS.md`'s explicit-cost rule), or exporting functions with unchecked `requires` contracts.

## Plan

Decided 2026-12-25:
- ✅ Land these zero-copy surface additions on `rattle-ir::surface` + `ExportSchema` right after [`mir2rs-on-rattle-ir`](/quest/m13/mir2rs-on-rattle-ir.md) so `mir2rs` (and other backends consuming `ExportSchema`) share one canonical implementation instead of duplicating rules across `mir2rs/src/surface.rs` and `rattle-ir/src/surface.rs` (rejected: patching `mir2rs/src/surface.rs` ahead of `mir2rs-on-rattle-ir`).
- ✅ Restrict new reference crossings strictly to zero-copy, layout-exact representations (`&[T; N]`/`&mut [T; N]` with exact `T`, `&`/`&mut` to scalars, `NonZero<T>`, `Range<T>` of scalars), explicitly refusing `&mut u128` / `&[u128; N]` on 32-bit `armv7` where alignment differs from Rattle's 16-byte alignment (rejected: copying non-exact nested `Vec` structs behind `&T`, which hides allocations from callers; rejected: adding `mod::*` wildcards or export-selector rewriting into this quest, keeping exports explicit and this quest free of `mirtext` / x86-64 changes).

Implementation:

- **Zero-copy surface types in [`rattle-ir/src/surface.rs`](/rattle-ir/src/surface.rs), [`rattle-lower/src/export.rs`](/rattle-lower/src/export.rs), and [`mir2rs/src/surface.rs`](/mir2rs/src/surface.rs) / [`mir2rs/src/boundary.rs`](/mir2rs/src/boundary.rs):**
  - **`&[T; N]` and `&mut [T; N]`**: Accept references to fixed-size arrays when `T` satisfies `check_element` (`is_exact` and `Copy` for crate types), lowering directly via pointer cast (`core::ptr::from_ref`/`from_mut`) with compile-time layout assertions (`check_layout`) and zero runtime length checks—eliminating witness wrappers like `comb`'s `Window<'a>` and `&[i16]` degradation in `h264_transform`.
  - **`&T` and `&mut T` to primitive scalars**: Accept references to integer, `bool`, `f32`/`f64`, and `MaybeNan<f32/f64>` scalars (enforcing `check_layout::<u128>(16, 16)` for 128-bit scalars), lowering directly to MIR `non_null` pointers—eliminating wrapper types like `h264_cabac_spike`'s `Context` around `u8`.
  - **`core::num::NonZero<T>` and `core::ops::Range<T>`**: Recognize `core::num::NonZero<T>` (for integer scalars, verifying exact MIR niche/layout) and `core::ops::Range<T>` (for scalars, converting two fields without allocation)—eliminating manual `(start, end)` parameter splits like `opus_range`'s adapter.
  - Ensure return-value borrow/lifetime rules remain strictly sound: refuse returning references tied to temporary/lent inputs or callbacks, and add negative refusal tests in [`mir2rs/tests/refuse.rs`](/mir2rs/tests/refuse.rs) for invalid array elements (`&[Enum; 4]`, `&[NonCopy; 2]`), non-scalar `Range<String>`, and escaping borrows.
- **Verification (proven vs tested):**
  - **Proven:** only input 64-bit Rattle MIR. **Tested only:** `rattle-ir` schema rules, `mir2rs` safe wrappers, and runtime crossing fidelity.
  - Add round-trip crossing tests in [`generated/boundary/tests/`](/generated/boundary/tests) exercising `&[u8; 16]`, `&mut [i16; 16]`, `&mut u8`, `&u32`, `NonZero<u32>`, and `Range<u32>` against Rattle's interpreter across debug, release, ASan, `wasm32`, `armv7`, and Miri, plus negative tests in [`mir2rs/tests/refuse.rs`](/mir2rs/tests/refuse.rs).
  - Run `just ci` and `just miri boundary`.

## Required

- [Migrate mir2rs onto rattle-ir's shared middle-end and sever snek-ffi from mir2rs](/quest/m13/mir2rs-on-rattle-ir.md) - consolidates `mir2rs` onto `rattle-ir::ExportSchema` first

## Related

- [Close mir2rs, rattle/mirtext, and rattle-ir soundness and parity gaps](/quest/m12/mir2rs-mirtext-and-rattle-ir-soundness.md) - prior soundness fixes in `ExportSchema` and `mir2rs`
- [Add .rt item spans in Whole.metadata and monomorphization call chains to diagnostics](/quest/m13/spanned-translator-diagnostics.md) - complementary `rattle-ir`/`mir2rs` diagnostics ergonomics
