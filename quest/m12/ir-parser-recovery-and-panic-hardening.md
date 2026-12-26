# [M] Eliminate IR indexing panics, add MIR parser recovery, and enrich opaque callback/pointer errors

## Goal

Eliminate all six verified unchecked-indexing and slice-split panics on malformed MIR or LLVM IR across [`rattle-typed`](/rattle-typed), [`mir2wasmgc`](/mir2wasmgc), [`mir2llvm`](/mir2llvm), and [`mir2llvm-tv`](/mir2llvm-tv); upgrade [`rattle-ir/src/parse.rs`](/rattle-ir/src/parse.rs) and [`rattle-ir/src/pkg/decode.rs`](/rattle-ir/src/pkg/decode.rs) with `//` comments, column-accurate spanned errors (fixing spanless EOF), and item-level multi-error recovery; and replace the remaining opaque diagnostics outside [`compiler-structured-diagnostics.md`](/quest/m13/compiler-structured-diagnostics.md) (CPython callback checks and pointer-unification provenance).

Non-goals: introducing `rattle_ir::Diagnostic` / `Diagnostics` across all backends or changing `mir2rs`'s monomorphizer (owned by [`compiler-structured-diagnostics.md`](/quest/m13/compiler-structured-diagnostics.md) and [`mir2rs-on-rattle-ir.md`](/quest/m13/mir2rs-on-rattle-ir.md)), 16-byte enum tag refusal (already landed in #476), or changing Rattle's own compiler.

## Plan

