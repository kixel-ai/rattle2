# [L] Kotlin by snek ffi

## Goal

`snek ffi --lang kotlin` writes a JNI native library in Rattle compiled by `mir2llvm` (without the C ABI or Rust glue in between), and the Kotlin around it. It gives what Rattle's interpreter gives for `moq_wire`, `moq_auth` and `slab`, from start to end.

[Python](/docs/snek-ffi.md#python) is done (and migrates to Rattle+LLVM in [Python's extension in Rattle](/quest/m13/ffi-glue-direct.md)).

## Plan

**Kotlin and Java**

- Follow the direct native-module pattern in [Python's extension in Rattle](/quest/m13/ffi-glue-direct.md): emit a Rattle JNI crate over [`ffi_runtime`](/rattle/ffi_runtime/README.md#who-may-use-a-handle) and typed JNI host-import models compiled by `mir2llvm`, borrowing handles, moving values out of them, and lending bytes without `call.rs` or Rust glue (`snek-std`/`call.rs` are deleted by `ffi-glue-direct.md`). Take [Python's types](/docs/snek-ffi.md#python) over: a class for each of Rattle's, one for a borrow of it, and a call for each copy.
- Port `ffi/kt` for the JVM and Android, with Java as a caller and the nursery that holds the last 64 returned handles of a thread.
- rust2's Kotlin still goes through the C ABI. Its [plan to call directly](https://github.com/kixel-ai/rust2/blob/4c9ccf9ea9084dae84224e42905ab7071a5cb441/quest/m1/ffi-boundary/kotlin-direct-glue.md) was never built, so build it here in Rattle+LLVM: flat JNI arguments and one direct buffer for each thread, with no call back into Java for a result.
- ART's collector waits for a `@FastNative` call, so only a leaf gets it.
- **`suspend` and `Flow`:** [We write no futures](/rattle/cancellation/README.md#cancellation) in Rattle. `moq_track`'s engine says to wait, and later names who to wake through [`pop_woken`](/rattle/moq_track). So the crate's manifest names such a pair, and Kotlin writes a `suspend fun` and a `Flow` over it. The continuation stays in Kotlin, and no callback goes into proven code. Port none of rust2's `future.rs` for this.
- The JDK and the Android SDK come from the flake, apart from the dev shell, as [`pythons`](/flake.nix) does. The emulator belongs in a recipe of its own, not in `just ci`.

**Checks**

- Compare each exported function with the interpreter's answers, as [`snek-ffi/examples/replay`](/snek-ffi/examples/replay) writes them for C and Python.
- Call from many threads while others close the same handles, on HotSpot, and on ART in an emulator. [`waits`](/snek-ffi/waits/src/lib.rs) has calls and drops that wait.
- Test `suspend` and `Flow` on `moq_track`, with a cancelled reader and one that is woken before it waits.
- Add unit tests verifying `@FastNative` is refused on functions with loops, double-close fails safely, and wake ordering does not lose notifications.
- Measure the calls in the README's table of [other languages](/docs/rust2.md#other-languages) against rust2's, on HotSpot and ART.

**Decisions**

- Decided 2026-12-23: ✅ call the crate directly from JNI without a C ABI layer (rejected: Kotlin over the C ABI).
- Decided 2026-12-24: ✅ land Python by itself, and leave Kotlin to this quest, built in Rattle+LLVM after `ffi-glue-direct.md` (rejected: both in one PR; building Kotlin on `call.rs` before deleting `call.rs`).

## Required

- [Python's extension in Rattle](/quest/m13/ffi-glue-direct.md) - establishes the Rattle+LLVM direct native-module pattern and deletes `call.rs`

## Hosts

- linux - Rattle only runs on x86-64 Linux (verify JVM checks on `mini`/macOS separately if needed)
- x86_64
