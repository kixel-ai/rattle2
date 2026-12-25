# [M] Make rattle-ir invariants unrepresentable, replace pointer maps with dense IDs, and centralize stdlib paths

## Goal

Once `mir2rs` migrates onto `rattle-ir`'s shared middle-end, eliminate raw AST pointer-address maps, untyped operand bags, `Debug`-coupled hashing, stringly cache keys, and parallel exposure sets across `rattle-ir`, and centralize shared stdlib path constants in `rattle-ir::known`.

Non-goals: rewriting `rattle/mirtext/src/print.rt`'s wire format (would churn every uploaded `.rpkg.zst` bundle against pinned Rattle), removing `rattle-ir::typed::facts::ADDRESS` (used by both `mir2js` and `mir2wasmgc` as a dead-code-eliminated placeholder for `addr` -> `with_addr` pointer arithmetic), consolidating `mir2js`/`mir2wasmgc` pointer inference before `m14` picks one web backend, or replacing `Result<T, String>` with `Diagnostic` (owned by [`compiler-structured-diagnostics.md`](/quest/m13/compiler-structured-diagnostics.md)).

## Plan

Decided 2026-12-25:
- ✅ Gate this `rattle-ir` IR/AST refactor on [`mir2rs-on-rattle-ir.md`](/quest/m13/mir2rs-on-rattle-ir.md) so it honors the `m9/graduate` `mir2rs` freeze and never updates `mir2rs`'s doomed monomorphizer twice (while the three live `rattle-ir` bugs `parse::vector`, `flow::operands`, and `types::in_rattle` land immediately in [`mir2rs-mirtext-and-rattle-ir-soundness.md`](/quest/m12/mir2rs-mirtext-and-rattle-ir-soundness.md)) (rejected: churning `mir2rs` callers mid-graduation).
- ✅ Replace all `*const` AST maps (`Scope`, `Flow`, `marks`) with dense typed node IDs (`StmtId`, `OperandId`, `CalleeId`, `OpenedId`) plus branded `LocalId`/`TermId`/`ExitDepth`, make `Intrinsic`/`Bulk`/`Vector::EachLane`/`Mode` structurally typed in `syntax.rs`, and switch `typed/instead.rs` from `format!("{item:?}")` hashing to canonical structural hashing (rejected: keeping pointer-identity keys, untyped operand bags, or `Debug`-coupled hashes; changing `.rpkg.zst` wire format in `print.rt`).
- ✅ Keep `facts::ADDRESS` intact as a dead-code-eliminated placeholder (shared by `mir2js` and `mir2wasmgc`) and defer cross-web-backend pointer-inference consolidation until `m14` picks a web backend (rejected: eagerly refusing `Intrinsic::Addr` during emission, which breaks valid `addr` -> `with_addr` MIR).

Implementation:

- **Dense typed node IDs & `O(1)` `MonoProgram` lookups ([`rattle-ir/src/syntax.rs`](/rattle-ir/src/syntax.rs), [`rattle-ir/src/mono.rs`](/rattle-ir/src/mono.rs), [`rattle-ir/src/marks.rs`](/rattle-ir/src/marks.rs), [`rattle-ir/src/typed/flow.rs`](/rattle-ir/src/typed/flow.rs)):**
  - Introduce branded newtype IDs (`LocalId`, `TermId`, `ExitDepth`, `StmtId`, `OperandId`, `CalleeId`, `OpenedId`) assigned deterministically during parse/decode so `Program` and `MonoProgram` are relocatable and clonable.
  - Key `Scope::{calls, constants, opened}`, `Flow::{reads, writes}`, and `marks::numbers()` by those dense IDs (or indexed `Vec`s) instead of `*const Callee` / `*const Statement` / `*const Opened` / `*const Operand`, and update their thin backend callers in `mir2rs`, `mir2llvm`, `mir2js`, and `mir2wasmgc`.
  - Preserve `O(1)` lookup maps for `MonoProgram::static_id` and `thread_local_id` instead of linear `.iter().position()` scans.
