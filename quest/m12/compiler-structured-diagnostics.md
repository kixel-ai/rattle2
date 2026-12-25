# [M] Replace string errors with structured compiler diagnostics and multi-error sinks

## Goal

Replace `rattle_ir::types::Result<T> = Result<T, String>` with a structured `Diagnostic` type and multi-error sink across `rattle-ir` and the MIR backends so lowering, type, vector, intrinsic, and ABI failures report `.rt` source location, function path, concrete expected vs actual types (never leaked Rust `Debug` representations), and every error in a crate in one run.

Non-goals: changing Rattle's own proof diagnostics (owned by [`snek-proof-and-ledger-diagnostics.md`](/quest/m9/velocity/snek-proof-and-ledger-diagnostics.md)), changing `mir2llvm-tv`'s SMT verdict format (owned by [`mir2llvm-tv-diagnostics-and-contract.md`](/quest/m12/mir2llvm-tv-diagnostics-and-contract.md)), or rewriting `mir2rs`'s monomorphizer (owned by [`mir2rs-on-rattle-ir.md`](/quest/m13/mir2rs-on-rattle-ir.md)).

## Plan

Decided 2026-12-25:
- ✅ Introduce `rattle_ir::Diagnostic` + `Diagnostics` sink across `rattle-ir`, `mir2llvm`, `mir2rs`, `mir2js`, `mir2wasmgc`, and `snek-ffi`, eliminating English-prefix sniffing (`within()`) and leaked Rust `Debug` reprs in error messages while preserving clean human/agent-readable `Display` output (rejected: keeping `Result<T, String>` with ad-hoc prefix heuristics).
- ✅ Accumulate all independent function/export errors per crate before failing so agents fix N unsupported constructs or signature mismatches in a single compile turn instead of N serial loops (rejected: fail-fast `?` on the first export).

Implementation:

- **Structured `Diagnostic` & `Diagnostics` in [`rattle-ir`](/rattle-ir):**
  - Add `rattle_ir::diagnostic::{Diagnostic, Diagnostics, ErrorKind, Location}` carrying: an `ErrorKind`/code, optional function path + formatted type arguments, optional MIR statement mark and resolved `.rt` `file:line` (via `rattle-ir::marks` + `rattle-ir::lines`), rendered MIR/surface expected vs actual types (never raw `{:?}` Rust internals), message, and optional actionable hint.
  - Implement `Display` and `std::error::Error` (plus a clean `From<Diagnostic> for String` or CLI renderer in `snek`) so every backend and CLI prints deterministic single-shot diagnostics.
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
  - Update refusal tests (`mir2rs/tests/refuse.rs`, `mir2llvm`, `mir2js`, `mir2wasmgc`, `snek-ffi`) and add regression tests asserting: `.rt` `file:line` attachment on lowering errors, zero leaked Rust `Debug` struct dumps in formatted diagnostics, and multi-error accumulation reporting multiple failing exports from one crate in a single pass.
  - Run `just ci` on `linux` or `macos`.

## Related

- [Make rattle-ir invariants unrepresentable, replace pointer maps with dense IDs, and fix live IR bugs](/quest/m12/rattle-ir-typed-invariants-and-ids.md) - replaces raw pointer maps with `StmtId`
- [Migrate mir2rs onto rattle-ir's shared middle-end and sever snek-ffi from mir2rs](/quest/m13/mir2rs-on-rattle-ir.md) - simplifies `mir2rs` error paths further once migrated

## Hosts

- linux - runs from fetched MIR on `azure-arm`, `fedora`, or `desktop`
- macos - `mini`, for the same checks