Decided 2026-12-26:
- ✅ Land parser/decoder recovery, panic hardening, and standalone opaque-error fixes immediately without gating on [`mir2rs-on-rattle-ir.md`](/quest/m13/mir2rs-on-rattle-ir.md), because none of these touch `mir2rs`'s frozen monomorphizer and every one eliminates real crashes or debugging blind spots today (rejected: deferring panic fixes behind `m13/compiler-structured-diagnostics.md`).
- ✅ Keep unsupported function-signature type refusal eager in `parse.rs` and `decode.rs` (preserving `rattle_ir::syntax::Function`'s plain `Ty` fields with no placeholder types and keeping `.mir` text and `.rpkg` JSON decoding identical), while adding item-level multi-error accumulation across both so every damaged, duplicate, or refused item is reported in one pass (rejected: inserting placeholder `Ty` values into `Function.locals`/`result`, which consumers read before checking `Function.body`; rejected: changing `Function` / `Program` across frozen `mir2rs` before `mir2rs-on-rattle-ir`).

### Verified panics to turn into structured `Err`s

- **[`rattle-typed/src/flow.rs`](/rattle-typed/src/flow.rs) (lines 79, 95, 265–277, 291–303):** in `Walk::sees` and `Walk::sets`, unreachable statements (`state == None`, after `return`/`exit`/`abort`) skip the `local < count` check and push out-of-bounds local indices into `self.owners` / `self.seen`, panicking at `of_local[local]` (line 95) or `root(&mut parents, *local)` (line 79). Store `count: usize` on `Walk` and validate `local < self.count` unconditionally in both `sees` and `sets` before recording anything.
- **[`mir2wasmgc/src/emit.rs`](/mir2wasmgc/src/emit.rs) (line 661), [`mir2wasmgc/src/config.rs`](/mir2wasmgc/src/config.rs) (line 212), and [`mir2wasmgc/src/host.rs`](/mir2wasmgc/src/host.rs) (lines 204, 249):** replace unchecked `rest.split_at(...)` and `&vars[it.pointer..it.pointer + count]` with `split_at_checked` / `.get(...)` (matching `emit.rs` line 595), returning an explicit pointer-count mismatch error.
- **[`mir2wasmgc/src/body.rs`](/mir2wasmgc/src/body.rs) (line 378):** replace `self.target(statement)?[0]` on `Statement::Storage` with `.first().copied().ok_or_else(...)` so a `Storage` targeting a non-pointer local returns `Err` instead of panicking.
- **[`mir2llvm/src/emit.rs`](/mir2llvm/src/emit.rs) (lines 722, 727, 735, 856):** add `Image::put_pointer(&mut self, at: u64, pointer: String) -> Result<()>` checking `at.checked_add(8).is_some_and(|end| end <= self.bytes.len() as u64)` and checking against overlapping pointer slots in `self.pointers`, preventing slice-bound panics at `&self.bytes[done.min(at)..at]` (line 856) on malformed static pointer initializers.
- **[`mir2llvm-tv/src/lockstep.rs`](/mir2llvm-tv/src/lockstep.rs) (lines 187, 300–301, 311, 348, 357, 362):** replace unchecked `self.types[..count]`, `self.keys[local]`, `self.types[local]`, and `state.locals[local]` with `.get(...).ok_or(...)` (matching [`mir2llvm-tv/src/source.rs`](/mir2llvm-tv/src/source.rs) line 144).
- **[`mir2llvm-tv/src/target.rs`](/mir2llvm-tv/src/target.rs) (lines 224–243):** check `arguments.get(0)`, `arguments.get(1)` (for `memcpy`/`memmove`), and `arguments.get(2)` BEFORE indexing `arguments[0]` / `arguments[1]` in the `WRITERS` (`llvm.memcpy`/`llvm.memmove`/`llvm.memset`) handler.

### MIR parser & package decoder recovery and spans

- **[`rattle-ir/src/parse.rs`](/rattle-ir/src/parse.rs) (lines 14–160, 460–482):**
  - Skip `//` line comments in `lex()` (outside quoted strings) so `.mir` test fixtures and exported reproducers can carry human/agent provenance headers.
  - Record `(line, col)` on every `Token` (plus EOF line/col on `Parser`). Fix the completely spanless `ok_or("the text ends early")` at line 136 to report `line L:C: unexpected end of input` (naming the expected token/item when called from `expect()`), and include the enclosing item name (`fn foo`, `type Bar`, etc.) plus the offending source line and caret in `Parser::error()`.
  - Add top-level item synchronization in `parse()` (recovering to the next brace-depth-0 item keyword `fn`/`type`/`impl`/`static`/`thread_local`/`missing` on parse failure or duplicate item) so a malformed `.mir` file reports all item errors in a single pass instead of aborting on the first.
  - Keep body/variable refusals deferred into `Function.body = Err(...)` (matching existing lines 473–480) and keep signature/generic type refusals eager (with full item name + `line:col` span and multi-error continuation).
- **[`rattle-ir/src/pkg/decode.rs`](/rattle-ir/src/pkg/decode.rs) (lines 26–70, 206–227):**
  - Keep `Function.body = Err(...)` deferral for `variables`, `body`, and `entry` (coroutines) and keep signature/generic type refusals eager (preserving `rattle_ir::syntax::Function`'s plain `Ty` invariants without placeholders), while accumulating all damaged, duplicate, and signature-refused item errors across `decode::program()` before returning `Err` so a corrupted package reports every bad item in one run.
  - Enforce `#[cfg_attr(not(test), deny(clippy::indexing_slicing))]` on the untrusted-IR boundary modules (`rattle-ir/src/parse.rs`, `rattle-ir/src/pkg/decode.rs`, `rattle-typed/src/flow.rs`, and `mir2llvm-tv/src/target.rs`).

### Opaque error upgrades outside `compiler-structured-diagnostics.md`

- **[`mir2llvm/src/python.rs`](/mir2llvm/src/python.rs) (lines 212–227, `Writer::symbol`):** split the single catch-all `"unsupported CPython callback signature for {path}"` into explicit failure reasons naming what failed: missing from crate interface, missing from `[c.exports]`, wrong arity (expected vs actual), parameter `#k` expected `Want` vs actual interface type, return type mismatch, `unsafe` function, `self` receiver present, generic parameters present, or disallowed `requires` clause.
- **[`rattle-typed/src/vars.rs`](/rattle-typed/src/vars.rs) (line 148) and [`mir2wasmgc/src/emit.rs`](/mir2wasmgc/src/emit.rs) (lines 549–567):** record lightweight origin provenance (function path + parameter/local/statement label) when a pointer variable is first assigned a `Target` or added to `taken`/`vars`, so `"a pointer leads to two types, A and B"` reports the two conflicting origins and `"its callers don't know what one of its pointers leads to"` / `"it takes an address that nothing knew of"` / `"what some memory holds changed while its functions were written"` name the exact pointer/local and function that changed state.

### Verification (proven vs tested)

- **Proven:** only 64-bit Rattle MIR of input programs. **Tested only:** `rattle-ir`, `rattle-typed`, `mir2llvm`, `mir2wasmgc`, and `mir2llvm-tv`.
- Add negative unit tests for every hardened panic site (out-of-bounds local after `return` in `rattle-typed::flow`, short `vars` slice in `mir2wasmgc::emit::special` and non-pointer `Storage` in `mir2wasmgc::body`, out-of-bounds/overlapping static pointer in `mir2llvm::emit`, out-of-bounds local in `mir2llvm-tv::lockstep`, short `llvm.memcpy` arg list in `mir2llvm-tv::target`), multi-error recovery and `//` comments + spanned EOF in `rattle-ir/src/parse.rs`, multi-item error accumulation in `decode.rs` and `parse.rs`, every distinct CPython callback rejection branch in `mir2llvm/src/python.rs`, and provenance output on conflicting pointer types in `rattle-typed/src/vars.rs`.
- Run `just ci` on `linux` or `macos`.

## Related

- [Replace string errors with structured compiler diagnostics and multi-error sinks](/quest/m13/compiler-structured-diagnostics.md) - converts backend `Result<T, String>` returns to `rattle_ir::Diagnostic` after `mir2rs-on-rattle-ir`; this quest fixes crashes, parser recovery, and orthogonal error sites immediately
- [Upgrade mir2llvm-tv failure traceability, counterexample decoding, and CLI reproducer export](/quest/m12/mir2llvm-tv-diagnostics-and-repro.md) - sibling `mir2llvm-tv` diagnostics work touching non-overlapping sections of `lockstep.rs`
- [Export minimal standalone MIR and rpkg reproducers and preserve failing backend artifacts](/quest/m13/minimal-mir-reproducer-export.md) - consumes `//` line comments in exported `.mir` reproducers

## Hosts

- linux - runs from MIR unit fixtures and fetched MIR without Rattle, so `azure-arm`, `fedora`, or `desktop`
- macos - `mini`, for the same checks
