# [M] Write Python's extension in Rattle

## Goal

`snek ffi CRATE --lang python` writes a CPython extension in Rattle that calls the crate without a C ABI of our own in between, and LLVM builds it. `snek-std`, `snek-python` and `call.rs` are gone, and with them the last Rust of a binding. It is the pattern for every language whose runtime loads native modules: Kotlin, Node and React Native.

## Plan

- The tables that name the module's functions to CPython hold pointers to them, and Rattle can't make a pointer to a function with a `requires`. So `snek ffi` writes them as data for `mir2llvm`. The two builds, `cp311-abi3` and `abi3t`, differ in these tables. Say if anything else differs, as native Rattle has no `#[cfg]`.
- The extension exports `PyInit_NAME` and imports CPython's stable C API. Start from [`cpython_raw`](/README.md#cpythons-rules-as-types), which has four with CPython's rules as types: a linear strong reference, a borrowed one, a token for the GIL, and a failure that has to be handled. No other import takes or gives a bare address either, and each contract says only what CPython's documentation does. Declare them once for all extensions, with a model for each, so `imports.axioms` lists them. Keep them few.
- **Have `mir2llvm` refuse what only the models may call**, as a crate with `unsafe` could forge a token with it. It refuses their helpers for an object by its layout, and not those for the GIL, an exception or a length, which Rattle may inline or leave out. So try to have each of them call one more declared function that `[c.imports]` doesn't name: that call can't be inlined, and is refused by name.
- `[c]` names the functions that only CPython has, as `host`, and `just c` refuses any other that is missing.
- **What that example showed:** a clause about contents is true only of what never changes, such as `bytes`. A borrowed reference out of a list or a dictionary has no owner that keeps it, so import the function that gives a strong one. Nothing says that no exception is set when a function is called, so clear or raise one before the next call. A callee may let go of the GIL or run Python code, so no import is `#[total]`.
- **Refused by Rattle's compiler beyond [the C functions of `snek ffi`](/README.md#other-languages-without-rust2):** a reference of ours that isn't given back once, and a call without the GIL. The token is `Copy`, so nothing can take it away. Instead, what runs without the GIL is a closure that has to be `Send`, which none that uses the token is.
- **Free-threaded `abi3t` invariants (carried from the TCB audit of `snek-python`):** call `PyObject_GetTypeData(obj, cls)` strictly with `obj`'s own defining class (never a sibling class like `EXPORTER`, per PEP 697), and synchronize module/type initialization under `Py_MOD_GIL_NOT_USED` so concurrent imports cannot overwrite global type pointers. [`snek-python`](/snek-python/src/class.rs) publishes each type by compare-and-swap, as a lock held while CPython makes a type could wait for the thread that waits for it. `test_imports` in [`snek-ffi/python/test.py`](/snek-ffi/python/test.py) loads one extension in eight threads: keep it.
- The Python that a caller sees, its stubs and its tests stay as [the extension in Rust](https://github.com/kixel-ai/rattle2/pull/253) has them. Its replay on each CPython, its thread tests, and AddressSanitizer checks are the test.
- Support [a library of several crates](/README.md#a-library-of-several-crates) in the Rattle+LLVM Python extension (one package with a module per crate) and move [`ffi/test.py`](/ffi/test.py) onto it.
- `snek ffi` shares what doesn't depend on the language, such as how an argument is borrowed or moved, with the C functions. [`snek-ffi/src/rattle.rs`](/snek-ffi/src/rattle.rs) writes those, and this extends it.
- **C, C++ and Go refuse a value that keeps a borrow of a handle**, such as `boundary`'s `Reader`, and Python has them today. Keep them with a counterpart in [`ffi_runtime`](/rattle/ffi_runtime), or drop them from Python too.
- Measure the same twelve calls, against that extension.

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
