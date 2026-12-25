# [L] Write the C functions of snek ffi in Rattle

## Goal

`snek ffi CRATE --lang c` writes the crate's C functions as Rattle, which is proven with the crate and built by LLVM. A C, C++ or Go program then links a library with no Rust in it.

## Plan

**First, two things that [the runtime](/README.md#who-may-use-a-handle) lacks and today's has.** Settle both in one pass and before any binding moves to it, as they meet in `Kept` and `Object`:

- **One allocation for a handle.** `Object::new` takes a `Box<T>`, so a handle costs two, and three if a reader may keep its value. Put the value into the handle's own block, which never moves. `Object`, `Handle`, `Owned`, `End` and `Kept` then have a `T` where they have a `Box<T>`, and `handles` has to let an `Arc` cross too, or a block with a count of its own. `Gate`, `Node`, `Life`, `Lend` and `laws` stay as they are.
- **A `&mut` counterpart of `Kept`, `Lent` and `Part`**, whose end gives back the value as C left it. The proof says who may use a loan and until when, but not that its address leads to the value: [`as_mut`](/rattle/ffi_cases/src/journal.rt) gives C a raw one. `BytesMut` has no address of its `Object`, so it has to work from the node and the epoch. A `&mut` call can then return a borrow, and a value that isn't `Sync` lend a view that is, which `Lone`'s mutex doesn't allow.

**Then the glue:**

- `snek ffi` writes a crate of functions with a `requires` over the proven crate and [the runtime](/README.md#who-may-use-a-handle), instead of [`glue.rs`](/snek-ffi/src/glue.rs)'s Rust, and [the `[c]`](/README.md#a-library-that-c-calls) that gives each its C name. A program over that library calls each function once. `just mir` proves it, and its MIR is uploaded like that of any crate. So a build for ARM64, a Mac or Android still needs no Rattle.
- One such crate for each proven crate, and `just c` links them into one library. `mir2llvm_call`, which only callbacks need, and all else that the glue or the runtime calls in C, is declared in one crate below with the types that it takes, and has its model in one more: a crate that calls a function of C's can't have a type that is in its signature. No glue declares its own. Each program brings its own copy of the runtime, statics included, so the state of a handle has to be in the handle. A crate of 3,000 functions takes over half of Rattle's step limit, and the bindings of four crates already have 721.
- [A library of several crates](/README.md#a-library-of-several-crates) keeps one type for all of them: the glue of a type is there once, in the crate that declares it. [`snek-ffi/libraries.sh`](/snek-ffi/libraries.sh) tests that.
- **Two libraries that were built apart share no owned value.** Each has [a `Bytes` of its own](https://github.com/kixel-ai/rattle2/pull/253), and lends the other a view without a copy. So the runtime calls no function of another library.
  - Decided 2026-12-25 by the maintainer: ✅ a type of its own for bytes of another library, once a crate keeps such bytes after a call: an address, a length and the function that frees them. Only functions that can keep them take it, so our own buffers stay small and a copy stays visible. Until then what a crate keeps is copied once (rejected: a function pointer in each buffer, as a `Vec<u8>` would be copied all the same).
- **Readers of one handle on many threads** wait for its one lock, [which costs them more than today](/README.md#who-may-use-a-handle). Bring [BRAVO's table](/snek-std/src/borrow.rs) back, proven, only if `moq` has a handle that so many threads share.
- **What crosses:** a type of numbers alone goes by value, and any other is a handle, lent as `T_ref`. The glue converts nothing. It adds `clone`, `==`, `hash`, a getter for each field, and what makes a value of its fields and takes it apart: each is a small function to prove, that copies and allocates what its line in the header says.
- **No import takes or gives a bare address where the other side has a rule about it**, and none of the glue's own types hides one. [`cpython_raw`](/README.md#cpythons-rules-as-types) shows how, and `mir2llvm` passes all of it:
  - What C owns, or gives us to own, is a linear `repr(transparent)` struct around the `Box` of a type that `[c]` lists as `opaque`. A borrowed one is a reference to that type.
  - Failure is a `Result` of such a struct, whose `Err` is null for C, or a linear number that only gives a `Result`. What has to be cleared or passed on after it is a linear value without bytes.
  - What a caller has to hold, such as a lock, is a `Copy` value without bytes that a function asks for, with a lifetime, and not `Send` if it is a thread's.
  - Rattle's compiler refuses a leak, a second free, a use after it and an ignored failure, and no theorem states them. So count them as checked by the compiler, and claim as proven only what a clause says.
  - `unsafe` can forge each of these values, so no body in the glue has it, and a check of all its files says so. An export with a `requires` is a `pub unsafe fn`, which is fine.
  - A handle of ours is the reverse of an `opaque` type: we need its layout, and C doesn't. [`handles`](/README.md#who-may-use-a-handle) in the `[c]` lists such types, and then a `Box` or a `&` of one crosses. A slice of handles crosses as well, though C doesn't have the layout to index it: refuse that in `mir2llvm`.
- **Proven of each function:** the `requires` of the crate's function holds when it is called, and nothing panics. That each argument it takes is dropped once and a result is C's to free is its types'. `snek ffi` still refuses an export with a `requires` at once, by its rule, and the proof shows that the rule let none through.
- **Not proven:** that C keeps its side, what a callback in another language does, and all that is written in that language.
- A callback is [one value with its context](/README.md#a-library-that-c-calls), which C lends, and `mir2llvm_call` takes its address. The contract says no more than that it returns. That passes the context alone. A callback that takes or gives more gets it through memory that the context leads to, or its own function in the runtime.
- An enum with data is a `union` in the header. Give it the `repr` of a number of 32 bits: `mir2llvm` passes it as C does its `union`, and `clang` agrees on its layout. With 64 bits, [`clang` can lose a float](/README.md#a-library-that-c-calls), so that is refused.
- The header, `api.json` and the C++ and Go code stay byte for byte, but for what the change needs. The replays of C, C++ and Go under AddressSanitizer are the test.
- Then delete `glue.rs`, and what only it used of `snek-std`. Its [`loom` models](/snek-std/tests/models) go too, as a claim of [`ffi_runtime`](/rattle/ffi_runtime) or [`ffi_cases`](/rattle/ffi_cases) says for any number of threads what each tries with two or three:

  | Model | In its place |
  |---|---|
  | `biased_readers_and_writer`, `refused_writer_keeps_bias` | `Exclusive::beside_shared`, and `reads_what_was_lent` |
  | `bias_taken_mid_run`, and the bias in the others | Nothing: there is one count under a lock, and no bias |
  | `shared_column_and_close` | `is_closed`: a second close finds the value gone |
  | `stale_use_against_reuse` | `a_free_ends_borrows`, and `outlasts`: an epoch names one lifetime, also after the node lends another value |
  | `bumped_lender` | `a_change_ends_borrows` |
  | `loan_use_against_direct_use`, `loan_use_against_another` | `Exclusive::twice` and `Exclusive::beside_shared`, and `a_loan` for who is refused, and why |
  | `direct_uses_end_a_loan_once` | `a_loan` for a first use that shares the value, `a_look` for one that has it alone, and the machine's `after_shared`, by which the next one ends none |
  | `one_invalidation_per_published_epoch` | `a_borrow`: a use that shares or gives back ends no borrow. An epoch also ends if nothing was lent at it, which 64 bits have room for |
- Measure a scalar call, a getter of a record and lent bytes against the Rust glue, the size of each library, the CPU time to build one, and what the proof of `moq_wire`'s glue costs.

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
