# [M] Fix C++ callback zero-fabrication UB, Python buffer abort & int-subclass bug, Kotlin/Node/TS races, and snek ffi pack bugs

## Goal

Close verified Critical/High/Medium soundness, memory-safety, crash, concurrency, and packaging bugs across [`snek-ffi`](/snek-ffi), [`mir2llvm/src/{python,node}.rs`](/mir2llvm/src), [`rattle/cpython_values`](/rattle/cpython_values), [`snek-ts`](/snek-ts), [`mir2llvm/web.mjs`](/mir2llvm/web.mjs), and [`snek/src/ffi/pack`](/snek/src/ffi/pack):

1. **C++ callback exception fallback UB ([`snek-ffi/src/cpp.rs`](/snek-ffi/src/cpp.rs#L26-L43,L278-L315)):**
   - `cpp::files` only rejects non-`Bytes`/non-`String` `Type::Object(i)` as throwing callback fallbacks; it allows opaque `Copy` records (`Type::Record(i)` with `record.opaque.is_some()`) and aggregates containing them, for which `first()`/`settle()` emits `{}` (all-zero bytes). That either injects arbitrary invalid zero bytes into proven Rattle code (bypassing `entering.rs` when `needs_check == false`, violating ghost invariants) or triggers `mir2llvm_abort()` instead of unwinding the C++ exception.
   - Reject callback fallback types only when the fallback value construction would materialize an opaque `Copy` `Record` or a non-`Bytes`/`String` `Object`. Recurse through tuples, arrays, records, and the first variant of an enum, while treating `Option` as constructible `None` without inspecting its payload and `Result` as its `Err` fallback without inspecting the `Ok` payload, matching `snek-ffi/src/rattle/types.rs:274`.
2. **Python misaligned-buffer `SIGABRT` & `int`-subclass exception corruption ([`mir2llvm/src/python.rs`](/mir2llvm/src/python.rs#L1070-L1084), [`rattle/cpython_values/src/number.rt`](/rattle/cpython_values/src/number.rt#L92-L118,L199-L239)):**
   - In `mir2llvm/src/python.rs::ITEMS` (`mir2llvm_py_items_*`), when `%buf` is misaligned (`%start == null`), `%n` is left non-zero, causing `crossing.rs:1487`'s `is_missing(address, len)` to call `@mir2llvm_abort()` instead of returning `None` (unlike `TEXT` at lines 1043-1046). Zero `%n` whenever `%start == null`.
   - In `rattle/cpython_values/src/number.rt::halves()` & `narrow()`, `take_i128` / `take_u128` call `PyNumber_And`/`PyNumber_Rshift` on `int` subclasses (invoking arbitrary Python overrides) and treat `PyLong_AsLongLongAndOverflow` with `overflow == 0` as success without checking `PyErr_Occurred()`, returning `Ok(-1)` with an active exception set (violating CPython's C-API contract and `imports.axioms:112-115`). Convert non-exact `int` subclasses cleanly (or use CPython's exact `PyLong` byte/integer conversion without Python dunder dispatch, and always verify `PyErr_Occurred()` / exact `int` result in `narrow()`).
3. **Node, Kotlin, and JS/TS runtime races & validation bugs:**
   - **Node async `made()` OOM leak ([`snek-ffi/src/rattle/node.rs`](/snek-ffi/src/rattle/node.rs#L1177-L1180), [`snek-ffi/src/native/native.mjs`](/snek-ffi/src/native/native.mjs#L245-L272)):** allocate the JS task wrapper *before* queuing libuv `Work` (or abort/dispose queued results on synchronous throw) so `made()` failure cannot leak returned native handles or leave moved JS handles live. Retain the `"bytes"` entry in [`mir2llvm/src/node.rs`](/mir2llvm/src/node.rs#L849-L896) because `OWN` uses its name for lookup and emission, but remove only its stale template text if `bytes(target)` remains the source of the generated helper.
   - **Kotlin async & reader bugs ([`snek-ffi/src/kotlin/tasks.kt`](/snek-ffi/src/kotlin/tasks.kt#L44-L63), [`readers.kt`](/snek-ffi/src/kotlin/readers.kt#L94-L118), [`runtime.kt`](/snek-ffi/src/kotlin/runtime.kt#L30-L35,L82-L121)):** catch/clean up in `asynchronous()` if `Dispatchers.Default.dispatch` throws (preventing leaked `Task`/`Work` and permanent `Owed` shutdown hangs); prevent double `closeReader(reader)` on cancellation in `ReaderPump.stepsCopy`; avoid pinning up to 64 dead handles indefinitely per pooled thread in `ThreadLocal<Nursery>` (e.g. scope/clear or bound lifetime); and clean up stale Windows temp DLLs cleanly.
   - **JS/TS validation gaps ([`snek-ts/src/shared.mjs`](/snek-ts/src/shared.mjs#L59-L67), [`snek-ffi/src/native/native.mjs`](/snek-ffi/src/native/native.mjs#L117-L136,L210-L214), [`mir2llvm/web.mjs`](/mir2llvm/web.mjs#L766-L783)):** enforce the `0x7fff_ffff` length cap in `numbersOf` for already-matching `TypedArray`s and lengthless iterables; use `isKind`/`bufferOf` in `native.mjs::borrowBytes` and check live `byteLength` on resizable/detached `ArrayBuffer`s in `View`; reject negative lengths (`{ length: -1 }`) in `web.mjs::copyIn`.
4. **`snek ffi pack` bugs ([`snek/src/ffi/pack/python.rs`](/snek/src/ffi/pack/python.rs#L42,L52,L136,L146), [`setup.py.in`](/snek/src/ffi/pack/setup.py.in#L14-L20), [`native.rs`](/snek/src/ffi/pack/native.rs#L75-L103,L174,L259-L306)):**
   - Normalize hyphenated distribution names in PEP 427 `.whl` filenames (`{package}-{version}-{tag}.whl` matching `.dist-info`).
   - Fail closed in `setup.py.in` on unsupported OS/arch instead of silently installing `*-x64` (matching `pack/node.rs:64-68`).
   - Emit `pkgconfig/{target}/{name}.pc` only for packed targets, emit proper Windows library link flags (not POSIX `-l`), verify exported entry symbols for Python (`PyInit__native`), Kotlin (`Java_org_kixel_rattle_*`), and Node (`napi_register_module_v1`), and strip at most one leading `_` on Mach-O (`strip_prefix('_')` instead of `trim_start_matches('_')`).

Non-goals: bounding `ffi_runtime` freed handle nodes (tracked in PR `#837` / [`/quest/m13/bound-ffi-runtime-nodes-and-wait-proof.md`](/quest/m13/bound-ffi-runtime-nodes-and-wait-proof.md)), Python `abi3t`/fork hangs (`quest/m9/fix-python-*`), or new `snek ffi` features (frozen under `m18` pull gate).

## Plan

Decided 2026-12-31 (orchestrator, `/quest-plan` read-only bug hunt):
- ✅ Close all verified C++, Python, Kotlin, Node, JS/TS, and `snek ffi pack` soundness/crash/packaging bugs together with regression tests for every target, and re-prove `rattle/cpython_values` (rejected: leaving C++ opaque-`Copy` callback fallback returning `{}` or Python `ITEMS` aborting on unaligned `memoryview`).

1. **C++ & Python fixes:**
   - Add a `contains_unconstructible_fallback` check in `snek-ffi/src/cpp.rs` that follows the fallback value construction, recursing through tuples, arrays, records, and the first variant of an enum while skipping `Option` payloads and `Result` `Ok` types, and refusing opaque records or non-`Bytes`/`String` objects that would be materialized. Add a unit test in `snek-ffi/src/cpp/test.rs`.
   - Zero `%n` when `%start == null` in `mir2llvm/src/python.rs::ITEMS` (matching `TEXT`); add a Python regression test passing an unaligned `memoryview(bytearray(16))[1:9].cast('I')` and asserting a clean Python exception rather than `SIGABRT`.
   - Fix `rattle/cpython_values/src/number.rt` (`halves`/`narrow`) so `int` subclasses cannot invoke Python `__and__`/`__rshift__` or leave an active exception on `Ok`; re-prove `cpython_values` and refresh `mir/` (`just mir --upload cpython_values`), and add a `BadInt(int)` subclass test in Python FFI tests.

2. **Node, Kotlin, JS/TS, and `snek ffi pack` fixes:**
   - Fix Node async `start()` ordering and `native.mjs` rollback/cleanup, retain the `node.rs` `"bytes"` lookup entry while removing only stale template text, fix Kotlin `tasks.kt`/`readers.kt`/`runtime.kt`, and fix `shared.mjs`/`native.mjs`/`web.mjs` validation gaps with unit tests.
   - Fix `snek/src/ffi/pack/{python.rs,setup.py.in,native.rs}` and extend `snek/src/ffi/pack/test.rs` with hyphenated wheel names, unsupported-arch `setup.py` refusal, subset-target `.pc` checks, Windows `.pc` flags, and Python/Kotlin/Node symbol export checks.

## Related

- [`/quest/m12/harden-mir2llvm-boundary-and-tv-soundness.md`](/quest/m12/harden-mir2llvm-boundary-and-tv-soundness.md) - sibling C/JNI/wasm32 boundary validation fixes
- [`/quest/m12/expand-snek-ffi-fuzz-coverage.md`](/quest/m12/expand-snek-ffi-fuzz-coverage.md) - adds callbacks, opaque `Copy` records, and adversarial Python/JS inputs to `snek-ffi-fuzz`
