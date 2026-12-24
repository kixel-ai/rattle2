# [L] Python and Kotlin by snek ffi

## Goal

`snek ffi --lang python,kotlin` writes a CPython extension and a JNI library that call the safe Rust of a proven crate directly, without the C ABI between. Both give what Rattle's interpreter gives for `moq_wire`, `moq_auth` and `slab`, from start to end.

## Plan

**Python**

- Port `ffi/py`, which calls Rust directly: one `cp311-abi3` extension with type stubs, and zero-copy `memoryview`s of what Rust lends.
- Free-threaded CPython gets its own `abi3t` build. rust2 [dropped that](https://github.com/kixel-ai/rust2/pull/1613), so take it from the commit before, [`61a6a765`](https://github.com/kixel-ai/rust2/tree/61a6a76556fd6aade73d12089f0676c82df87048/ffi). There is no GIL to keep there.
- Keep the GIL across [a leaf call](/README.md#leaf-calls), and release it for any other. Those facts leave out the glue, so say of Python's own why it waits for nothing that a thread holds while it wants the GIL, as [rust2 does](https://github.com/kixel-ai/rust2/blob/4c9ccf9ea9084dae84224e42905ab7071a5cb441/ffi/c/src/abi/class.rs).

**Kotlin and Java**

- Port `ffi/kt` for the JVM and Android, with Java as a caller and the nursery that holds the last 64 returned handles of a thread.
- rust2's Kotlin still goes through the C ABI. Its [plan to call Rust directly](https://github.com/kixel-ai/rust2/blob/4c9ccf9ea9084dae84224e42905ab7071a5cb441/quest/m1/ffi-boundary/kotlin-direct-glue.md) was never built, so build it here: flat JNI arguments and one direct buffer for each thread, with no call back into Java for a result.
- ART's collector waits for a `@FastNative` call, so only a leaf gets it.
- **`suspend` and `Flow`:** [We write no futures](/README.md#cancellation) in Rattle. `moq_track`'s engine says to wait, and later names who to wake through [`pop_woken`](/rattle/moq_track). So the crate's manifest names such a pair, and Kotlin writes a `suspend fun` and a `Flow` over it. The continuation stays in Kotlin, and no callback goes into proven code. Port none of rust2's `future.rs` for this.

**Checks**

- Compare each exported function with the interpreter's answers, and with what [`ffi/test.py`](/ffi/test.py) and [`python/test.sh`](/python/test.sh) check. Then `python/test.sh` uses `snek ffi`. `ffi/test.py` does too once [`ffi` is one library of several crates](/quest/m13/rattle-ir-and-ffi-core.md), so whichever of the two quests lands second moves it.
- Call from many threads while others close the same handles, on a CPython with a GIL, on one without, on HotSpot, and on ART in an emulator.
- Test `suspend` and `Flow` on `moq_track`, with a cancelled reader and one that is woken before it waits.
- Plant a kept GIL around a call that waits, a `@FastNative` on one with a loop, a handle freed twice, a `memoryview` that outlives its owner, and a lost wake. See each caught.
- Measure the calls in the README's table of [other languages](/README.md#other-languages) against rust2's, and Kotlin's on HotSpot and ART.

**Decisions**

- Decided 2026-12-23: ✅ ship `abi3t` again beside `cp311-abi3` (rejected: refusing free-threaded CPython, as rust2 does now).
- Decided 2026-12-23: ✅ call Rust directly from both languages (rejected: Kotlin over the C ABI).

## Required

- [Python's extension in Rattle](/quest/m13/ffi-glue-direct.md) - is the pattern for Kotlin's JNI library. Python itself landed before it

## Hosts

- linux - from committed or fetched MIR. The Android emulator wants KVM, so `desktop` or `fedora`
- macos - `mini`, for the JVM and Python there
