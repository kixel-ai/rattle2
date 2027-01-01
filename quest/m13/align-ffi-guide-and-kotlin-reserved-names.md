# [XS] Align FFI guide, Kotlin reserved names, and pack tool checks with PR #856

## Goal

Bring [`docs/snek-ffi.md`](/docs/snek-ffi.md), Kotlin reserved type names in [`snek-ffi/src/kotlin.rs`](/snek-ffi/src/kotlin.rs#L139), and pre-flight `llvm-readobj` tool declarations in [`snek/src/ffi/pack.rs`](/snek/src/ffi/pack.rs#L629) into agreement with the runtime and packager changes landing in `/quest/m13/fix-ffi-cpp-python-kotlin-node-ts-and-pack-bugs.md` (PR `#856`):

1. Remove the stale 64-handle per-thread Kotlin nursery claim from [`docs/snek-ffi.md` (line 489)](/docs/snek-ffi.md#kotlinjvm-and-android), remove `"Nursery"` from Kotlin's reserved names in [`snek-ffi/src/kotlin.rs`](/snek-ffi/src/kotlin.rs#L139), and add a Kotlin generator unit test proving a binding can declare and use a type named `Nursery` without colliding with `runtime.kt`.
2. Update the Node async section of [`docs/snek-ffi.md` (lines 567-571)](/docs/snek-ffi.md#node) to distinguish failures where moved arguments remain usable (pre-aborted signals, argument refusals, and task wrapper allocation failures) from queue failures (`SNEK_QUEUE_FAILED` after native code has already consumed and dropped moved arguments).
3. Update the packing prerequisites in [`docs/snek-ffi.md` (line 259)](/docs/snek-ffi.md#packing-a-release) to state that `llvm-readobj` inspects Windows DLL exports for Python, Kotlin, and Node as well as C, and align [`snek/src/ffi/pack.rs::needs`](/snek/src/ffi/pack.rs#L629) (plus [`snek/src/ffi/pack/test.rs`](/snek/src/ffi/pack/test.rs#L41-L61)) if PR `#856` leaves `llvm-readobj` acquired lazily inside `snek/src/ffi/pack/native.rs` instead of upfront in `needs()`.

Non-goals: rewriting or duplicating the Kotlin, Node, or packager runtime tests already added by PR `#856`, or changing runtime behavior on `main` ahead of PR `#856` landing.

## Plan

Decided 2026-12-31 (orchestrator, `/quest-plan` triage of `#897`):
- ✅ Track `#897` as a tight `[XS]` follow-up quest gated on `/quest/m13/fix-ffi-cpp-python-kotlin-node-ts-and-pack-bugs.md` (PR `#856`) rather than patching `main` today (on `main`, [`snek-ffi/src/kotlin/runtime.kt:81-90`](/snek-ffi/src/kotlin/runtime.kt#L81-L90) still declares `private class Nursery` and `SNEK_QUEUE_FAILED` / expanded Windows export checks are not yet merged) or folding extra edits into PR `#856`'s active session.

1. **Kotlin guide & reserved name ([`docs/snek-ffi.md`](/docs/snek-ffi.md#kotlinjvm-and-android), [`snek-ffi/src/kotlin.rs`](/snek-ffi/src/kotlin.rs#L139), [`snek-ffi/src/kotlin/test.rs`](/snek-ffi/src/kotlin/test.rs)):**
   - In [`docs/snek-ffi.md` (line 489)](/docs/snek-ffi.md#kotlinjvm-and-android) under `## Kotlin/JVM and Android`, remove the claim that each thread retains its last 64 returned handles in a nursery; state that a frame pins active roots during a native call, phantom cleanup can run once the owner is unreachable, and explicit `close` (`use` / try-with-resources) remains the predictable way to release resources.
   - Remove `"Nursery"` from the reserved class-name list in [`snek-ffi/src/kotlin.rs:139`](/snek-ffi/src/kotlin.rs#L139) once PR `#856` deletes `private class Nursery` from `snek-ffi/src/kotlin/runtime.kt`. (Relaxing a reserved name is source-compatible: no existing binding could previously name a type `Nursery`.)
   - Add a unit test in [`snek-ffi/src/kotlin/test.rs`](/snek-ffi/src/kotlin/test.rs) constructing/generating a Kotlin binding with a type named `Nursery` and verifying generation succeeds and emits no collision with `runtime.kt`.

2. **Node async & packing prerequisites ([`docs/snek-ffi.md`](/docs/snek-ffi.md#packing-a-release), [`docs/snek-ffi.md`](/docs/snek-ffi.md#node)):**
   - In [`docs/snek-ffi.md` (lines 567-571)](/docs/snek-ffi.md#node) under `## Node`, update the async argument-movement bullet to distinguish pre-aborted signals, argument refusals, and task wrapper allocation failures (arguments remain usable by the caller) from a queue failure (`SNEK_QUEUE_FAILED`, thrown after native code has consumed moved arguments).
   - In [`docs/snek-ffi.md` (line 259)](/docs/snek-ffi.md#packing-a-release) under `## Packing a release`, update the tool requirements to state that `llvm-readobj` inspects Windows exports for Python, Kotlin, and Node as well as C.

3. **Align `snek ffi pack` pre-flight `needs()` ([`snek/src/ffi/pack.rs`](/snek/src/ffi/pack.rs#L629), [`snek/src/ffi/pack/native.rs`](/snek/src/ffi/pack/native.rs), [`snek/src/ffi/pack/test.rs`](/snek/src/ffi/pack/test.rs#L41-L61)):**
   - After PR `#856` lands, check whether `snek/src/ffi/pack.rs::needs()` still gates `"llvm-readobj"` on `target.is_windows() && kind.suffix == "c"` while `snek/src/ffi/pack/native.rs` acquires it lazily via `tools.ready(&["llvm-readobj"])` during `Libraries::verify`.
   - If still mismatched, update `pack.rs::needs()` to require `"llvm-readobj"` for any Windows target whose exports `Libraries::verify` checks (`target.is_windows()`), drop any now-redundant lazy tool-acquisition block in `native.rs` if `pack::run` (`pack.rs:208`) already prepares `needs()` before `Libraries::verify`, and update [`snek/src/ffi/pack/test.rs:41-61`](/snek/src/ffi/pack/test.rs#L41-L61) (`drivers_need_what_filters_and_checks_them`) so pre-flight tool checks and offline packagers match the guide.
   - Validation commands:
     - `cargo test -p snek-ffi kotlin`
     - `cargo test -p snek pack`
     - `just docs`
     - `just ci`

## Closes

- [Align the FFI guide and Kotlin reserved names with the updated task and handle lifetimes](https://github.com/kixel-ai/snek/issues/897)
