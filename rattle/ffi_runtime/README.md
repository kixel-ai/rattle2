# Who may use a handle

<!-- proven: ffi_cases -->
| Claim | How we know |
|---|---|
| [`ffi_runtime`](#who-may-use-a-handle), rules for values that C has a handle of, gives each value one exclusive user or any number that share it, and refuses a borrow whose value changed, moved or was freed. C, C++, Go and Swift use it | **Proven** by Rattle, about its MIR, for any number of threads, [in detail](#who-may-use-a-handle) |
| [`task`](#tasks), which settles a call's completion against its cancellation, gives the callback either the result or a cancellation, for which it drops the result first. Its drain is done only when each dispatch and callback returned | **Proven** by Rattle, about the 64-bit MIR of `ffi_runtime`, [in detail](#tasks) |
| Each callback runs once, and a shutdown neither returns early nor forgets to be woken | Checked by Rattle's compiler, by types that are linear, [in detail](#tasks) |
| `shutdown` returns once all did, and `started` stays true and takes no lock | **Tested** from C and C++, [in detail](#tasks) |
| `ffi_cases`, a small library over it, does what its contracts say | **Proven** by Rattle, about its MIR |
| A C program gets the right answers of it, and each value is dropped once | **Tested**, [in detail](#who-may-use-a-handle) |
| The generated C, C++, Python, Go, Swift, Kotlin and Node async bindings, their mir2llvm lowering, and dispatcher, cancellation, teardown, fork and sanitizer behavior | **Tested only** by the binding and sanitizer suites. They are outside Rattle's proof |
<!-- /proven -->

[`ffi_runtime`](.) is the runtime of what [`snek ffi`](../../docs/snek-ffi.md#language-bindings) writes: who may use a value that C or Python has a handle of, how long a borrow of it stands, and when it is dropped. [`ffi_cases`](../ffi_cases) is a small library over it by hand, which [a C program](../ffi_cases/test.c) uses, with the claims about it. Python's functions are over the same runtime.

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
- **C may free a handle during a use**, such as a hold. The node counts the uses already, so a hold isn't an owner. [`ffi_free`](../ffi_free) leaves the handle with the node, as a [`dyn`](../ffi_parked/src/lib.rt) that hides its type, and whatever ends the last use frees it. Only that allocates, one small block. The value's drop must never panic, which each binding proves of its own types. If one may, the binding has no proof.

- **All values share one kind of node**, which knows no type: an epoch, and who uses the value, under a lock. Whoever frees a value gets its node ready for the next one, under the lock that the free has anyway, so making a handle takes no step at the node. The last node that was given back waits in [a `Spare`](src/spare.rt), from which one atomic step takes it, and up to 64 others in a list with a lock.
- **Any more nodes are freed, but a borrow from before still has something to ask.** A node is a seat of [a `Bench`](src/bench.rt), which has 64, and what it needs to lend a value is in boxes, which go when it gives up the seat. The bench stays, as one cache line for all its seats, and C's borrow has its address. All that a seat which nobody has keeps is the highest epoch that any such seat of the bench was at. Whoever gets a seat goes on from there, so no value gets an epoch that an older borrow names, and each such borrow is told `Outlived`.
- **So a burst of handles leaves about a byte for each that was there at once**, and the next burst that is no larger adds nothing. That is a bound by the peak, not a constant. Benches are made 64 at a time, which fill a page.
- **The seats of a bench share its lock**, which a thread has for a few steps at a time and never while a value is used or dropped. New nodes get their seats at 16 benches in turn, so that a few handles seldom share one.
- **A call that only reads a handle's own value, or lends a part of it, takes no lock**, but one step on an atomic to begin and one to end, in [the lane](src/lane.rt) of the handle. One use at the node stands for all of these. It lies in a place beside the node, where each such call reads at which epoch to lend. The first call takes the lock for it, and leaves it there when it ends. A call that needs the value alone, or a free, first ends the one that stands, unless a call goes on, and then it is refused as before. A value of no bytes has no lane. A call that lends from one handle and uses another begins that first use at the node, and so takes the lock twice, as does a use of what a call lent.
- **Each answer is that of [a small machine](specs/Gate.antt)**, after all that happened to the node before. That is a log, which exists only in the proof. A call takes the `Seen` of an earlier one, and its answer comes after that.
- **[Laws](src/laws.rt), [claims](../ffi_cases/src/claims.rt) and [walks](../ffi_cases/src/walks.rt) say it as a caller would**: what no two uses can have at once, what a borrow reads and when it is over, and what each call of three walks answers.
- **A call with a `&mut` may lend** a `&mut` or a `&` of a part of the value, until the next use of the value itself. Then the value is back as C left it. Until that, the block has [a loan](src/loan.rt) in the value's place, so no code of ours can touch the value.
- **A value that isn't `Sync`** has one use at a time, in an [`Exclusive`](src/exclusive.rt), and Rattle's compiler refuses code that shares it. It can lend a part that is `Sync` to any thread. A call that only needs a `&` of it has it alone all the same, so that ends what the value lent.

| | How we know |
|---|---|
| A value has one exclusive user or any number that share it, and none once it moved out, for any number of threads | **Proven** by Rattle, about its MIR |
| A borrow reads what was lent. Once the value changed, moved or was freed, each use of the borrow is told `Outlived` | **Proven** |
| A call that needs two values takes both, or gives back the one that it got | **Proven** |
| A use that nothing stands in the way of isn't refused, and any other is told why. If one of the walks' calls answers something else, something else happened to the value too | **Proven**, but for a call that may take the lane, whose answer is only **tested**. That nothing else did is only **tested** too |
| Who may use a `&mut` that C keeps, and until when | **Proven** |
| Its address leads to memory of the value, which nobody else reads, writes, moves or frees until C gives the hold back | **Proven**, up to the slice whose address [`hold_bytes`](../ffi_cases/src/bytes.rt) gives. That C stays within it, and writes only then, is its promise |
| What the value is after C wrote there | **Not proven**: a contract only says that it is a value of its type |
| A call in the lane reads the value while nobody changes, moves or frees it, and whoever ends the use that stands is the only one to | **Proven**, from the lane's atomic up |
| What a call in the lane lends stands just as long as what one at the node lends | **Proven**: each has the node and the epoch of one use, and the lifetime that the value had for that use |
| A node of the pool lends nothing and is ready for a value, and only one thread gets it | **Proven**, from the `Spare`'s atomic up |
| What a handle's block says of its value is that value's, whoever took it out last, and only one thread has it at a time | **Proven**, of [`Nook`](src/nook.rt) |
| Nobody ever waits for that, as only a thread takes it that has the node's lock or the value alone. So what the block says is always there | **Proven**, of [`Nook`](src/nook.rt), which has no loop |
| A borrow never stands again, though its node was freed and its seat lends another value | **Proven**: [`IsTable`](specs/Benches.antt), an invariant of the bench, has each seat that nobody has at no higher epoch than the one that the next goes on from |
| A burst of 128,000 handles gives its memory back, but for the benches and the pool, and two more add nothing. Borrows from before, during and after it are `Outlived` | **Tested** in [`test.c`](../ffi_cases/test.c), by the allocator's count and by the pages of the process |
| The block of a handle, which has the lane, outlives each call in it | Only **tested**, with AddressSanitizer, where a call and a free end at once. No contract speaks of the block then: the count of uses keeps it, and C's promise to free a handle once |
| A value that borrows has a use of its lender of its own. A call that changes, moves, takes or disposes of it gets it only when no other call uses it, and reads just what was lent. The count of calls that share it is that of the pieces that they hold | **Proven**, of [`Kept`](src/retained.rt) |
| It is refused once its lender was freed, it is dropped before its use of the lender ends, and the last use frees a lender that C freed before | Only **tested**, with AddressSanitizer, also where JavaScript [loses the lender to the collector](../../snek-ffi/javascript/kept.mjs), and where [C](../../snek-ffi/replay/handles.c), [C++](../../snek-ffi/replay/handles.cpp), [Go](../../snek-ffi/go/uses_test.go) and [Swift](../../snek-ffi/swift/kept.swift) race the lender's free with calls. That each such use is ended once is checked by Rattle's compiler, as it is linear |
| A handle is one allocation | **Tested** by counting them, with AddressSanitizer |
| A value is dropped once, and a refused call keeps what it was to take | Checked by the linear types of Rattle's compiler, and **tested** |
| Nothing is parked at a node whose value nobody uses, so no freed handle is left behind there | **Proven**: [`IsLocked`](specs/Nodes.antt), an invariant of the node |
| A free during a use parks the handle, the last use to end drops its value, and `free` drops the value unless a reader or a hold still has it | Only **tested**, with LeakSanitizer, also where a `free` and a release race. The contract says nothing if `free` gives nothing back |
| C gets the right status and value from moves, closes, borrows, holds, loans, views and 4 threads | **Tested** at `-O0` with AddressSanitizer, and at `-O3` |
| A call ends, and the place beside a node always comes back | **Not proven**. A call may wait for a lock, or try again at the lane's atomic when another call was first. The place is looked at when it runs. If it were out, that one box would leak, as somebody may still use it, and the node would get another. No test sees that |

- **An epoch is below 2⁵⁸, and stops at the last one.** C has it in one word with the seat. What is lent at the last one is over from the start, so none ever stands again by chance. That is 9 years off at a billion changes each second.
- **A value that borrows** is [a `Kept`](src/retained.rt): the use of its lender that goes on, and beside it the rest of the value. Each call makes the value of the two. A call that shares it reads the borrow for its own time, and one that changes it has it alone, and may only leave a part of what it borrowed. `take` begins one more use of the lender, and so is refused once that is gone. `dispose` begins none, so it always frees what the lender left there.
- **Orders of atomics:** those of the lane, of `Spare` and of `Nook` are the only ones that a proof here names. Only the thread with the lock touches all other state, and the lock is Rattle's `KeyedMutex` or `Mutex`.

**What a call from C costs**, by `swole` on a Ryzen 9 9950X, as the median of seven runs in turn. *Before* is with a lane that only reads took, and with a lock for what the block says of its value. The method was timed in a later set of runs, each about 3% slower. Both are from before nodes had seats, whose cost is below:

| ns and instructions | Before | Now |
|---|---:|---:|
| Read a field of a value | 16.0 / 104 | 16.0 / 102 |
| Borrow the bytes of a value | 33.4 / 256 | **15.4 / 87** |
| Call a method that lends its bytes | 38.0 / 253 | **15.8 / 87** |
| Make a handle, and free it | 52.5 / 477 | **24.8 / 347** |
| The same of `ffi_cases`, by hand | 62.4 / 598 | **38.0 / 509** |

Nearly all of the time to make and free one was in its atomic steps (4 left of 8). These are single-threaded; the first call after a mutation still takes the lock, and concurrent reads through the lane share one atomic counter. Under contention on a single shared handle, the lock path scaled poorly (~20× slower at 8 threads, ~70× at 32 threads on an earlier Xeon measurement), and the lane is unmeasured under multi-thread contention.

**What seats added**, from C to `ffi_cases` on a Neoverse-V3 that others used too. The instructions are exact, and the times are medians of seven runs:

| ns and instructions | Nodes that were never freed | Seats |
|---|---:|---:|
| Make a handle, and free it | 64 / 428 | 72 / 521 |
| Change a value | 73 / 218 | 83 / 280 |
| Lend a value from its node, and read it there | 117 / 390 | 130 / 520 |
| Make 1,000 handles, and then free them all, for each | **84 / 637** | 178 / 2,114 |

The last one is what it costs to free nodes, for handles past the 64 that the pool keeps.

## Tasks

[`task.rt`](src/task.rt) is what an async call of any language needs, whether generated glue or a `mir2llvm` trampoline calls it. `start` gives a `Task` for the caller, a `Dispatch` that is owed until the dispatcher returns, and a `Completion` that is owed until the callback does. `cancel` and `finish` race with one compare-exchange each. `shutdown` ends admission and waits for all that is owed. `started` reads one atomic, so a child may call it after `fork`.

| Claim | How we know |
|---|---|
| `finish` calls the callback with `(false, value)`, or drops the value and then calls it with `(true, None)` | **Proven**: its `delivered` clause |
| The runtime counts exactly what is owed, the count never under- or overflows, and the drain is `Done` only once nothing is | **Proven**: each debt has a [`Piece`](src/life.rt) of the runtime's `Life`. `Done` needs the life's name back, which the logic gives only when no piece is out |
| Each callback runs once, and each debt is paid | **Checked by the compiler**: a `Completion` and a `Piece` are linear, so losing one doesn't compile |
| A shutdown that waits is woken by the last return, and doesn't return before | **Checked by the compiler** too: only `Done` gives the linear `Drained` that `shutdown` ends with, and whoever makes a waiting drain `Done` gets the linear `Wake`. No theorem says that the notice reaches the listener |
| `shutdown` ends | **Tested.** It is `#[partial]`, as it waits for what C does. A dispatcher that loses its work, or a callback that calls `shutdown`, has it wait forever |
| `started` stays true, and the orders of the atomics here are right | **Tested** |
