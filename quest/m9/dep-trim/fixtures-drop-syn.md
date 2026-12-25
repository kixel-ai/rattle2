# [S] Replace syn in rattle-ir/fixtures with a small Rust type parser

## Goal

Remove `syn` from [`rattle-ir/fixtures/Cargo.toml`](/rattle-ir/fixtures/Cargo.toml) by replacing `syn::parse_str::<syn::Type>` in [`rattle-ir/fixtures/src/types.rs`](/rattle-ir/fixtures/src/types.rs) with a ~120-line recursive-descent Rust type parser, eliminating the entire second 51k-LOC target-library compilation of `syn 3` (and target-lib `proc-macro2`) from all translator test builds (`rattle-ir`, `mir2rs`, `mir2js`, `mir2llvm`, `mir2wasmgc`, `snek-ffi`).

Non-goals: parsing general Rust expressions, statements, or items; changing `rattle-fixtures`'s public API or accepted fixture syntax.

## Plan

Decided 2026-12-25: ✅ delete `syn` from `rattle-ir/fixtures` with a small recursive-descent Rust type parser in `rattle-ir/fixtures/src/types.rs` (rejected: keeping `syn` as a target library trimmed from `"full"` to `"derive"`, which still compiles `syn 3` twice on every test build).

- **Replace `syn` in [`rattle-ir/fixtures/src/types.rs`](/rattle-ir/fixtures/src/types.rs):**
  - Implement a small tokenizer + recursive-descent parser directly producing `rattle_ir::interface::Type` (or a tiny local AST matching what `Reader::ty` currently consumes) covering every construct `types.rs` accepts today:
    - Parenthesized types `(T)` and unit `()` / tuples `(A, B, ...)` (with trailing comma handling)
    - Never `!`
    - Slices `[T]` (behind `&`/`&mut`), fixed arrays `[T; N]` where `N` is an integer literal (decimal, `0x`, `0o`, or `0b`, parsed to its numeric value as `syn`'s `LitInt::base10_parse` does) or an identifier generic parameter
    - Raw pointers `*const T` and `*mut T`
    - Function pointers `fn(...) [-> R]` (mapped to `Type::Other("a function pointer")`, matching current behavior)
    - References `&['a] [mut] T` (including `&str`, `&[T]`, `&mut [T]`, `&dyn ...`, `&mut dyn ...`, parenthesized targets)
    - Trait objects `[dyn] Bound + Bound ...` with `Fn`/`FnMut`/`FnOnce`/`Drop`/marker traits and parenthesized closure args `Fn(A, B) -> R`
    - Paths `a::b::C<'a, T, ...>` (including `Self`, primitives, `MaybeNan<f32|f64>`, `Vec`, `String`, `Option`, `Result`, `Box`, `NonNull`, `PhantomData`, `MaybeUninit`, `From`, `TryFrom`)
  - Refuse any unexpected token or unsupported type construct loudly with a clear error message naming the input, matching `AGENTS.md`.
- **Delete `syn` from [`rattle-ir/fixtures/Cargo.toml`](/rattle-ir/fixtures/Cargo.toml) and update [`Cargo.lock`](/Cargo.lock).**
- **Verification (tested, not proven):**
  - Add targeted unit tests in `rattle-ir/fixtures` covering every supported type form (lifetimes, elided lifetimes, closure bounds, nested slices/tuples/arrays, pointers, `MaybeNan`, `Self`, malformed/unsupported rejections).
  - Verify `cargo tree --locked -i syn@3.0.10` shows `syn 3` only under host proc-macro crates (`clap_derive`, `serde_derive`, `swole-macros`, `libcrux-macros`), with zero normal/target library consumers.
  - Run `just ci` (`cargo test -p rattle-ir -p mir2rs -p mir2js -p mir2llvm -p mir2wasmgc -p snek-ffi` and clippy).
