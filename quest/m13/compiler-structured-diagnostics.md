# [M] Replace string errors with structured compiler diagnostics and multi-error sinks

## Goal

Once `mir2rs` migrates onto `rattle-ir`'s shared middle-end, replace `rattle_ir::types::Result<T> = Result<T, String>` with a structured `rattle_ir::Diagnostic` type and `Diagnostics` multi-error sink across `rattle-ir` and all MIR backends so lowering, type, vector, intrinsic, and ABI failures report function path, MIR statement index (plus `.rt` `file:line` where a crate has `lines.sha256` / `Lines`), concrete expected vs actual types (never leaked Rust `Debug` representations), and every error in a crate in one run.

Non-goals: generating `lines.sha256` for crates that lack it, changing Rattle's own proof diagnostics (owned by [`snek-proof-and-ledger-diagnostics.md`](/quest/m9/velocity/snek-proof-and-ledger-diagnostics.md)), changing `mir2llvm-tv`'s SMT verdict format (owned by [`mir2llvm-tv-diagnostics.md`](/quest/m12/mir2llvm-tv-diagnostics.md)), or rewriting `mir2rs`'s monomorphizer (owned by [`mir2rs-on-rattle-ir.md`](/quest/m13/mir2rs-on-rattle-ir.md)).

## Plan

Decided 2026-12-25:
- ✅ Gate on [`mir2rs-on-rattle-ir.md`](/quest/m13/mir2rs-on-rattle-ir.md) so this honors the `m9/graduate` `mir2rs` freeze and never rewrites errors inside `mir2rs`'s deleted monomorphizer/`boundary.rs` twice (rejected: rewriting `mir2rs` errors mid-graduation).
- ✅ Introduce a shared `rattle_ir::Diagnostic` + `Diagnostics` sink across `rattle-ir`, `mir2llvm`, `mir2rs`, `mir2js`, `mir2wasmgc`, and `snek-ffi` (eliminating English-prefix sniffing `within()` and leaked Rust `Debug` reprs while accumulating all failing exports/functions per crate in one compile pass) (rejected: keeping `Result<T, String>` with ad-hoc prefix heuristics; a thin location-only wrapper without multi-error accumulation; converting only one backend and leaving `rattle-ir` on `String`).
- ✅ Report function path and MIR statement index unconditionally, attaching `.rt` `file:line` opportunistically only when `Lines` data is already present for a crate (rejected: calling `Lines::read` unconditionally, which fails on crates without `lines.sha256`).

Implementation:

- **Structured `Diagnostic` & `Diagnostics` in [`rattle-ir`](/rattle-ir):**
  - Add `rattle_ir::diagnostic::{Diagnostic, Diagnostics, ErrorKind, Location}` carrying: an `ErrorKind`/code, optional function path + formatted type arguments, optional MIR statement index (and opportunistic `.rt` `file:line` resolved only when `Lines` is supplied/available, never failing if absent), rendered MIR/surface expected vs actual types (never raw `{:?}` Rust internals), message, and optional actionable hint.
  - Implement `Display` and `std::error::Error` so every backend and `snek` prints deterministic single-shot diagnostics.
- **Eliminate prefix-sniffing and opaque / `Debug`-leaking error sites:**
  - Replace `within()`'s English-prefix sniffing (`error.starts_with("in ") && error.contains(": ") && !error.starts_with("in a call") && !error.starts_with("in what")`) in [`mir2js/src/emit.rs`](/mir2js/src/emit.rs) and [`mir2wasmgc/src/emit.rs`](/mir2wasmgc/src/emit.rs) with structured `Diagnostic::in_function(...)` attachment.
  - Upgrade opaque messages to include concrete item names, expected/actual types, counts, lane widths, and field offsets:
    - [`rattle-ir/src/mono/lower.rs`](/rattle-ir/src/mono/lower.rs) (`"a call of {path} has other arguments"` -> expected parameter types vs actual operand types).
    - [`rattle-ir/src/types.rs`](/rattle-ir/src/types.rs) (`"another number of generic arguments"` -> item name, expected count, actual count).
    - [`mir2rs/src/body.rs`](/mir2rs/src/body.rs), [`mir2rs/src/ops.rs`](/mir2rs/src/ops.rs), [`mir2llvm/src/body.rs`](/mir2llvm/src/body.rs), [`mir2llvm/src/vector.rs`](/mir2llvm/src/vector.rs), [`mir2llvm/src/intrinsic.rs`](/mir2llvm/src/intrinsic.rs), [`mir2llvm/src/code.rs`](/mir2llvm/src/code.rs), and [`mir2js/src/ops.rs`](/mir2js/src/ops.rs) (replace `{intrinsic:?}`, `Number(Number { ... })`, `Add(AnyNan)`, `"a mask isn't what its kind says"`, `"a shuffle has another number of lanes"`, `"a vector operation's result has another type"` with rendered MIR syntax, lane counts, and expected vs actual types).
    - [`mir2llvm/src/abi.rs`](/mir2llvm/src/abi.rs) (`"eight bytes with nothing that says how C passes them"` -> type name, byte offset, and scalar layout at that offset).
- **Multi-error accumulation per crate:**
  - Collect diagnostics across all exports/functions in [`mir2rs/src/boundary.rs`](/mir2rs/src/boundary.rs), [`mir2llvm/src/emit.rs`](/mir2llvm/src/emit.rs), [`mir2js/src/emit.rs`](/mir2js/src/emit.rs), [`mir2wasmgc/src/emit.rs`](/mir2wasmgc/src/emit.rs), and [`snek-ffi/src/collect.rs`](/snek-ffi/src/collect.rs) before returning `Err(diagnostics)` so a crate with multiple invalid exports or unsupported ops reports every failure in one run.
- **Proven vs tested & verification:**
  - **Proven:** only input Rattle MIR (64-bit). **Tested only:** `rattle-ir`, `mir2rs`, `mir2llvm`, `mir2js`, `mir2wasmgc`, `snek-ffi`, and `snek`.
  - Update refusal tests (`mir2rs/tests/refuse.rs`, `mir2llvm`, `mir2js`, `mir2wasmgc`, `snek-ffi`) and add regression tests asserting: function path + MIR statement index on lowering errors (with `.rt` `file:line` attached when `Lines` is present and gracefully omitted when absent), zero leaked Rust `Debug` struct dumps in formatted diagnostics, and multi-error accumulation reporting multiple failing exports from one crate in a single pass.
  - Run `just ci` on `linux` or `macos`.

## Required

- [Migrate mir2rs onto rattle-ir's shared middle-end and sever snek-ffi from mir2rs](/quest/m13/mir2rs-on-rattle-ir.md) - honors the `m9/graduate` `mir2rs` freeze and avoids rewriting `mir2rs` errors twice

## Related

- [Make rattle-ir invariants unrepresentable, replace pointer maps with dense IDs, and centralize stdlib paths](/quest/m13/rattle-ir-typed-invariants-and-ids.md) - replaces raw pointer maps with `StmtId`

## Hosts

- linux - runs from fetched MIR on `azure-arm`, `fedora`, or `desktop`
- macos - `mini`, for the same checks