- **Tighten MIR AST representations ([`rattle-ir/src/syntax.rs`](/rattle-ir/src/syntax.rs), [`rattle-ir/src/parse.rs`](/rattle-ir/src/parse.rs), [`rattle-ir/src/pkg/decode.rs`](/rattle-ir/src/pkg/decode.rs)):**
  - Replace untyped `Rvalue::Intrinsic(Intrinsic, Vec<Ty>, Vec<Operand>)` and `Statement::Bulk(usize, Bulk, Vec<Operand>)` bags with typed enum payloads enforcing arity and type-argument structure once at parse/decode time.
  - Restrict `Vector::EachLane` and `Vector::AllOnesIf` to a `LaneOp` enum instead of arbitrary `Rvalue` (eliminating `format!("{rvalue:?}")` rejection hacks in [`mir2llvm/src/body.rs`](/mir2llvm/src/body.rs)).
  - Split integer arithmetic `Mode` (`Strict`/`Wrapping`/`Saturating`) from float `FloatMode` (`Strict`/`AnyNan`) so cross-domain combinations are unrepresentable.
- **Eliminate `Debug`-coupled hashing, stringly keys, and parallel sets:**
  - [`rattle-ir/src/typed/instead.rs`](/rattle-ir/src/typed/instead.rs): hash a canonical structural representation of MIR functions/definitions (ignoring internal Rust field names and node IDs) instead of `format!("{item:?}")`, refreshing `KNOWN` hashes once and documenting the canonical hash contract.
  - [`rattle-ir/src/surface.rs`](/rattle-ir/src/surface.rs) & [`rattle-ir/src/export.rs`](/rattle-ir/src/export.rs): derive `Eq, Hash` on `Surface` and key `ExportSchema::known` by `(Surface, Id)` instead of `(format!("{surface:?}"), id)`.
  - [`rattle-ir/src/typed/vars.rs`](/rattle-ir/src/typed/vars.rs): replace `Vars::key()`'s formatted `String` with a structural `GraphKey` (`Eq, Hash`) consumed by `mir2js` and `mir2wasmgc`.
  - [`rattle-ir/src/binding.rs`](/rattle-ir/src/binding.rs): replace the three parallel `BTreeSet<String>`s (`opaque`, `handles`, `pointers`) with `BTreeMap<String, Exposure>` so conflicting exposures are unrepresentable by construction.
- **Centralize stdlib path constants (`rattle-ir/src/known.rs`):**
  - Consolidate shared Rattle stdlib path constants (`Vec`, `String`, `Option`, `Result`, `Box`, slices, `RefDyn`/`MutDyn`, `Global`, `ArcInner`, `UnsafeCell`, `PhantomData`, `os::thread_local::REGISTERED`, `LIBRARY`) into `rattle-ir::known` (re-exporting existing `interface` constants as needed) and replace duplicated raw string literals across `rattle-ir`, `mir2rs`, `mir2llvm`, `mir2js`, and `mir2wasmgc` (adding a unit test in `snek` asserting `snek::manifest::LIBRARY` matches `rattle_ir::known::LIBRARY` so `#![no_std]` `snek/src/lib.rs` stays independent of `std` `rattle-ir`).
- **Proven vs tested & verification:**
  - **Proven:** only input Rattle MIR (64-bit). **Tested only:** `rattle-ir` and all downstream backends.
  - Add targeted unit tests for: cloning a `Program`/`MonoProgram` while preserving `Scope`/`Flow`/`marks` lookups; `Binding` rejecting conflicting exposures at construction; `instead.rs` canonical hash stability across node-ID changes; and `snek::manifest::LIBRARY` parity with `rattle_ir::known::LIBRARY`.
  - Run `just ci` on `linux` or `macos`.

## Required

- [Migrate mir2rs onto rattle-ir's shared middle-end and sever snek-ffi from mir2rs](/quest/m13/mir2rs-on-rattle-ir.md) - honors the `m9/graduate` `mir2rs` freeze and avoids updating `mir2rs`'s deleted monomorphizer twice

## Related

- [Close mir2rs, rattle/mirtext, and rattle-ir soundness and parity gaps](/quest/m12/mir2rs-mirtext-and-rattle-ir-soundness.md) - fixes the three live `rattle-ir` bugs immediately without waiting on `m9/graduate`
- [Replace string errors with structured compiler diagnostics and multi-error sinks](/quest/m13/compiler-structured-diagnostics.md) - complementary `m13` `rattle-ir` compiler-infrastructure upgrade
- [Write the C functions of snek ffi in Rattle](/quest/m13/ffi-glue-c.md) - touches `rattle-ir/src/binding.rs`

## Hosts

- linux - runs from fetched MIR on `azure-arm`, `fedora`, or `desktop`
- macos - `mini`, for the same checks
