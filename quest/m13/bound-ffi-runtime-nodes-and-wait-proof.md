# [S] Bound ffi_runtime freed handle nodes and prove its wait loops end

## Goal

Close [#720](https://github.com/kixel-ai/snek/issues/720) (follow-up from PR [#692](https://github.com/kixel-ai/snek/pull/692)) in [`rattle/ffi_runtime`](/rattle/ffi_runtime):

1. Bound memory retained by freed handle nodes in [`rattle/ffi_runtime/src/node.rt`](/rattle/ffi_runtime/src/node.rt) so transient bursts of handles in long-running relays or players do not permanently pin peak node memory until process exit, while keeping stale C/C++/Go/Swift/Kotlin borrows memory-safe and non-forgeable.
2. Prove termination of (or eliminate) the unproven `'waiting: loop` in [`rattle/ffi_runtime/src/object.rt`](/rattle/ffi_runtime/src/object.rt) and remove the unproven-termination caveat from [`rattle/ffi_runtime/README.md`](/rattle/ffi_runtime/README.md).

Non-goals: weakening opaque borrow validation from PR `#692`, adding unsafe C-side reclamation bypasses, or changing the generated C/C++/Go/Swift/Kotlin/Python/Node public APIs.

## Plan

Decided 2026-12-30 (maintainer, `/quest-plan` 24h PR audit):
- ✅ Track `#720` as a standalone `[S]` quest in `m13` (decoupled from [`shrink-committed-ffi-glue-fixtures.md`](/quest/m13/shrink-committed-ffi-glue-fixtures.md) so the glue-fixture shrink can land first and avoid 270-file diffs when `ffi_runtime` changes).

Implementation steps:

1. **Eliminate / prove `'waiting: loop` in [`rattle/ffi_runtime/src/object.rt`](/rattle/ffi_runtime/src/object.rt):**
   - Strengthen the object/node state contract so that a caller holding the node's lock or exclusive ownership proves `content.take()` yields `Some` directly (removing the unproven spin loop or proving bounded progress in AnTT).
   - Update [`rattle/ffi_runtime/README.md`](/rattle/ffi_runtime/README.md) to reflect the proven claim accurately.
2. **Bound freed-node retention in [`rattle/ffi_runtime/src/node.rt`](/rattle/ffi_runtime/src/node.rt):**
   - Replace unbounded `SPARE`/`FREE` node retention with a bounded-memory design — e.g., an indexed block/slot table naming borrows by `(index, epoch)` so empty node blocks can be reclaimed once their slots retire while stale borrows check table bounds/epochs without ever dereferencing freed memory (preserving exact ABA/use-after-free rejection).
   - Prove memory safety and epoch monotonicity in AnTT; add a burst-create/free stress test verifying RSS returns to baseline (within a bounded constant slack) after a burst of 100k+ handles while stale borrows created before the burst still fail closed with `SNEK_STATUS_FREED` / `SNEK_STATUS_BORROWED`.
3. **Verification (proven vs tested):**
   - **Proven:** 64-bit MIR of `rattle/ffi_runtime` and dependent FFI crates (`just mir --upload ffi_runtime`).
   - **SMT-validated / Tested only:** `just tv`, `snek-ffi/test.sh` (ASan + leak detection), `snek-ffi/async.sh` (TSan), `snek-ffi/{python,kotlin,javascript}/test.sh`, and `just ci`.

## Closes

- [ffi_runtime: bound the nodes that freed handles leave, and prove its wait loops end](https://github.com/kixel-ai/snek/issues/720)

## Related

- [Shrink committed generated FFI glue fixtures and convert remaining glue crates to generated mode](/quest/m13/shrink-committed-ffi-glue-fixtures.md) - landing first avoids massive generated-`.rt` diffs when `ffi_runtime` changes
- [Replace forgeable FFI borrow handles and close unchecked View aliasing across C, C++, Go, and Kotlin](https://github.com/kixel-ai/snek/pull/692) - introduced the node/epoch borrow model
