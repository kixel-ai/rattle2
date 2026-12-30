# A library that C calls

<!-- proven: c_abi_models -->
| Claim | How we know |
|---|---|
| [`c_abi`](#a-library-that-c-calls), functions that C calls and that call others in C, never panics, overflows or goes out of bounds, and gives what its contracts say | **Proven** by Rattle, about its MIR in `c_abi_models`, for any C that keeps [six contracts](../c_abi_models/imports.axioms), and if its callers keep each `requires` |
| `mir2llvm` makes a library of it that C calls as `clang` would, and that shows only the names on a list | **Tested**, [in detail](#a-library-that-c-calls), on [each platform](../../docs/mir2llvm.md#every-platform), including a physical iPhone 12 ARM64 run. ARM64 Windows remains compiled only |
<!-- /proven -->

`just c c_abi_models` makes `libc_abi_models.so` or `.dylib`, and `.a`, of proven MIR, the runtime and what C they need. There is no Rust in it, and no C between a caller and the Rattle.

```toml
# rattle/c_abi_models/snek.toml
[c]
calls = "c_abi_models::recorded"
sources = ["imports.c"]

[c.exports]
"c_abi::nth" = "c_abi_nth"

[c.imports]
"c_abi_raw::first" = "c_abi_first"
```

```rust
// rattle/c_abi/src/lib.rt
pub unsafe fn nth(values: &[u32], index: usize, mut visit: Visit<'_>) -> u32
    requires { index < length values.now }
```

```c
uint32_t c_abi_nth(const uint32_t *values, uintptr_t count, uintptr_t index, Visit visit);
```

- **An export is an ordinary function**, whose `requires` is what C has to keep. Beside that, a value has to be one of its type: a `bool` is 0 or 1, and a reference or a slice leads to memory with its elements. A float may be a NaN, unless the `requires` says otherwise. The thread has to round as C starts, to the nearest and a half to even, without FTZ or DAZ. An enum has one of its numbers, or the process ends: that is looked at in what C passes, what a reference of its leads to, what it wrote there, and in slice elements whose types have a boundary invariant. A slice may be null if it is empty, and with a length the process ends.
- **What it calls in C is only declared**, in an `unsafe extern "Rattle"` block of [a library crate](../c_abi_raw/src/lib.rt). [A thin program](../c_abi_models/src/main.rt) defines each function with a small body, a model, and calls each export. Rattle proves that program without any axiom, so the contracts can be kept, and its interpreter runs it. Then `mir2llvm` calls C where a model was.
- **What is trusted of C is in a file.** [`imports.axioms`](../c_abi_models/imports.axioms) has the contract of each function, with a reason why C keeps it. `just mir`, `just c` and `just ci` compare it with the declarations, and fail if one differs or lacks a reason. `just prove` doesn't, as the program with its models needs no axiom. The libraries below it are [`conditional`](../snek_standing/README.md#the-standing-in-rattle) by themselves.
- **A callback is one value**, [`Visit<'a>`](../c_abi_raw/src/lib.rt): the function and its `Context`, a type of its own. C owns that and lends it for `'a`, so nothing here can keep it for longer, free it, look into it, or give it to another function. The fields are private, and `mir2llvm_call` in the runtime takes the address of the pair. Its contract says only that it returns: what the function does is nobody's promise, and C has to pass a pair that belongs together.
- **Or a callback is two addresses**, as `snek ffi` has it: an import with the name `"*"` calls the function that its first argument leads to, with the others. That is a `&` of a type that `opaque` lists. So a callback may take and give what any import may, and each has [its contract](../lent_raw/src/calls.rt) and its line in `imports.axioms`.
- **`borrows` and `values`** are for what C only copies. A type on the first list is a struct of an address, a length, the address of what lent it and an epoch, as [`T_ref`](../../docs/snek-ffi.md#other-languages-without-rust2) is. With a length, but null for both addresses, the process ends where one is a parameter, as ours would take it as none. A borrow in a field isn't looked at. `[c.values]` says for each type how many numbers it has, as `"[u32; 2]"`, and C doesn't look into them. Such a type must be `Copy`, have no `Drop` or `UnsafeCell`, and have only bit patterns that the boundary checker can validate. `mir2llvm` refuses a type of another size or alignment.
- **The types** are numbers of up to 64 bits, `bool`, `f32`, `f64`, addresses, references, slices, structs with just `repr(C)` or `repr(transparent)`, and enums with the `repr` of a number. Those with data are a `union` in C. A reference or a slice leads to one of these too, and a `Vec` or a struct in Rattle's own layout crosses only by a raw pointer. In a field, a reference leads to numbers. A slice is only a parameter, as an address and a length, and `mir2llvm` refuses one in a field. What C has room for goes to a `&mut MaybeUninit<T>` or a `&mut Slot<T>`. A type of ours crosses as its address, if [`handles` or `pointers`](../ffi_runtime/README.md#who-may-use-a-handle) lists it. Any other type is refused by name, and so is a declared function without a name in C.
- **One kind of enum is refused for `clang`'s sake**: by value, with a number of 64 bits, where only some variants have an `f64` or two `f32` after it. On x86-64, `clang` 23 passes four of those eight bytes, also between two functions in C. GCC passes all.

| | How we know |
|---|---|
| `c_abi` keeps its contracts, whatever C is behind the declarations, as long as that keeps its own | **Proven** by Rattle, about its MIR |
| The contracts can be kept | **Proven**, by the models |
| [The C of `c_abi`](../c_abi_models/imports.c) keeps them, ends and unwinds nothing | Assumed, and **tested** by the calls below |
| A struct, a slice or a number is passed and returned as `clang` does it | **Tested** on 400 random signatures, each for an export and for an import, with opaque types and values without bytes too, on x86-64 Linux, macOS and Windows, ARM64 Linux, macOS and Windows, iOS, and both of Android: LLVM's text has the same parameters as `clang`'s for the same C declaration, and `clang` agrees on where each field is. On [all of them that run](../../docs/mir2llvm.md#every-platform), each function also gets random values from C, sends them into C twice, which overwrites its own copies, and returns what C gives |
| Both libraries answer as Rattle's interpreter does | **Tested** on [the same platforms](../../docs/mir2llvm.md#every-platform): a C program makes the calls that it recorded, at `-O0` and `-O3`, and on x86-64 Linux, ARM64 Linux and ARM64 macOS with AddressSanitizer too |
| A library shows the names on the list and no other, and lacks none | Checked each time that one is made |

`just ci` also checks that a wrong list of imports is refused: a function that C doesn't have, and three more [in CPython](../cpython_bytes/README.md#cpythons-rules-as-types).

**Three limits:**

- A crate can't both call a declared function and have a type that is in its signature, so types and declarations go into a crate below, as `c_abi_raw`.
- A contract that no body in Rattle can keep has no model, and so no library. That goes for clauses about IO, which Rattle refuses for [foreign code](../native_ffi/README.md#foreign-calls) too.
- `just c` takes several programs for one library, and each brings its own copy of what they share, statics included.
