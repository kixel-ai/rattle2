# [M] Make rattle-ir invariants unrepresentable, replace pointer maps with dense IDs, and fix live IR bugs

## Goal

Eliminate raw AST pointer-address maps, untyped operand bags, `Debug`-coupled hashing, stringly cache keys, leaked backend sentinels, and three concrete live bugs (`parse::vector`, `flow::operands`, `types::in_rattle`) across `rattle-ir`, and centralize shared stdlib path constants in `rattle-ir::known`.

Non-goals: rewriting `rattle/mirtext/src/print.rt`'s wire format (would churn every uploaded `.rpkg.zst` bundle against pinned Rattle), migrating `mir2rs` or `mir2wasmgc` onto `LoweredUnit` (owned by [`mir2rs-on-rattle-ir.md`](/quest/m13/mir2rs-on-rattle-ir.md) and gated on `m14`'s web-backend pick), or replacing `Result<T, String>` with `Diagnostic` (owned by [`compiler-structured-diagnostics.md`](/quest/m12/compiler-structured-diagnostics.md)).

## Plan

Culprit PRs for the three live bugs fixed here: [PR #61](https://github.com/kixel-ai/rattle2/pull/61) (`parse.rs` `vector()` fallback), [PR #336](https://github.com/kixel-ai/rattle2/pull/336) (`typed/flow.rs` `operands()` omitting `Generic::Table*`), and [PR #50](https://github.com/kixel-ai/rattle2/pull/50) (`types.rs` `in_rattle()` raw substring replacement).

Decided 2026-12-25:
- ✅ Replace all `*const` AST maps (`Scope`, `Flow`, `marks`) with dense typed node IDs (`StmtId`, `OperandId`, `CalleeId`, `OpenedId`) plus branded `LocalId`/`TermId`/`ExitDepth` and switch `typed/instead.rs` from `format!("{item:?}")` hashing to canonical structural hashing (rejected: keeping pointer-identity keys or `Debug`-coupled hashes).
- ✅ Make `Intrinsic`, `Bulk`, `Vector::EachLane`/`AllOnesIf` (`LaneOp`), and integer-vs-float `Mode` structurally typed in `rattle-ir/src/syntax.rs`, while leaving `rattle/mirtext/src/print.rt`'s text wire format unchanged (rejected: churning all `.rpkg.zst` bundles for a wire-format rewrite).
- ✅ Fix shared `rattle-ir::typed` invariants now (`flow::operands`, `Vars::key`, removing `facts::ADDRESS`) while deferring cross-backend `mir2js`/`mir2wasmgc` pointer-inference consolidation until `m14` picks a web backend (rejected: building a shared web-backend inference abstraction before one backend is chosen).

Implementation:

- **Dense typed node IDs & `O(1)` `MonoProgram` lookups ([`rattle-ir/src/syntax.rs`](/rattle-ir/src/syntax.rs), [`rattle-ir/src/mono.rs`](/rattle-ir/src/mono.rs), [`rattle-ir/src/marks.rs`](/rattle-ir/src/marks.rs), [`rattle-ir/src/typed/flow.rs`](/rattle-ir/src/typed/flow.rs)):**
  - Introduce branded newtype IDs (`LocalId`, `TermId`, `ExitDepth`, `StmtId`, `OperandId`, `CalleeId`, `OpenedId`) assigned deterministically during parse/decode so `Program` and `MonoProgram` are relocatable and clonable.
  - Key `Scope::{calls, constants, opened}`, `Flow::{reads, writes}`, and `marks::numbers()` by those dense IDs (or indexed `Vec`s) instead of `*const Callee` / `*const Statement` / `*const Opened` / `*const Operand`, and update their callers in `mir2rs`, `mir2llvm`, `mir2js`, and `mir2wasmgc`.
  - Preserve `O(1)` lookup maps for `MonoProgram::static_id` and `thread_local_id` instead of linear `.iter().position()` scans.
- **Tighten MIR AST representations ([`rattle-ir/src/syntax.rs`](/rattle-ir/src/syntax.rs), [`rattle-ir/src/parse.rs`](/rattle-ir/src/parse.rs), [`rattle-ir/src/pkg/decode.rs`](/rattle-ir/src/pkg/decode.rs)):**
  - Replace untyped `Rvalue::Intrinsic(Intrinsic, Vec<Ty>, Vec<Operand>)` and `Statement::Bulk(usize, Bulk, Vec<Operand>)` bags with typed enum payloads enforcing arity and type-argument structure once at parse/decode time.
  - Restrict `Vector::EachLane` and `Vector::AllOnesIf` to a `LaneOp` enum instead of arbitrary `Rvalue` (eliminating `format!("{rvalue:?}")` rejection hacks in [`mir2llvm/src/body.rs`](/mir2llvm/src/body.rs)).
  - Split integer arithmetic `Mode` (`Strict`/`Wrapping`/`Saturating`) from float `FloatMode` (`Strict`/`AnyNan`) so cross-domain combinations are unrepresentable.
- **Fix three live `rattle-ir` bugs:**
  - [`rattle-ir/src/parse.rs`](/rattle-ir/src/parse.rs) (`vector()`): refuse the already-consumed `word` in the fallback arm instead of calling `self.next()?` and refusing the following token.
  - [`rattle-ir/src/typed/flow.rs`](/rattle-ir/src/typed/flow.rs) (`operands`, `in_callee`, `in_rvalue`): walk `Generic::Table(op)` and `Generic::TablePart(op, _)` operands across `Callee::Function`, `Callee::Method`, `Statement::ReadConstant`, `Rvalue::SizeFrom`, `Rvalue::AlignFrom`, and `Rvalue::IsSame`.
  - [`rattle-ir/src/types.rs`](/rattle-ir/src/types.rs) (`in_rattle`): replace raw substring `.replace("usize", "u64").replace("isize", "i64")` with whole-token/segment replacement so paths containing `"usize"` or `"isize"` as substrings (e.g. `disize`) are not corrupted.
- **Eliminate `Debug`-coupled hashing, stringly keys, parallel sets, and leaked sentinels:**
  - [`rattle-ir/src/typed/instead.rs`](/rattle-ir/src/typed/instead.rs): hash a canonical structural representation of MIR functions/definitions (ignoring internal Rust field names and node IDs) instead of `format!("{item:?}")`, refreshing `KNOWN` hashes once and documenting the canonical hash contract.
  - [`rattle-ir/src/surface.rs`](/rattle-ir/src/surface.rs) & [`rattle-ir/src/export.rs`](/rattle-ir/src/export.rs): derive `Eq, Hash` on `Surface` and key `ExportSchema::known` by `(Surface, Id)` instead of `(format!("{surface:?}"), id)`.
  - [`rattle-ir/src/typed/vars.rs`](/rattle-ir/src/typed/vars.rs): replace `Vars::key()`'s formatted `String` with a structural `GraphKey` (`Eq, Hash`) consumed by `mir2js` and `mir2wasmgc`.
  - [`rattle-ir/src/binding.rs`](/rattle-ir/src/binding.rs): replace the three parallel `BTreeSet<String>`s (`opaque`, `handles`, `pointers`) with `BTreeMap<String, Exposure>` so conflicting exposures are unrepresentable by construction.
  - [`rattle-ir/src/typed/facts.rs`](/rattle-ir/src/typed/facts.rs) & [`mir2js/src/emit.rs`](/mir2js/src/emit.rs): remove JS-specific `facts::ADDRESS` from `rattle-ir` and reject address-to-int directly when emitting in `mir2js` instead of scanning finished TS text with `lines.contains(ADDRESS)`.
- **Centralize stdlib path constants (`rattle-ir/src/known.rs`):**
  - Consolidate shared Rattle stdlib path constants (`Vec`, `String`, `Option`, `Result`, `Box`, slices, `RefDyn`/`MutDyn`, `Global`, `ArcInner`, `UnsafeCell`, `PhantomData`, `os::thread_local::REGISTERED`, `LIBRARY`) into `rattle-ir::known` (re-exporting existing `interface` constants as needed) and replace duplicated raw string literals across `rattle-ir`, `mir2rs`, `mir2llvm`, `mir2js`, and `mir2wasmgc` (adding a unit test in `snek` asserting `snek::manifest::LIBRARY` matches `rattle_ir::known::LIBRARY` so `#![no_std]` `snek/src/lib.rs` stays independent of `std` `rattle-ir`).
- **Proven vs tested & verification:**
  - **Proven:** only input Rattle MIR (64-bit). **Tested only:** `rattle-ir` and all downstream backends.
  - Add targeted unit tests for: cloning a `Program`/`MonoProgram` while preserving `Scope`/`Flow`/`marks` lookups; `parse::vector` refusing the actual unknown keyword; `flow::operands` reporting `Generic::Table(op)`/`TablePart(op, _)` reads; `in_rattle` preserving `foo::disize` while normalizing `usize`/`isize`; `Binding` rejecting conflicting exposures at construction; and `instead.rs` canonical hash stability across node-ID changes.
  - Run `just ci` on `linux` or `macos`.

## Related

- [Close mir2rs, rattle/mirtext, and rattle-ir soundness and parity gaps](/quest/m12/mir2rs-mirtext-and-rattle-ir-soundness.md) - complementary `rattle-ir` soundness fixes
- [Replace string errors with structured compiler diagnostics and multi-error sinks](/quest/m12/compiler-structured-diagnostics.md) - benefits from `StmtId` and typed AST nodes
- [Write the C functions of snek ffi in Rattle](/quest/m13/ffi-glue-c.md) - touches `rattle-ir/src/binding.rs`
- [Migrate mir2rs onto rattle-ir's shared middle-end and sever snek-ffi from mir2rs](/quest/m13/mir2rs-on-rattle-ir.md) - migrates `mir2rs` onto the cleaned-up `LoweredUnit`

## Hosts

- linux - runs from fetched MIR on `azure-arm`, `fedora`, or `desktop`
- macos - `mini`, for the same checks
