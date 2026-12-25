# CPython's rules as types

<!-- proven: cpython_models -->
| Claim | How we know |
|---|---|
| [`cpython_bytes`](#cpythons-rules-as-types), functions that Python calls and that call CPython's own, never panics, and gives what its contracts say | **Proven** by Rattle, about its MIR in `cpython_models`, for a CPython that keeps [four contracts](../cpython_models/imports.axioms) |
| It gives each reference back once, asks for the GIL and handles each failure | Checked by the types of Rattle's compiler, and **tested** in a real CPython, [in detail](#cpythons-rules-as-types) |
<!-- /proven -->

**An import never takes or gives a bare address where the other side has a rule about it.** [`cpython_raw`](../cpython_raw/src/lib.rt) shows that for four functions of CPython's stable ABI. `mir2llvm` calls CPython's own, with no C of ours in between.

```rust
/// `PyObject *PyBytes_FromStringAndSize(const char *, Py_ssize_t)`: a new object with a copy of these bytes. Null is the `Err`.
pub safe fn PyBytes_FromStringAndSize(python: Python<'_>, bytes: &[u8]) -> Result<Owned, Raised>
    ensures { elim result [ Ok object ↦ object ≡ Some bytes.now | Err _ ↦ ⊤ ] };
```

| CPython's rule | In Rattle | In C | What refuses a mistake |
|---|---|---|---|
| A strong reference is given back once, and not used after | `Owned`, which is linear | its address | the compiler |
| A borrowed one ends with its owner | `&Object` | its address | the compiler |
| Only a thread that holds the GIL calls | `Python<'_>`, which can't go to another thread | nothing | the compiler |
| Null, or a length of -1, says that an exception is set | a `Result`, or a `Length` that has to become one, with a linear `Raised` | null, or -1 | the compiler |
| A new `bytes` object has the bytes that it was made of | the `ensures` | nothing | the proof |

**Only the last is the proof's.** Rattle's compiler checks the others by types, moves and lifetimes, which no theorem states, so it is trusted there as `rustc` would be. None of it costs an instruction: [`length_or`](src/lib.rt) is a call, a test of the sign and `PyErr_Clear`.

```toml
# rattle/cpython_models/snek.toml
[c]
opaque = ["cpython_raw::Object"]
host = ["PyBytes_FromStringAndSize", "PyBytes_Size", "PyErr_Clear", "Py_DecRef"]
```

`host` has the names that only the process has which loads the library. Any other that is missing is an error, and so is one on the list that nothing calls.

| | How we know |
|---|---|
| `cpython_bytes` keeps its contracts, such as that a new object has the right length and `is_kept` is true, as long as CPython keeps its own | **Proven** by Rattle, about its MIR |
| CPython keeps [those four](../cpython_models/imports.axioms) | Assumed, from its documentation |
| `mir2llvm` calls each as CPython's `Python.h` declares it | **Tested**, by what `clang` makes of that header |
| The library works in CPython 3.14 | **Tested** on x86-64 Linux, ARM64 Linux and ARM64 macOS, at `-O0` with AddressSanitizer and at `-O3`: it answers as Rattle's interpreter does, raises CPython's own `TypeError`, and after 1,000 calls no reference and no object is left or lost. The test sees `Py_IncRef` in the place of `Py_DecRef` |

**What isn't possible, and what is there instead:**

- **No proof is about CPython's object.** To Rattle, an `Object` is a list of bytes or none, which the models make on Rattle's heap. The contracts speak of that, and the real one is assumed to act alike. `opaque` makes this safe: `mir2llvm` has no layout for the type, so it refuses code that reads, copies, measures or drops one, and only its address goes through.
- **The GIL is no ghost.** A ghost parameter in Rattle has no lifetime, and may be used again on another thread. So the token is a value without bytes, for which C passes nothing. Whoever calls an export promises to hold the GIL, as `ctypes.PyDLL` does.
- **`unsafe` can forge** a token, an exception or a reference, and nothing notices. We found no way to have Rattle forbid it. `cpython_bytes` has none, which `just ci` checks, and generated glue has to be the same.
- **Nothing says that no exception is set** when a function is called. A `Raised` has to be used up at some point, and another call may come first.
- **Contents hold only where nobody can change them**, as in `bytes`. A callee may let go of the GIL or run Python code, so a clause about a list would be false. A borrowed reference out of a list has no owner that keeps it, so take a function that gives a strong one, as `PyList_GetItemRef`.
- **Nothing says that a call ends**, as the last `Py_DecRef` of an object may run Python code.
