# [S] Gate Go #cgo nocallback, fix Go empty-span pointer, and fix snek-python abi3t UB and init race

## Goal

Gate Go's `#cgo nocallback` directives on `snek-ffi`'s verified non-callback / destructor-purity checks, stop `GO_SPAN` in [`snek-ffi/src/go.rs`](/snek-ffi/src/go.rs) from passing a dangling or one-past-the-end Go pointer for empty borrows of Go's own memory, and fix `snek-python`'s free-threaded (`abi3t`) PEP 697 `PyObject_GetTypeData` contract violation and unsynchronized `static Class` initialization race so active Go and Python 3.15 free-threaded bindings are sound today.

Non-goals: rewriting Python's extension in Rattle (owned by [`ffi-glue-direct.md`](/quest/m13/ffi-glue-direct.md)) or fixing recursive `no_foreign_callback` analysis (owned by [`ffi-recursive-no-callback.md`](/quest/m13/ffi-recursive-no-callback.md)).

## Plan

Culprit PRs: [PR #210](https://github.com/kixel-ai/rattle2/pull/210) (`snek-ffi/src/go.rs`), [PR #253](https://github.com/kixel-ai/rattle2/pull/253) (`snek-python`).

Decided 2026-12-25:
- ✅ patch `snek-python` now while it remains tested in CI under `abi3t`, AND record the PEP 697 and concurrent-init requirements in [`ffi-glue-direct.md`](/quest/m13/ffi-glue-direct.md) so the Rattle CPython replacement preserves them (rejected: skipping the `snek-python` patch until deletion).
- ✅ fold the `GO_SPAN` empty-borrow dangling-pointer fix ([#355](https://github.com/kixel-ai/rattle2/issues/355), same culprit PR #210 and same [`snek-ffi/src/go.rs`](/snek-ffi/src/go.rs) file) into this quest so two parallel PRs do not collide on `snek-ffi/src/go.rs` (rejected: opening a separate quest colliding on `go.rs`).

- **Gate `#cgo nocallback` and fix empty `GO_SPAN` in [`snek-ffi/src/go.rs`](/snek-ffi/src/go.rs):**
  - Emit `#cgo nocallback {shim}` only when `function.no_foreign_callback` is true (mirroring [`snek-ffi/src/python.rs`](/snek-ffi/src/python.rs)).
  - Emit `#cgo nocallback go_{c}_free` only when `abi.api.only_frees(i)` holds (non-leaf destructors that may call foreign callbacks must omit `nocallback`).
  - Fix `GO_SPAN` so that when `node` is null, `ptr` is non-null, and `len == 0` (e.g. an empty slice borrowed back from Go's own memory, such as `fn after(&[u8], usize) -> &[u8]`), it hands Go the address of a static byte rather than a dangling or one-past-the-end pointer that Go's runtime stack/GC scanner may reject.
  - Add unit tests in `snek-ffi` verifying `#cgo nocallback` is present for leaf functions/destructors and omitted when `no_foreign_callback` or `only_frees` is false, plus a Go test exercising an empty borrow result cut from a Go view.
- **Fix `abi3t` PEP 697 UB and init race in [`snek-python`](/snek-python):**
  - Update `class::data<T>` in [`snek-python/src/class.rs`](/snek-python/src/class.rs) (and its callers across `plain.rs`, `view.rs`, `take.rs`, `class.rs`) to accept the object's defining `&Class` and call `ffi::PyObject_GetTypeData(object, class.get())` instead of passing `EXPORTER.get()` for unrelated classes.
  - Synchronize lazy `static Class` creation in [`snek-python/src/class.rs`](/snek-python/src/class.rs) (`make`) and [`snek-python/src/module.rs`](/snek-python/src/module.rs) (`exception`, `enumeration`) with a `std::sync::Mutex` (or `OnceLock`/CAS freeing the duplicate type) so concurrent module init under `Py_MOD_GIL_NOT_USED` cannot create and overwrite duplicate `PyTypeObject`s.
  - Run `snek-ffi`'s Python test suite including `abi3t` (free-threaded Python 3.15) and multi-threaded concurrent module import / type-data access tests.
- **Proven vs tested & verification:**
  - **Proven:** only input Rattle MIR. **Tested only:** `snek-ffi` Go codegen, `snek-python`, and CPython/cgo runtimes.
  - Run `cargo test -p snek-ffi -p snek-python` and Go/Python FFI checks in `just ci`.

## Closes

- [snek ffi: an empty borrow of Go's own memory may reach Go as a dangling pointer](https://github.com/kixel-ai/rattle2/issues/355)

## Related

- [Write the C functions of snek ffi in Rattle](/quest/m13/ffi-glue-c.md) - PR #333 also edits `snek-ffi/src/go.rs` and deletes `snek-ffi/src/glue.rs`
- [Write Python's extension in Rattle](/quest/m13/ffi-glue-direct.md) - inherits the PEP 697 and concurrent-init invariants when retiring `snek-python`
- [Allow snek ffi no_foreign_callback for recursive functions without callbacks](/quest/m13/ffi-recursive-no-callback.md) - refines `no_foreign_callback` precision

## Hosts

- linux - runs from fetched MIR on `azure-arm`, `fedora`, or `desktop`
- macos - `mini`, for the same checks
