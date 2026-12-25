# Who may use a handle

<!-- proven: ffi_cases -->
| Claim | How we know |
|---|---|
| [`ffi_runtime`](#who-may-use-a-handle), rules for values that C has a handle of, gives each value one exclusive user or any number that share it, and refuses a borrow whose value changed, moved or was freed. No binding uses it yet | **Proven** by Rattle, about its MIR, for any number of threads, [in detail](#who-may-use-a-handle) |
| `ffi_cases`, a small library over it, does what its contracts say | **Proven** by Rattle, about its MIR |
| A C program gets the right answers of it, and each value is dropped once | **Tested**, [in detail](#who-may-use-a-handle) |
<!-- /proven -->

[`ffi_runtime`](.) has the rules of [`snek-std`](../../snek-std), the runtime of [`snek ffi`](../../docs/snek-ffi.md#other-languages-without-rust2), as Rattle: who may use a value that C has a handle of, how long a borrow of it stands, and when it is dropped. **No binding uses it yet.** [`ffi_cases`](../ffi_cases) is a small library over it, which [a C program](../ffi_cases/test.c) uses.

```toml
# rattle/ffi_cases/snek.toml
[c]
# C has the address of one of these, or room for it on its stack.
handles = ["ffi_cases::bytes::BytesMut", "ffi_cases::bytes::BytesRef", "ffi_cases::bytes::Hold"]
# Each of these is one address in Rattle too, and that is what C has.
pointers = ["ffi_cases::journal::Journal", "ffi_cases::journal::Reader", "ffi_cases::tally::Tally"]
```

- **`handles`** lets a `Box`, a `&`, a `&mut` and a `&mut MaybeUninit` of a type cross, each as an address.
- **`pointers`** lets the type itself cross as the address in it. C passes the same for a `&` of it, which the callee writes to its own stack. An `Option` of it is null for C if there is none, and so is a `Result` whose error has no bytes. Both need an address inside that Rattle knows is never null, so not a raw pointer. `mir2llvm` refuses a type that isn't a struct with one address in it, and any slice or array of a type of either list, as C couldn't index it.
- **A handle is one allocation**: a value and all that says who may use it are in [one block](src/block.rt), which never moves. Whatever keeps the value after C freed the handle, such as a reader, is one more owner of the block. Owners are counted under the lock of the node, up to 2⁶⁴ − 1, after which the block is never freed.

- **All values share one kind of node**, which knows no type: an epoch, and who uses the value, under one lock. A node is never freed but lends the next value. So a borrow that C kept for too long still has a node to ask, which answers `Outlived`.
- **Each answer is that of [a small machine](specs/Gate.antt)**, after all that happened to the node before. That is a log, which exists only in the proof. A call takes the `Seen` of an earlier one, and its answer comes after that.
- **[Laws](src/laws.rt), [claims](../ffi_cases/src/claims.rt) and [walks](../ffi_cases/src/walks.rt) say it as a caller would**: what no two uses can have at once, what a borrow reads and when it is over, and what each call of three walks answers.
- **A call with a `&mut` may lend** a `&mut` or a `&` of a part of the value, until the next use of the value itself. Then the value is back as C left it. Until that, the block has [a loan](src/loan.rt) in the value's place, so no code of ours can touch the value.
- **A value that isn't `Sync`** has one use at a time, in an [`Exclusive`](src/exclusive.rt), and Rattle's compiler refuses code that shares it. It can lend a part that is `Sync` to any thread. A call that only needs a `&` of it has it alone all the same, so that ends what the value lent.

| | How we know |
|---|---|
| A value has one exclusive user or any number that share it, and none once it moved out, for any number of threads | **Proven** by Rattle, about its MIR |
| A borrow reads what was lent. Once the value changed, moved or was freed, each use of the borrow is told `Outlived` | **Proven** |
| A call that needs two values takes both, or gives back the one that it got | **Proven** |
| A use that nothing stands in the way of isn't refused, and any other is told why. If one of the walks' calls answers something else, something else happened to the value too | **Proven**. That nothing else did is only **tested** |
| Who may use a `&mut` that C keeps, and until when | **Proven** |
| Its address leads to memory of the value, which nobody else reads, writes, moves or frees until C gives the hold back | **Proven**, up to the slice whose address [`hold_bytes`](../ffi_cases/src/bytes.rt) gives. That C stays within it, and writes only then, is its promise |
| What the value is after C wrote there | **Not proven**: a contract only says that it is a value of its type |
| A handle is one allocation | **Tested** by counting them, with AddressSanitizer |
| A value is dropped once, and a refused call keeps what it was to take | Checked by the linear types of Rattle's compiler, and **tested** |
| `free` drops the value unless a reader still has it | Only **tested**. The contract says nothing if `free` gives nothing back |
| C gets the right status and value from moves, closes, borrows, holds, loans, views and 4 threads | **Tested** at `-O0` with AddressSanitizer, and at `-O3` |
| A call ends, and a node of the pool is empty | **Not proven**. The second is looked at when it runs |

**The claims and walks are what sees a mistake that the code and its specification share.** We planted 20 of those by hand, and 29 in one of the two, before a handle was one block. The proofs refused all but two, and 9 of them only by the claims and walks. No proof sees a `free` that leaks, which AddressSanitizer does, or a shared use that ends borrows for no reason, which the C program does. Nothing was planted in what is new since.

- **The epoch has 64 bits and stops at the last one.** What is lent then is over from the start, so none ever stands again by chance.
- **Orders of atomics:** no proof here names one. Only the thread with the lock touches the state, and the lock is Rattle's `KeyedMutex`. The [`loom` models](../../snek-std/tests/models) are about code that this doesn't have: a count without a lock, and a table of readers.

Instructions of the same call from C, as callgrind counts them on x86-64:

| | `snek-std` | `ffi_runtime` |
|---|---|---|
| Lend the bytes of a handle | **132** | 190 |
| Hold borrowed bytes, and release them | 130 | **105** |
| Lend them as a `&mut` | **103** | 148 |
| Add a byte | **99** | 164 |
| Make an empty value and free it | **333** | 463 |
| Make one, add a byte and free it | **579** | 753 |
| Make a reader and free it | **536** | 673 |

With one block, a handle is made and freed for 128 instructions less than with a `Box` in it, but lending costs 33 more and a reader 138 more.

And the CPU time of one when threads do nothing else to one handle, as the median of three runs on a shared Xeon with 32 cores. These are from before a handle was one block, and its lock is still one:

| Threads | Lend: `snek-std`, `ffi_runtime` | Hold: `snek-std`, `ffi_runtime` |
|---|---|---|
| 1 | 34, 43 ns | 17, 31 ns |
| 8 | **48**, 946 ns | **20**, 587 ns |
| 32 | **56**, 3,039 ns | **25**, 3,776 ns |

**So threads that share one handle pay for the lock.** `snek-std` keeps readers apart in a table, and this has none until a crate has a handle that so many threads read at once.

**What a binding still lacks** is the glue itself, [the C functions](../../quest/m13/ffi-glue-c.md).
