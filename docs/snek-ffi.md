# Language bindings

<!-- proven: waits lent kept moq_wire_c snek_moq_c sessions_c slab_c kept_c boundary_c lent_c boundary_py moq_wire_py snek_moq_py slab_py waits_py moq_wire_node slab_node kept_node tasks_node cpython_cases slab_kt moq_wire_kt gates_kt snek_moq_kt -->
| Claim | How we know |
|---|---|
| [`snek ffi`](#language-bindings) gives C, C++, [Go](#go), [Python](#python), [Kotlin](#kotlinjvm-and-android) and [Node](#node) the functions of a proven crate, and says which of them [never wait](#leaf-calls) | **Tested** against Rattle's interpreter, [in detail](#language-bindings) |
| C and web wrappers agree with MIR before optimization | **Validated** by [`mir2llvm-tv`](mir2llvm.md#each-function-against-its-mir) for reached bodies and C guard paths. It checks symbolic argument and result bytes, ABI attributes and import symbols for the covered C bindings, and wasm32 wrapper layouts and exports. Clang agreement, runtimes and language engines remain **tested** only |
| The binding test programs [`waits`](../rattle/waits) and [`lent`](../rattle/lent) never panic except for [`Tally::add` and `sum_after`](../rattle/lent/src/cases.rt) in `lent`, which call a callback that may panic | **Proven** by Rattle, about the MIR |
| [`kept`](../rattle/kept), the binding test program for a value that borrows another, never panics | **Proven** by Rattle, about the MIR |
| The C entry points in [`moq_wire_c`](../rattle/moq_wire_c), [`snek_moq_c`](../rattle/snek_moq_c), [`sessions_c`](../rattle/sessions_c), [`slab_c`](../rattle/slab_c) keep the underlying functions’ `requires` and add no panics | **Proven** by Rattle, about the MIR |
| The C entry points in [`boundary_c`](../rattle/boundary_c), [`lent_c`](../rattle/lent_c), [`kept_c`](../rattle/kept_c) keep the underlying functions’ `requires` and add no panics | **Proven** by Rattle, about the MIR assuming the foreign contracts of [boundary_c](../rattle/boundary_c/imports.axioms), [lent_c](../rattle/lent_c/imports.axioms), [kept_c](../rattle/kept_c/imports.axioms) |
| The Python entry points in [`boundary_py`](../rattle/boundary_py), [`moq_wire_py`](../rattle/moq_wire_py), [`snek_moq_py`](../rattle/snek_moq_py), [`slab_py`](../rattle/slab_py), [`waits_py`](../rattle/waits_py) keep the underlying functions’ `requires` and stay in bounds | **Proven** by Rattle, about the MIR assuming the foreign contracts of [boundary_py](../rattle/boundary_py/imports.axioms), [moq_wire_py](../rattle/moq_wire_py/imports.axioms), [snek_moq_py](../rattle/snek_moq_py/imports.axioms), [slab_py](../rattle/slab_py/imports.axioms), [waits_py](../rattle/waits_py/imports.axioms) |
| The Node-API entry points in [`moq_wire_node`](../rattle/moq_wire_node), [`slab_node`](../rattle/slab_node), [`kept_node`](../rattle/kept_node), [`tasks_node`](../rattle/tasks_node), which Node, Bun and Deno call, keep the underlying functions’ `requires`, stay in bounds and never overflow | **Proven** by Rattle, about the MIR assuming the foreign contracts about Node-API, 18 and one more for the last two, of [moq_wire_node](../rattle/moq_wire_node/imports.axioms), [slab_node](../rattle/slab_node/imports.axioms), [kept_node](../rattle/kept_node/imports.axioms), [tasks_node](../rattle/tasks_node/imports.axioms) |
| The hand-written CPython extension [`cpython_cases`](../rattle/cpython_cases) meets its Rattle contracts | **Proven** by Rattle, about the MIR assuming the foreign contracts of [cpython_cases](../rattle/cpython_cases/imports.axioms) |
| The Rattle functions behind JNI in [`slab_kt`](../rattle/slab_kt), [`moq_wire_kt`](../rattle/moq_wire_kt), [`gates_kt`](../rattle/gates_kt) and [`snek_moq_kt`](../rattle/snek_moq_kt) keep the underlying functions’ `requires` and stay in bounds | **Proven** by Rattle about the MIR, assuming the `jni_raw::address` contract in [slab_kt](../rattle/slab_kt/imports.axioms), [moq_wire_kt](../rattle/moq_wire_kt/imports.axioms), [gates_kt](../rattle/gates_kt/imports.axioms), [snek_moq_kt](../rattle/snek_moq_kt/imports.axioms) |
<!-- /proven -->

**Contents:** [Borrowed values](#values-that-borrow-another) · [Packing releases](#packing-a-release) · [Multi-crate libraries](#a-library-of-several-crates) · [Go](#go) · [Swift](../snek-ffi/swift/README.md) · [Python](#python) · [Kotlin/JVM & Android](#kotlinjvm-and-android) · [Node](#node) · [Leaf calls](#leaf-calls)

`snek ffi` writes the C, the C++, the [Go](#go), the [Swift](../snek-ffi/swift/README.md), the [Python](#python), the [Kotlin](#kotlinjvm-and-android) or the [Node](#node) binding of a proven crate from [its package](proving.md#the-package-of-a-crate), with no `rustc`. **What crosses is Rattle too**, a crate of small functions over the proven one and [its runtime](../rattle/ffi_runtime/README.md#who-may-use-a-handle), which Rattle proves too and [LLVM builds](../rattle/c_abi/README.md#a-library-that-c-calls). A pure library contains no Rust. A [driver facade](#foreign-drivers) adds an explicitly declared Rust static library. [One library may hold several crates](#a-library-of-several-crates), as `snek-moq`'s does for C, C++, Go, Python and Kotlin. Browser TypeScript uses [`snek js`](mir2llvm.md#for-the-web). Node's binding [refuses two of `snek-moq`'s functions](#node).

```bash
rattle/snek.sh ffi slab --lang c     # slab.h and snek/std.h in .tmp/ffi/slab, and the functions under them as Rattle in rattle/slab_c
just mir slab_c                      # prove those. Git has the result, so no later step needs Rattle
just c slab_c --target all           # libslab_c.so, .dylib, .dll and .a, for each platform
rattle/snek.sh ffi slab --lang cpp   # the headers of C, slab.hpp and snek/std.hpp
rattle/snek.sh ffi slab --lang go    # the headers of C, and a package for cgo
rattle/snek.sh ffi slab --lang swift # the headers of C, their Clang module and Swift
rattle/snek.sh ffi ffi --lang c      # one library of the crates that ffi/library.toml lists
```

```c
slab_Cache *cache = slab_Cache_new(65536, 64, 1 << 20);
snek_status status; // look at it after each call, before what the call gave
slab_option_TrackId track;
status = slab_Cache_open(cache, &track);
slab_option_GroupId group;
status = slab_Cache_begin(cache, track.value, &group);
status = slab_Cache_push(cache, group.value, slab_Bytes_view(bytes, len)); // borrows C's bytes, which slab copies
slab_Cache_ref lent;
status = slab_Cache_as_ref(cache, &lent); // refused if a call has the value alone
slab_Bytes_ref chunk;
status = slab_Cache_chunk(lent, group.value, 0, &chunk); // a borrow, and no copy
status = slab_Cache_push(other, newest, chunk); // into another cache from where it lies
slab_Bytes *copy;
status = slab_Bytes_clone(chunk, &copy);

slab_hold held = {0};
if (slab_Bytes_ref_hold(chunk, &held) == SNEK_STATUS_OK) { // nothing changes or frees the bytes until the release
	fwrite(slab_hold_ptr(&held), 1, slab_hold_len(&held), out);
	slab_hold_release(&held);
}
```

**Generated FFI crates keep only their manifest, ABI axioms and MIR ledgers in Git**, including `slab_c`, `boundary_py` and `kept_node`. Of `moq_wire`'s, `snek_moq`'s and `sessions_c`, which have over 100,000 lines, it has the same small set of files:

- `generated = { from = "moq_wire", lang = "c" }` in the `snek.toml` says so. To have it for another crate, add that line below the first, delete its `src/` and `proofs/`, and run `snek ffi`.
- `snek prove`, `check`, `status` and `fetch` write the rest to `.tmp/ffi-glue/rattle/CRATE` from the MIR of the crates that it is for, and prove that. An edit there does nothing. Its hashes are in [`mir/sources.sha256`](../rattle/moq_wire_c/mir/sources.sha256) as if it were in rattle/, so once `snek ffi` writes anything else, `snek fetch` and `just ci` fail until `just mir --upload CRATE` proves that. **What is proven is the same**, and that the right files are written is **tested**, by those hashes.
- **Exported types from pinned `[external]` crates** (including transitive external crates re-exported through a directly pinned crate) are resolved from commit-verified cached bytes (`~/.cache/snek/git/COMMIT`), never from unverified disk reads. Crates whose exported FFI surface stays local need no external checkout on MIR-only hosts. Offline commands (`snek ffi`, `snek c`, `snek ffi pack`, `snek upload --check`, `snek list --stale`) never download repositories:
  - When a referenced external commit is missing from the cache, they fail closed with `run \`snek fetch --sources\``.
  - When a cached checkout has been modified or corrupted, they fail closed naming the affected directory (`~/.cache/snek/git/COMMIT`). `snek fetch --sources` alone does not overwrite an existing checkout; recover by removing that directory (`chmod -R u+w ~/.cache/snek/git/COMMIT && rm -r ~/.cache/snek/git/COMMIT`) and then running `snek fetch --sources` (or `snek fetch` for the affected glue crate).
  - `snek fetch` downloads only the commits needed by `generated` glue crates that export external types; `snek fetch --sources` downloads every pinned `[external]` commit up front.
- If the `snek.toml` or the `imports.axioms` would change too, it names the `snek ffi` command that writes them.
- `snek ffi --check --out FOLDER` fails if the MIR that Git has is of something else than it writes. The tests of each language use that.

**What Rattle gives stays Rattle's, in every language**, until the caller converts it:

- **A type with memory is a handle**, `T`, and a borrow of one a `T_ref`, or a `TRef` in Go and Python. A function that takes a `String` moves the caller's, and one that takes a `&str` takes a borrow. So what one call gives goes into the next without a copy.
- **A type of numbers alone is a plain value**, which the language copies as its own.
- **An enum without fields and the tag of one with fields** cross as signed 32-bit integers. C and C++ use an `int32_t` typedef and an anonymous enum for the constants. Use the typedef for storage and output pointers, even with `-fshort-enums`. Go uses a named `int32` and Swift keeps its public enum.
- **Each conversion is a call.** `view` borrows the language's own bytes, text or numbers, and `clone` copies to a value of Rattle's. The documentation of each function says what passing its values copies and allocates.
- **A value that borrows another**, such as `boundary`'s `Reader`, is a handle too, and keeps its lender borrowed until its value is freed or moves into a call. So nothing changes or moves the lender before. What the handle lends in turn is of the lender. [When it ends](#values-that-borrow-another), and what a program can do to the lender before, depends on the language. It needs a `from_parts` and an `into_parts`, named by `parts` in its crate's `snek.toml`, if its fields are private.
- **Fields** are read by getters, where they lie. `from_fields`, `into_fields` and their like for the variants of an enum move and don't copy.
- **`==` and a hash** are there where Rattle derives the `==`, but the hash only if the type has a derived `Hash` too. A type that hides its fields only has them if it is `Copy` and has numbers alone, with no enum such as an `Option`.
- **Two libraries share no type.** Each has its own `Bytes`, and lends another a view, which copies what it keeps. So link all crates that an app uses into [one library](#a-library-of-several-crates).

| Claim | How we know |
|---|---|
| The crate's MIR has what [its section](catalog.md) says | **Proven** by Rattle, for 64 bits. That ends at the MIR: no proof covers what LLVM makes of it, or C, C++ and Go |
| A C function calls the crate's only where its `requires` holds, stays in bounds and never overflows. It panics only if the crate may, as `boundary` does. Else it ends the process where C broke a rule that it can see, such as a null handle | **Proven** by Rattle, about the 64-bit MIR of [each glue crate](../rattle/slab_c). The C, C++, Go, Swift, Kotlin and Node wrappers and handshakes are tested only |
| Who may use a value that has a handle, and how long a borrow stands | **Proven** [of the runtime](../rattle/ffi_runtime/README.md#who-may-use-a-handle), for any number of threads |
| No function leaks what it takes, frees it twice or uses it after | **Checked by Rattle's compiler**, by types that are linear. No theorem states it. `unsafe` could get around it, so [a test](../snek-ffi/tests/committed.rs) looks for it in all that `snek ffi` writes: no body has any |
| Every binding does what Rattle's interpreter does for [random APIs](testing.md#random-apis-through-every-language), and refuses misuses of handles and borrows by name | **Tested** with fixed seeds in `just ci`, and with others by `just fuzz-ffi`. That proves nothing about an API that no seed made |
| Each of the 1,680 C functions of `boundary`, `moq_wire`, `slab` and [a small library written by hand](../rattle/lent) does what Rattle's interpreter does, through LLVM | **Tested** by [`snek-ffi/test.sh`](../snek-ffi/test.sh), with AddressSanitizer in C and in the library: each call that the interpreter recorded. It fails if no test calls a function. The interpreter calls nothing of [`kept`](../rattle/kept), which only tests by hand do, in [Swift](../snek-ffi/swift/kept.swift) and [JavaScript](../snek-ffi/javascript/kept.mjs). That leaves out the `==`, hash and `zeroed` of its `Bytes` |
| Each of the 1,915 C++ functions over them does too, and every value is freed once | **Tested** by the same calls [from C++](../snek-ffi/examples/replay/cpp.rs), also with AddressSanitizer |
| Enum values and tags match Rattle's `#[repr(i32)]` with `-fshort-enums` | **Tested** by compiling the generated headers and replaying [`boundary`'s recorded calls](../rattle/boundary/src/calls.rt) in C11, C23 and C++23 |
| A string, a list, a message and bytes go from one call into another with no copy | **Tested** in [C](../snek-ffi/replay/handles.c), [C++](../snek-ffi/replay/handles.cpp) and [Go](../snek-ffi/go/uses_test.go), by counting copies and allocations |
| A handle that moved, and a borrow whose value was changed, moved or freed since `as_ref` or a function lent it, are refused, and not read | **Tested** there too, also from several threads. That the runtime under them refuses it is **proven** |
| A call never gets a `&mut` of the caller's own bytes that overlap another view of the call, or a `&str` that isn't UTF-8 when it begins, and lends none of the caller's bytes back | **Tested** in [C](../snek-ffi/replay/handles.c), [C++](../snek-ffi/replay/handles.cpp), [Go](../snek-ffi/go/uses_test.go) and [Kotlin](../snek-ffi/kotlin/views.kt), on `lent`'s `exchange`, `copied` and `same`. The glue that checks it has a proof that it stays in bounds, but none that says what it refuses |
| Releasing a hold twice, or one that is all zeros, is refused, and so is holding with one that is in use | **Tested** in C, with AddressSanitizer |
| C++ code that makes a handle of a pointer, a view or a borrow of a temporary, or a copy of a `Bytes_mut` doesn't compile | **Tested** by [`static_assert`](../snek-ffi/replay/handles.cpp) |

**What C has to see to itself**, as nothing checks it:

- Each handle is freed once, also one whose value moved out, which stays as an empty shell. No thread uses a handle while another frees it. A second free, and a use of the handle after one, are only seen with AddressSanitizer. A `T_ref` or `T_mut` may outlive the handle: using it then is refused.
- The words of a `T_ref`, a `T_mut` and a `slab_hold` are the library's. `_snek_opaque` only gives them a size, and C that writes to it, or copies a hold, breaks the library.
- Each hold starts as zeros, `slab_hold held = {0}`, and is released. A handle may be freed during one: nothing new may use its value then, and whatever ends the last use drops it, on its thread: a `slab_hold_release`, a call through a borrow, or the free itself if both happen at once.
- What `slab_hold_ptr` gives is read only until `slab_hold_release`, and written only if a `T_mut` was held.
- What `view` borrows stays there and as it is during each call that gets it, on every thread.

**What C has of a borrow**: `T_ref_is_some`, and for a list or text `T_ref_len`. There is no pointer to read, as nothing could check when. Text, bytes and lists of numbers are read through `T_ref_hold`, or `slab_Bytes_mut_hold` to write, which allocate nothing. A call that would change what is held gets `SNEK_STATUS_BORROWED` meanwhile. The items of other lists lie as only Rattle knows, so functions such as `Vec_T_get` lend those.

**`T_as_ref` can fail**, with `SNEK_STATUS_MOVED` or `SNEK_STATUS_EXCLUSIVE`, and then writes no borrow. So look at the status before the next call wherever that may happen: one that gets a borrow of all zeros ends the process, as for a null handle. If the value borrows another, as a `Reader` does, `as_ref` succeeds even when it moved or its lender is gone, and the call that uses the borrow says so.

**Views of the caller's own memory** are checked by each call that gets them:

- A `&mut [u8]` that overlaps another `&mut [u8]` of the call is refused with `SNEK_STATUS_EXCLUSIVE`, and one that overlaps a `&[T]` or a `&str` with `SNEK_STATUS_BORROWED`. What only touches or is empty is fine.
- Text is checked to be UTF-8 again, as the bytes may have changed since `String_view`. Else it is `SNEK_STATUS_OUTLIVED`.
- A function that would lend such memory back is refused with `SNEK_STATUS_OUTLIVED`, as nothing could check that borrow later. `clone` the view first, and lend from that.

**Any thread may use a handle**, and many at once may read one. If its type isn't `Sync`, only one call at a time may use it, and another fails with a status, also one within the first. Each call then ends what the value lent before, also one that changes nothing. The header says so at each such type.

Checked C calls return `[[nodiscard]] snek_status` directly and write each value result through a null-checked output pointer: for a null one, or a null hold to fill, the status is `SNEK_STATUS_NULL_OUT`, and nothing ran. `SNEK_STATUS_OK` is zero. Only `slab_hold_release` gives a status that may be ignored, as a second release does nothing. The old `{lib}_status_holder` entry point is removed. A generated header references a versioned ABI witness, so a header/library mismatch fails at link time. C++ checks the contract once per process. Kotlin checks it while loading JNI, and Node checks both the contract and exact native export table before binding. A value that no type has ends the process, such as an enum whose number no variant has or a null required handle.

**C++ is a header over C's**, for C++23 with exceptions:

```cpp
slab::Cache cache = slab::Cache::new_(65536, 64, 1 << 20);
slab_TrackId track = cache.open().value;
slab_GroupId group = cache.begin(track).value;
cache.push(group, slab::Bytes::view(bytes));
slab::Bytes_ref chunk = cache.as_ref().chunk(group, 0).value(); // a borrow, and no copy
other.push(newest, chunk); // into another cache from where it lies
slab::Bytes copy = chunk.clone();
chunk.with_bytes([&](std::span<const uint8_t> it) { out.write(it); }); // where they lie, held until it returns
const auto held = chunk.hold(); // or until the guard goes: held.span()
```

- A handle is a class that moves, never copies, and frees itself. A `T &&` parameter takes the value out of one. Plain values are C's own structs.
- What Rust's borrow checker would refuse throws a `snek::error`, and takes nothing from the caller.
- The methods that only borrow a value are those of its `T_ref`, and the others are the class's.
- **A `T_ref` has `size()` and no pointer.** `hold()` gives a `snek::hold_guard`, which never copies or moves, and `with_bytes` calls a function with the `std::span`. A span that is kept for longer isn't checked. A `T_ref` that outlives its value is: each use throws.
- **Mistakes that don't compile:** a handle made of a raw pointer, `as_ref()` or `as_mut()` of a temporary, `view` of a temporary string or container, and a copy of a `Bytes_mut`, which only moves. Clang also warns of an `as_ref()` that outlives its value.
- **A callback may throw.** The library then finishes its call without calling it again, and the caller gets a `snek::error` with `SNEK_STATUS_CALLBACK`, or with the status of the `snek::error` that was thrown. The exception itself doesn't come through. Until the library is done, each further call of the callback gets `false`, zeros, nothing or an enum's first variant without running it, so a function that waits for its callback to say `true` never returns. So does a callback that returns a handle that moved or is still lent. Unlike other errors, the call ran by then, and what it took is gone.

[All that `boundary` gives C++](../snek-ffi/surface/boundary.hpp) is there for a review to read.

**What it refuses, by name**, and the whole crate with it:

- a type that isn't `Send`
- an opaque `Copy` struct that needs more than 8 bytes of alignment by value in C, C++, Go or Swift. Remove `Copy` or wrap the value behind a handle. Python and Node call Rattle directly, so they can still use [`waits::Ticket`](../rattle/waits/src/gate.rt)
- a result that borrows from more than one value, from one that the call takes, or from a plain one
- a result that borrows what borrows itself or isn't `Sync`, and a `&mut` in a result of anything but bytes
- a type that keeps a borrow, inside another type, optional, or of what it got as a `&mut`. Its fields may have one slice that it borrows
- a call that changes two such values, or changes one and gives a borrow or another such value
- a callback that takes or gives a borrow, and an optional callback
- an optional `&mut`, an optional borrow of a plain value or of what isn't `Sync`, and one in a field
- a `&Vec<T>` or a `&String`, where a `&[T]` or a `&str` is fine
- an `Option` in an `Option`, or a `Result` in another type, if it has memory
- a struct without fields, an array without items, and two names that are the same in C
- a `NonZero` and a `Range`, and a reference to a number or an array, which [only rustc checks](mir2rs.md#numbers-and-arrays-by-reference). A struct whose fields are all `pub` and that has one is refused too, so make a field private, which hides them all
- a `#[non_exhaustive]` type whose fields or variants a foreign binding would expose. An opaque handle can carry the attribute.

Three crates never crossed, as each exports one of those shapes: `fir`, `kodecs_h264` and `moq_json`. `boundary` has more shapes than any other crate, to test `mir2rs`. [Twenty-six of its exports](../snek-ffi/replay/refused.rs) are refused, [each by its reason](../snek-ffi/tests/committed.rs). The tests here replay the rest.

The binding surface leaves out futures, callback traits and constants because no proven crate exports any.

**A call can also run elsewhere, and be cancelled**, in C, C++, [Python](#asynchronous-calls-in-python), [Go](#calls-with-a-context) and [Swift](../snek-ffi/swift/README.md#asynchronous-calls), as [a `suspend` function of Kotlin's](#kotlinjvm-and-android) and as [a promise of Node's](#node). `async-functions` below `[ffi]` in a crate's `snek.toml` names free functions, and each gets an `_async` form beside its own. In C:

```c
static void routed(void *user_data, bool cancelled, lent_Vec_Mark *error, lent_Vec_Mark *value); // owns both, and at most one is there

lent_set_dispatcher(dispatch, queue); // once. It gets each lent_work, which any thread runs once with lent_work_run
status = lent_routed_async(marks, true, routed, user_data, &task);
lent_task_cancel(task); // asks. If the result was there first, the callback gets it
lent_task_free(task);   // doesn't cancel. The callback still runs
lent_shutdown();        // waits for all dispatched work, so something else has to run it
```

- **The callback runs exactly once**, on the thread that runs the work, and maybe before the call returns. A cancelled call drops its result or its error first, and gives neither.
- **A call that takes a handle returns a status**, as any checked call does, and gives the task through its last parameter. C++ returns the task, or throws. If a handle or a null output is refused, nothing started: the callback never runs, no task is written, and `user_data` stays the caller's. A call that takes no handle returns the task itself.
- **`_shutdown` ends admission for good**, so a later call runs its callback before it returns, as cancelled. It waits until each dispatch and callback returned, so call it before the host's runtime goes away, and never from a callback. `_started` reads one atomic and no lock, so a child may call it after `fork`.
- **Every language refuses, by name:** a method, an argument or a result that borrows, a result that is neither plain nor one handle, a function that isn't `#[total]`, and one of a crate that `may-panic`.
- **What is proven** is [the task's state machine](../rattle/ffi_runtime/README.md#tasks), about its MIR for 64 bits. The headers, what LLVM makes of the library, and the races of cancelling and shutting down are **tested** with AddressSanitizer by [`snek-ffi/test.sh`](../snek-ffi/test.sh) and ThreadSanitizer by [`snek-ffi/async.sh`](../snek-ffi/async.sh). The second only sees the C, C++ and Go around the library.

**A change that breaks callers is refused.** `snek ffi --lock` writes what a crate exports to its `api.json`, as for [`moq_wire`](../rattle/moq_wire/api.json), [`slab`](../rattle/slab/api.json) and [`ffi`'s library](../ffi/api.json). Each later run compares what the languages that it is for get with that:

- **C, C++, Go and Swift** by C's declarations, the types that are the same in C, such as `Cache` and `Option<Cache>`, and which handles many threads may read at once.
- **Python and Kotlin** by the items of their own binding, so an export in `refused` or `refused-by-python` is gone. The names of parameters count, as a call can say them. So do the [two facts of a leaf call](#leaf-calls), and the pair that Kotlin polls. The file has only what isn't as in C.
- **Node and the web package** by their TypeScript declarations, with what those leave out: what Rust calls each number, array and lent region, as a `u8` refuses what a `u32` takes and both are a `number`, and whether a call reads, changes or takes a handle. Which crates never panic counts too.

A language that has no binding for the crate is there with the reason, and losing one is a break. A lock that doesn't say what a language had counts as a break too. `--breaking` lets a change through, and `just ci` fails if the file isn't of the MIR. For `boundary`, whose examples may change, [its C surface](../snek-ffi/surface/boundary.h) is there for a review to read.

**What it costs:** a handle for each value with memory, and one lock that a use of it takes twice, to begin and to end. A call that only reads a handle's own value, or lends from it, takes [the lane past the lock](../rattle/ffi_runtime/README.md#who-may-use-a-handle) instead, unless something else had the value alone since the last one. A read through a borrow that a call lent, bytes or text as an argument, a `&mut`, and a call that lends from one handle while it uses another still take it twice. Functions of plain numbers pay nothing (0.4 ns / 9 instructions).

Library sizes and `-O3` build times (Core Ultra 7 270K, fat LTO for the earlier Rust comparison):

| | Earlier Rust | In Rattle |
|---|---:|---:|
| `ffi`'s `.so`, in bytes | 1,943,824 | 1,128,096 |
| The `.so` of `moq_session` and `moq_ietf_session` | 1,760,224 | 1,432,616 |
| CPU time to build `ffi`'s | 16.2 s | 14.1 s |
| The same of the sessions' | 23.4 s | 20.8 s |

Current C call costs (`swole`):

| From C, in ns and instructions | Baseline | Now |
|---|---:|---:|
| Read a field of a value *(Xeon 6973P-C, min of 8; before vs. with read lane)* | 42 / 240 | **15 / 121** |
| Hold borrowed bytes, and release them *(Xeon 6973P-C, min of 8; heap vs. stack hold)* | 42 / 323, 1 alloc | **44 / 249, 0 allocs** |
| Borrow the bytes of a value *(Ryzen 9 9950X, median of 7; read-only lane vs. lending in lane)* | 33.4 / 256 | **15.4 / 87** |
| Call a method that lends its bytes *(Ryzen 9 9950X, median of 7; read-only lane vs. lending in lane)* | 38.0 / 253 | **15.8 / 87** |
| Make a handle, and free it *(Ryzen 9 9950X, median of 7; before vs. with node recycling)* | 52.5 / 477 | **24.8 / 347** |

These are from before a freed node gave its memory back, which [added 60 to 130 instructions](../rattle/ffi_runtime/README.md#who-may-use-a-handle) to each that takes a lock.

**To prove `moq_wire_c`**, the 1,143 functions that `moq_wire` makes, takes 13.4 s of CPU time for the theorem and 4.0 s for the MIR.

Both C and C++ copy a payload once for a push, a copied frame and a datagram read, twice for one written, and never for a borrow or a `GROUP`.

## Values that borrow another

A `Reader<'a>` that a `Page` lends is a handle with a use of the page, and **each language has the same rules for as long as that use goes on**:

- **Nothing changes, moves or takes the lender.** Such a call is refused, and does nothing. Any number of values may borrow of one lender, and each that ends leaves the others.
- **The use ends with the value**: once it is freed or disposed of, or moves into a call. Then the lender is as free as before.
- **What the value lends in turn is the lender's**, such as the bytes that `Reader::rest` gives. They stay as they are without the reader, but are a plain borrow: they keep nobody from changing the lender, and each use after that is refused.
- **No borrow reads memory that is gone.** If the lender goes first all the same, its value is parked until the last use ends, and each new use of the borrow is refused as `Outlived`.

Only what a program can do to a lender by hand differs:

| | JavaScript | Python | Swift | C, C++ and Go |
|---|---|---|---|---|
| End the lender while something borrows it | `[Symbol.dispose]()` throws a `TypeError`, and the lender stays as it was | Raises `BorrowError` | No such call | Works. Calls that would read the borrow then fail with `Outlived` |
| Lose the last reference to the lender | It stays until all that borrows of it is gone | The same | The same | In Go the same. C and C++ have only handles, which the program frees |

**In JavaScript, `[Symbol.dispose]()` decides, and never the garbage collector**, whichever engine it is:

- **A lender with a borrower throws**, each time, and the lender and its borrowers go on. Dispose of the borrowers first, which the reverse order of `using` does. A reader that is only unreachable still borrows until the engine collects it, so a program that goes on with the page disposes of the reader.
- **A second call does nothing.** Any other use of a value that was disposed of or moved throws a `TypeError`.
- **A borrower keeps its lender's handle**, and what it lends keeps both. So references may go in any order, and nothing is dropped too early or leaks.
- **Whoever calls the native functions without the API** has no such reference. If the engine collects the lender then, its borrowers are refused with a `TypeError` that says that the borrow expired, and disposing of the last one frees what the lender left.

The runtime's part is **proven**: [who has the value and its lender](../rattle/ffi_runtime/README.md#who-may-use-a-handle), and that a value which a call uses isn't disposed of. What the engines, `native.mjs` and the compiled addon do is only **tested**, [in detail](#node).

## Foreign drivers

Use a [facade like courier](../rattle/courier/README.md) to keep an OS resource behind a linear Rattle handle. Its [manifest](../rattle/courier/snek.toml) supplies the public methods in `[ffi].exports`, repository-relative Cargo manifests in `[c].drivers`, opaque handle types in `[c].opaque` and Rust C ABI symbols in `[c.imports]`. Only the facade and generated glue 64-bit MIR are proven, conditional on the [driver and binding contracts](../rattle/courier/README.md). The driver, its thread and the linked code are tested only. [Linux and ARM64 macOS consumers](../snek-ffi/drivers/test.sh) link the packed C archive and compare its output with Node. A [separate quest](../quest/m18/ffi-foreign-drivers.md) tracks the remaining Apple, Windows and Android SDK checks.

Without drivers the same LLVM tools can link all targets on one host without an SDK. With drivers, install the Rust target and its SDK for each requested `--target`. Cargo builds each locked static library in release mode. Linux uses Clang with a target sysroot, Android the NDK's API 26 Clang, Apple the corresponding Xcode SDK through `xcrun`, and Windows `lld-link` with the MSVC and Windows SDK libraries on `LIB`. Linux, Android and Windows honor Cargo's `CARGO_TARGET_<TRIPLE>_LINKER`. Windows also needs rustc's bitcode to match the LLVM tools. Each archive hides the driver definitions, and the shared library's actual exports must match the generated list. Static consumers inherit the SDK libraries Cargo reports. For reproducible releases use identical Rust toolchains, SDKs and Cargo home paths, since dependencies can include paths in panic messages. Linux Python wheel tags account for the versions of glibc the resulting extension imports.

### Native dependencies of a driver

For private native code, have the driver's Cargo build script emit `cargo::rustc-link-search=native=DIR` and `cargo::rustc-link-lib=static=NAME`. Keep rustc's default `+bundle` behavior so the archive travels inside the driver's `staticlib`. A static client can then link from a different checkout without access to `DIR`.

For external SDK libraries, including `dylib=NAME` or an explicitly unbundled archive, install the SDK for both the build and the consumer. Cargo's search paths apply on the build host. Static packages record the library and framework names in order. The consumer supplies its own SDK paths, for example `LIBRARY_PATH=/opt/sdk/lib` for GCC, `LIB` for MSVC or `CGO_LDFLAGS=-L/opt/sdk/lib` for Go. Shared dependencies must also be discoverable by the runtime loader. The package never ships absolute build-host search paths or redistributes installed SDKs.

`snek ffi pack` builds every target itself and can't merge packages from several hosts. A driver release for all targets therefore needs one Mac with the Apple, Android, Windows and Linux SDKs. An AAR with a driver needs Android API 26, and one without needs API 24.

## Packing a release

`snek ffi pack CRATE` writes the packages of the seven native languages from the MIR of one clean checkout and publishes nothing. The Rust executable packs them directly in any repository with a root `snek.toml`, committed MIR for the crate and its glue, and a package `Cargo.toml` beside the crate or under `generated/NAME`. An omitted `[rattle]` uses the pin bundled with `snek`. Even packing Python distributions requires no Python interpreter, Nix flake or repository scripts.

```bash
snek ffi pack slab                                    # all seven, for every target, in .tmp/ffi-pack/slab/VERSION
snek ffi pack slab --lang python,go --target mac-arm64 # while developing. Each package says which targets it has
snek ffi pack slab --lang web                         # the npm package of what `snek js` writes (`-O3` default)
snek ffi pack slab --lang web --size                  # opt-in `-Oz` web package (`--size` is web-only)
snek ffi pack slab --lang kotlin --maven-group dev.moq # override the Maven group
just ffi-release slab                                  # pack it in two new checkouts, and compare the bytes
just ffi-release-consume                               # install those of `moq_wire`, and make the recorded calls
```

Put Git on `PATH`. `snek` gets [LLVM 23 and Binaryen 133](proving.md#llvm-and-binaryen) if `PATH` lacks a program that these targets need. All builds use `clang` (or `MIR2LLVM_CLANG`), `opt`, `llvm-link` and `llc`. Native builds also use `llvm-ar`, `llvm-nm` and the target linker (`ld.lld`, `ld64.lld` or `lld-link`). Windows also needs `llvm-dlltool`, and `llvm-readobj` to check what each DLL exports, for every language that ships one. [Drivers](#foreign-drivers) also need `llvm-objcopy`, except on Windows, and `llvm-readobj` for Linux wheels, besides the SDK and Cargo, which `snek` never gets. Web builds use `wasm-ld` and Binaryen 133's `wasm-opt`.

For Kotlin, provide a JDK (`javac`, `jar`) and `kotlinc`. The packer looks for `kotlin-stdlib.jar` in the compiler installation's `lib/`, or takes its path from `KOTLIN_STDLIB`. A library with a poll pair also needs `kotlinx-coroutines-core-jvm.jar`, from there or from `COROUTINES`. The JAR's POM uses Maven group `ai.kixel` by default. Set `maven_group = "dev.moq"` in `[release.ffi.NAME]` in the root `snek.toml` to change it for one library. The command-line option takes precedence.

| Language | Package | Targets |
|---|---|---|
| Python | `cp311-abi3` and `cp315-abi3t` wheels, and an sdist that has their libraries. Hyphens in Cargo versions would split the wheel filename into extra fields and are refused | Linux, macOS and Windows |
| Swift | One zip: a SwiftPM package around a static XCFramework | macOS, iOS and its simulator on ARM64 |
| Kotlin and Java | A JAR that loads its own library, and an AAR | Linux, macOS and Windows, and Android |
| C and C++ | An archive each, with files for CMake and `pkg-config` | All ten of `snek c` |
| Go | A module that links the static library in it | Linux, macOS and Windows |
| Node | The npm package `NAME` | Linux, macOS and Android. Windows needs a list of Node-API's exports, which `snek c` doesn't write |
| The web, by `--lang web` | The npm package `NAME-web`, of what `snek js` writes (`-O3` default; add `--size` for `-Oz`, web-only) | Any with WebAssembly |

- **What each says of itself:** a `snek-ffi.json` has the version, the commit, the hash of each crate's MIR, the foreign contracts that its proof assumes, the commit of Rattle that proved it, the targets, and the hash of each file.
- **What it refuses:** a checkout with changes, a crate without committed MIR, bindings of other MIR, and a library that isn't the one it built of this commit and MIR. For C, C++, Go and Swift, it also refuses a library that lacks a function of the header.
- **A break needs an incompatible version.** It compares what each packed language gets, web included, with the `api.json` of the last release: the highest `NAME-ffi-vVERSION` tag below this commit, or `--baseline COMMIT`. Without either, there is nothing to break. If that release has no `api.json`, or one that doesn't say what a packed language had, it counts as a break.
- **The license and the repository** in the metadata for npm, PyPI and Maven are those of the crate's `Cargo.toml`, or else of its workspace. Without them it packs nothing.
- **CMake** gets an error for a system or a processor that the package has no library for, and never another's. A build for iOS gets iOS's, or its simulator's by `CMAKE_OSX_SYSROOT`.
- **Go 1.24** is the oldest that takes the module, as its cgo is the first with `noescape` and `nocallback`.
- **The web's package of [several crates](#a-library-of-several-crates)** exports what `library.toml` picks of each, as `snek js FOLDER` does.
- **A pack that fails** leaves the output folder as it was.
- **Any host packs all of a library without [drivers](#foreign-drivers)**, also the XCFramework, as no step needs Xcode.

| Claim | How we know |
|---|---|
| The crate's MIR and that of its glue have what [their sections](catalog.md) say | **Proven** by Rattle. No proof covers what LLVM makes of it, the bindings in each language, or anything of a package |
| Two checkouts of one commit, at different paths, give the same bytes | **Tested** by [`reproduce.sh`](../ffi/release/reproduce.sh), for all packages of `slab` and every target. Both checkouts are on one host. That an ARM64 Mac and x86-64 Linux give the same bytes of all of `slab`'s was **tested once**, on 2026-12-27, before the web's came from `mir2llvm` |
| Each package works with nothing of this checkout | **Tested** by [`consume.sh`](../ffi/release/consume.sh): it installs those of `moq_wire`, and makes the calls that Rattle's interpreter recorded, from C, C++, Go, Python 3.11, 3.15 and 3.15 without a GIL, the sdist, Kotlin on HotSpot, Node, Bun and the web's in Node. Only for the host's own system, and Swift's only on a Mac |
| CMake picks the library of each system | **Tested** by `consume.sh`, which sets the variables that a toolchain of that system would, and links only the host's. With Xcode, a C program over the packed `slab` **linked once**, on 2026-12-28, for macOS on both processors, iOS and its simulator. The iOS ones did not run |
| The iOS and Windows libraries, and the AAR, work once installed | Not tested |
| It refuses a stale library, a missing symbol and a timestamp in an archive, and its metadata has the license and the repository | **Tested** alongside the version of a break by [the Rust packaging tests](../snek/src/ffi/pack/test.rs). [The standalone test](../snek/tests/standalone.sh) packs C, Python and web packages with only Git and the compiler tools on `PATH`. Nothing was uploaded to a registry |

## A library of several crates

A `library.toml` lists proven crates and what the library exports of each. [`ffi`'s](../ffi/library.toml) has `moq_wire`, `slab`, `moq_auth` and `moq_mux_core`:

```toml
name = "snek_moq"

[[crates]]
crate = "slab"
module = "slab"               # the crate's name, without this
exports = ["slab::cache::*"]  # all of `[rs] exports` but the `interpreted` ones, without this
```

`rattle/snek.sh ffi ffi --lang c,cpp,go` writes its headers, its Go and one crate, [`snek_moq_c`](../rattle/snek_moq_c), and `just c snek_moq_c` builds the shared and the static library. What one crate gives goes into another's function as it is:

```c
status = snek_moq_mux_to_length_prefixed(unit, &payload, &nal_error, &matched);
status = snek_moq_wire_Datagram_from_fields(3, none, 4, payload, &datagram); // moves mux's bytes into wire's message
status = snek_moq_Bytes_as_ref(bytes, &chunk);
status = snek_moq_slab_Cache_push(cache, group, chunk); // slab copies what wire wrote, once
status = snek_moq_slab_Cache_as_ref(cache, &lent);
status = snek_moq_slab_Cache_chunk(lent, group, 0, &chunk);
status = snek_moq_wire_read(version, kind, chunk, &read, &read_error, &matched); // wire reads it where slab has it
```

- **A name has the library and the module in front**: `snek_moq_slab_Cache` in C, `snek_moq::slab_Cache` in C++ and `snekmoq.SlabCache` in Go. What has no name in Rattle, such as `snek_moq_Bytes`, is the library's, and all crates share it.
- **JavaScript has each crate below its own name**, `api.moq_wire` and not `api.wire`, in Node's package and in the web's.
- **One program.** `snek ffi` [joins](../rattle-ir/src/join.rs) the crates' interfaces, and refuses two that differ under one path, as if two versions of a crate were proven. The crate that it writes uses all of the listed ones, so Rattle proves them together, and what two of them use is there once.
- **A type belongs to the crate that declares it.** `moq_session` and `moq_ietf_session` both name streams by `session_edge::Stream`. If a library lists all three, `session_edge` has it, and a stream of one session goes into a function of the other. `session_edge` needs no proof of its own for that.
- **Refused, by name:**
  - a type that two modules would each define. The error says which crate to list, whose module then has it
  - two items with one name in one module
  - an export that the crate doesn't have, and a pattern without any
  - a crate with a [stand-in](mir2rs.md#stand-ins) or a `#[global_allocator]` of its own

| Claim | How we know |
|---|---|
| Each of the four crates' MIR has what its section says | **Proven** by Rattle, and so are the library's C functions over them, as [those of one crate](#language-bindings) |
| Each of the 1,007 C, 1,054 C++ and 916 Go functions of `ffi`'s does what Rattle's interpreter does | **Tested** by [`snek-ffi/libraries.sh`](../snek-ffi/libraries.sh), with AddressSanitizer, on the 409 calls that the interpreter recorded of them. [Tests by hand](../ffi/test.c) write and read a message of four kinds. It fails if no test calls a function |
| Bytes of `moq_mux_core` move into a message of `moq_wire` and stay where they are. `slab` copies what `moq_wire` wrote only into its slab, and `moq_wire` reads it there | **Tested** there in C, C++ and Go, by the address, and in C and C++ by counting allocations |
| A stream of `moq_session` is one of `moq_ietf_session` too | **Tested** in [C](../snek-ffi/replay/sessions/test.c) and [C++](../snek-ffi/replay/sessions/test.cpp). These are the only two crates whose exports share a type |

The 33,480 calls that TypeScript and Python make no longer go through C. They vary what the crates compute, which is the same MIR, and not how a value crosses. A few errors are in no recorded call, so nothing checks their numbers in C but [the shared generator's tests](../snek-ffi/test.sh).

**How large it is** is [above](#language-bindings). Most of it is a C function for each getter, constructor, comparison, hash and text for debugging of each type, and an app that links the static library only gets those that it calls. This native FFI has no WebAssembly package. Browser packages use `mir2llvm` directly.

## Go

`snek ffi --lang go` writes a package over that C, for [cgo](https://pkg.go.dev/cmd/cgo): `go/slab/` with the headers it needs. The caller builds the library, and names it in `CGO_LDFLAGS`.

```go
cache := slab.NewCache(65536, 64, 1<<20)
defer cache.Free()
track, err := cache.Open() // an Option[TrackId], a plain value
group, err := cache.Begin(track.Value)
kept, err := cache.Push(group.Value, slab.Bytes_View(payload)) // borrows Go's bytes, which slab copies

lent, err := cache.AsRef()
chunk, err := lent.Chunk(group.Value, 0) // an Option[BytesRef]: a borrow, and no copy
n, err := chunk.Value.CopyInto(buffer) // allocates nothing
first, err := chunk.Value.At(0) // one of them
kept, err = other.Push(newest.Value, chunk.Value) // into another cache from there
bytes, err := chunk.Value.Copy() // Go's own

read, err := moqwire.Read_(moqwire.Version_Lite07, moqwire.Kind_Group, moqwire.Bytes_View(wire)) // a Result
parts, err := read.Value.IntoFields() // moves the message out
sent, err := moqwire.Write(moqwire.Version_Lite07, parts.V0) // and into the next call
```

- **A `*T` owns a value.** `Free` ends it, or else the garbage collector does, which may take minutes. `Free` may be called again, and one during a call returns at once: the last user frees the value.
- **A `TRef` is a borrow**, which needs no `Free`, and keeps its lender from the garbage collector. It blocks nothing: a call that changes the lender ends it, and each later use returns `ErrOutlived`. Such a call only returns `ErrBorrowed` during a `Copy`, or while a `*T` that borrows the lender lives. `Free` that one or move it into a call, and don't leave it to the garbage collector.
- **An `error` is only a call that Rattle's borrow checker would refuse**, and which did nothing: `ErrFreed`, `ErrExclusive`, `ErrBorrowed` or `ErrOutlived`. It never waits. What the crate itself returns as an error is in the `Result[T, E]`, a value.
- **Only copies come out.** `Copy` makes a value of Go's own of text, bytes and lists of numbers. `CopyInto` fills as much of a slice as there is and allocates nothing, and `At` copies one item, and panics out of range as a slice does. `CopyFrom` writes over the first bytes of a `BytesMut`. None gives a slice of the library's memory, since Go can't keep a caller from writing to one or keeping it.
- **`Bytes_View` borrows Go's own memory**, and only a call that gets it looks there. [Each call checks](#language-bindings) that no `&mut` overlaps another view. Go can't check that no other goroutine writes there meanwhile.
- **Go's `==`** only compiles where it is Rattle's too. Others, such as the ids of `slab`, have `Equal`, and `Hash` if the crate derives that, and can't be the key of a `map`.
- **Left out**, and refused by name: callbacks, and what every language refuses. So `fanout` and `wait` don't cross.

### Calls with a context

Each of a crate's [`async-functions`](#language-bindings) also has a form with `Context` at the end of its name, which runs on another goroutine:

```go
got, err := lent.RoutedContext(ctx, marks, true) // the Result of Routed, or ctx.Err()
lent.Close() // ends all such calls for good, and waits until the library is done with them
```

- **The context wins.** Once it is done, the call returns `context.Canceled` or `context.DeadlineExceeded` at once. If a result or an error of the crate came first, that is freed. The library skips work that hasn't begun, and finishes what has.
- **After `Close`, or if that comes while it waits, a call returns `ErrClosed`** and never panics. Other calls, and the values that the library gave, still work. A `Free` that races with a call returns `ErrFreed` from that, as anywhere.
- **What the call took is gone** if it returns `ErrClosed` or the context's error once it began. It isn't if either came before. `Free` is right in both cases.
- **The package installs the library's dispatcher** at the first such call, so nothing else in the process may. At most `GOMAXPROCS` calls run at once, as none ever waits.

[The tests](../snek-ffi/go/tasks/tasks_test.go) race calls with their cancellation, `Free` and `Close`, under AddressSanitizer with its leak check, and under Go's race detector by [`async.sh`](../snek-ffi/async.sh). Like all of the Go, this is only **tested**. What is proven is [the task's state machine](../rattle/ffi_runtime/README.md#tasks) below it.

### What is tested

**None of the Go is proven**, only [the C functions that it calls](#language-bindings). [The tests](../snek-ffi/go) are part of [`snek-ffi/test.sh`](../snek-ffi/test.sh), with AddressSanitizer and Go's own check of pointers:

- Go makes each call that Rattle's interpreter recorded of `boundary`, `moq_wire` and `slab`, and gets the same, through 1,524 functions. One that no test calls fails them.
- [Others](../snek-ffi/go/uses_test.go) use values and borrows after and while another goroutine frees them, take them twice, overlap them, move the stack that they view, and leave them to the garbage collector.
- [One](../snek-ffi/go/cut_test.go) has [a library written by hand](../snek-ffi/cut/cut.c) cut a borrow of nothing from the end of Go's own bytes, as no proven crate has such a function yet. Go gets the address of a constant for it, as its garbage collector stops the program for one behind the bytes.
- On a Mac, where Go has no AddressSanitizer, they run without it. So nothing there finds a leak or a use after free.

**A message costs more than a borrow**, as each message is a handle: about 190 ns with its memory in Go, the finalizer that ends it if nobody does, and the call that frees it. The CPU time of the whole process for each call and the `Free` of what it returned, with a payload of 1,200 bytes, by [the benchmark](../snek-ffi/go/bench_test.go) in the words of each, with C's functions in Rattle and, before that, in Rust:

| | In Rattle | In Rust |
|---|---:|---:|
| Call a function of numbers | 25 ns | 26 ns |
| Call a method | 69 ns | 48 ns |
| Borrow a chunk of `slab`, and look at it | 176 ns | 140 ns |
| Look at it again | 77 ns | 64 ns |
| Borrow one, and copy it | 287 ns | 265 ns |
| Get a plain value | 113 ns | 87 ns |
| Make a handle, and free it | 191 ns | 152 ns |
| Make one, and leave it to the garbage collector | 291 ns | 238 ns |
| Read a `GROUP`, and look at it | 363 ns | 310 ns |
| Write one, and look at it | 623 ns | 495 ns |
| Read one, and write it | 890 ns | 704 ns |
| Read a datagram, and look at it | 554 ns | 470 ns |
| Write one, and look at it | 1,171 ns | 897 ns |
| Read one, and write it again | 956 ns | 763 ns |

The first is the median of five rounds. The others are of nine earlier ones on the same shared Core Ultra 7 270K, when C's functions were Rust.

## Python

`--lang python` writes a CPython extension as Rattle, whose functions CPython calls with no C ABI of ours between, and the package around it with its types. One build works on every CPython from 3.11 on, and another, by `--python abi3t`, from 3.15 on also without a GIL. For Windows it is a `.pyd`, which any host makes: `snek c slab_py --python abi3 --target windows-x64`. That takes CPython's names from `python3.dll`, and an `abi3t` one from `python3t.dll`, so it isn't bound to one version there either.

```bash
rattle/snek.sh ffi slab --lang python             # the package and the Rattle extension
just mir slab_py                                   # prove it. Git has the result, so no later step needs Rattle
rattle/snek.sh c slab_py --python abi3 --out LIBRARY
cp LIBRARY/libslab_py.so .tmp/ffi/slab/python/slab/_native.abi3.so # .dylib on a Mac, and slab_py.pyd to _native.pyd for Windows
```

```python
cache = slab.Cache.new(65536, 64, 1 << 20)
group = cache.begin(cache.open())
cache.push(group, slab.Bytes.view(b"frame"))  # borrows Python's bytes, which slab copies
chunk = cache.chunk(group, 0)  # a slab.BytesRef: a borrow, and no copy
other.push(newest, chunk)  # into another cache from where it lies
cache.push(group, slab.Bytes.view(b"next"))  # ends the borrow: each later use of `chunk` raises BorrowError
```

| Claim | How we know |
|---|---|
| The crate's MIR has what [its section](catalog.md) says | **Proven** by Rattle |
| A function that CPython calls uses the crate's only where its `requires` holds, stays in bounds and never overflows | **Proven** by Rattle about the MIR of [each crate that `snek ffi` writes](../rattle/slab_py), if [these 66 contracts](../rattle/slab_py/imports.axioms) hold. Rattle also proves that the generated glue never panics, but for the functions that call a crate which declares `may-panic`, as [boundary](../rattle/boundary/snek.toml) does. No contract says what a function gives back |
| Who may use a value, and how long a borrow stands | **Proven** [of the runtime](../rattle/ffi_runtime/README.md#who-may-use-a-handle), for any number of threads |
| A `Reader` or `Slip` keeps its lender in use across shared calls, moves and clones | **Proven** in [the runtime's MIR](../rattle/ffi_runtime/src/retained.rt) and [the glue's](../rattle/cpython_glue/src/kept.rt), under the same foreign contracts. Each instance owns a reading. Its shared-call count equals the number of outstanding linear pieces of its own lifetime. A move or exclusive call requires a zero count. A clone acquires a separate use of the same runtime lender, including its epoch. For foreign views, the lifetime of the backing object depends on CPython reference counting. |
| CPython keeps those 66: 39 are of functions of its stable ABI, and 27 of small ones that [`mir2llvm` writes](../mir2llvm/src/python.rs) for what a macro, a table or an `unsigned long` of CPython's has | Assumed, from its documentation. [Calls of each shape](../rattle/cpython_cases) are **tested**, and `clang` compares each signature with this host's `Python.h` |
| Each call of those 27 has the ABI of its definition on every target, and the extension links there | **Tested** by `just llvm c`, for `abi3` and `abi3t`. LLVM itself accepts two that differ |
| An extension runs on Windows | **Tested** by hand on x86-64: the recorded calls of all four libraries, and [`test.py`](../snek-ffi/python/test.py) but for what counts allocations. `abi3` ran on CPython 3.13, and `abi3t` on 3.15 with a GIL and without. ARM64 is only linked |
| No reference to an object is lost or given back twice | **Checked by Rattle's compiler**, as [such a reference is linear](../rattle/cpython_bytes/README.md#cpythons-rules-as-types). No theorem states it. No function that `snek ffi` writes has an `unsafe`, which [a test](../snek-ffi/tests/committed.rs) looks for |
| Each function of `moq_wire`, `slab`, `boundary` and [`snek-moq`](#a-library-of-several-crates) does what Rattle's interpreter does, but for the [eight of `boundary`](../rattle/boundary/snek.toml) that Python refuses | **Tested** by [`snek-ffi/python/test.sh`](../snek-ffi/python/test.sh) on CPython 3.15: each recorded call, by position and by name. CPython 3.11 and 3.15 without a GIL make only `boundary`'s, by position. AddressSanitizer checks the extension, and finds what leaks but on 3.11, which leaks by itself. It fails if nothing calls a function |
| A string, a list, a message and bytes go from one call into another with no copy, and no call allocates without saying so | **Tested** [there](../snek-ffi/python/test.py), by [counting](../snek-ffi/python/allocations.c) each allocation |
| Threads may use one value, free it and read what it lent, all at once, and load the extension at once | **Tested** there too, with eight threads. That each use of a class's data names the class that has it, as CPython asks where there is no GIL, is only by reading |
| A call or a drop that waits for another thread lets that one have the GIL, and a value that isn't `Sync` has one user at a time | **Tested** with [a crate for it](../rattle/waits/src/gate.rt), as no other proven crate has either yet |
| The types fit | **Tested**: `mypy --strict` checks each recorded call, and `stubtest` the names |

- **Every type is Rust's.** A `T` owns a value, and a `TRef` is a borrow of one. A function that takes a `T` moves the value out and leaves an empty `T`, and one that takes a `TRef` takes a `T` too. A `TRef` keeps the value that lent it.
- **Each conversion is a call.** `Bytes.view`, `String.view` and `Vec_u64.view` borrow Python's own memory, `clone` copies to a value of Rust's, and `copy` to one of Python's. `read` gives a `memoryview` of the numbers where they lie, and `Bytes.as_mut().write()` one that can be written to. The last buffer release ends the loan even if Python keeps `memoryview.obj`. A second export from a writable buffer or any export after the last release raises `BufferError`. A retained read keeps its own export.
- The extension stores each value inline, reserving extra space when its MIR needs alignment above eight bytes. Generated owning classes inherit from `TRef`. Its `__init_subclass__` raises `TypeError` on direct subclasses. An earlier base that omits `super().__init_subclass__()` can bypass this hook, but the reference type provides no constructor. The CPython tables, layout and buffer lifetimes are **tested** on both stable ABIs.
- **`view` takes `bytes`**, and a `memoryview` of those or of what `read` gave. Another thread may write to any other buffer, so `TypeError` asks for a copy.
- **A plain value** has only numbers and never changes. It has `from_fields` and a `get_` for each field. Numbers, `bool`, tuples and enums without data, as an `IntEnum`, are Python's own.
- **A `Result` raises** an exception of its error's class, whose `error` has the value. A call that breaks a rule of Rust's borrows raises `BorrowError` and does nothing.
- **`==`, `hash()` and `repr()`** use Rattle’s traits, without a conversion, [where they are there](#language-bindings). `==` raises `TypeError` for any other type.
- **Losing the last reference drops a value**, and so does `free`, which raises `BorrowError` while something borrows it.
- **A library of several crates** is one package with a module for each, as `snek_moq.wire`, which has the names of its own crate. What they share, such as `Bytes` and `BorrowError`, is one type.
- **`BorrowError` doesn't say who** has the value, only how to end that.
- **It refuses, by name:** what [every language does](#language-bindings), callbacks, a `&mut` of a plain value, a tuple of more than four, and an `Option` or a `Result` in another that Python couldn't tell apart. A value that keeps a borrow has to keep one slice of numbers, and a call may only return it by itself, not in an `Option`, a `Result` or a tuple. If its fields are private, its crate needs a `from_parts` and an `into_parts`, named by `parts` in its `snek.toml`.

`just snek-ffi-python-measure` runs the same calls in CPython with and without the GIL. It reports copies and CPU time for the current `snek ffi` package. These are tests and measurements, not proof or a compatibility promise.

### Asynchronous calls in Python

Each function that [`async-functions`](#language-bindings) names is an `async def` too:

```python
kept = await waits.chosen_async(one, other, True)  # moves both lists into the call
task = asyncio.create_task(waits.spun_async(1_000_000))
task.cancel()  # drops what the call took, or what it gives
```

- **The running event loop runs it**, on a thread of its default executor, and gets the result through `call_soon_threadsafe`. `set_default_executor` says how many run at once. An `Err` raises as it does in any other call. Without a running loop it raises `RuntimeError`.
- **Cancelling the awaiting task** raises `CancelledError` there at once. A call that no thread began never runs, and drops what it took. One that runs goes on to its end, then drops its result or error. `asyncio.run` waits for that thread, as it does for each of its executor.
- **At exit, the package waits for the calls that run**, by an `atexit` hook without the GIL, and lets no other begin: a later one raises `RuntimeError`. A call that no thread began holds up nothing.
- **Fork before the first asynchronous call, or not at all.** After that, each call of the library raises `RuntimeError` in a child of `os.fork()`, also those that aren't asynchronous. There, `free` and the loss of the last reference do nothing, so the memory stays until the child ends, and the exit hook does nothing either. The parent goes on as before. A library without asynchronous functions checks nothing, and has no such guard.

| Claim | How we know |
|---|---|
| A call is either completed or cancelled, and shutdown waits for each that runs | **Proven** [of the runtime](../rattle/ffi_runtime/README.md#tasks), about its MIR for 64 bits |
| The glue of [these calls](../rattle/waits) never panics, and drops what it takes once | **Proven** by Rattle, and checked by its compiler, about the MIR, if [CPython keeps its contracts and `getpid` its own](../rattle/waits_py/imports.axioms) |
| Results, errors, races of a cancellation with a completion, the wait at exit, and what a fork may do | **Tested only**, by [`tasks.py`](../snek-ffi/python/tasks.py) on CPython 3.11, 3.15 and 3.15 without a GIL: with AddressSanitizer by [`test.sh`](../snek-ffi/python/test.sh), and with ThreadSanitizer in the extension by [`tsan.sh`](../snek-ffi/python/tsan.sh). Without a GIL, the second has it in CPython too |
| Each function asks first whether it is in a fork | **Tested** [on what `snek ffi` writes](../snek-ffi/tests/committed.rs) |

## Kotlin/JVM and Android

`snek ffi --lang kotlin` writes a direct JNI module from Rattle MIR. JNI entry points take flat `Long` words and addresses into a per-thread direct `ByteBuffer` in native byte order. A `u64` keeps its bits in a signed `Long`. The wrapper checks the range of narrower integers and rejects negative sizes. There is no C ABI or Rust glue layer. Kotlin owns handles with a synchronized close gate, and a frame pins the active roots while a call is in native code. Close owned handles explicitly with Kotlin’s `use` or Java’s try-with-resources, the only predictable way to release them. Otherwise a phantom reference may clean up at any time after the owner becomes unreachable. Opaque ids compare and hash through Rattle, so a copy can look up the original key in a map.

Generated bindings give each parameter a name and document copies and loans in KDoc. `BytesRef.view` lends the remaining bytes in a direct buffer. Keep those bytes unchanged during every call that uses the view. Give `BytesMut.view` exclusive access for the duration of each call: a call throws a `BindingError` if it overlaps another view of the same call, but can't see other threads. A function that would lend a view back throws too. Use `copyOf` for an independent snapshot. A thread reuses a direct scratch buffer for `copy` and `write` up to the largest transfer so far.

Rattle proves the 64-bit MIR conditionally on the [contract for `jni_raw::address`](../rattle/slab_kt/imports.axioms) and each crate's other foreign contracts. [`mir2llvm-tv`](mir2llvm.md#each-function-against-its-mir) SMT-validates pre-`opt` LLVM for the `Java_*` entries and JNI imports of `courier_kt`, `gates_kt` and `slab_kt`. The Kotlin wrappers and the native libraries running on the JVM or ART are tested by [replay](../snek-ffi/examples/replay), [HotSpot race tests](../snek-ffi/kotlin/race.kt), and [tests of views that overlap](../snek-ffi/kotlin/views.kt). The reader-pump helper visibility is tested in the Kotlin generator unit tests against the `moq_track` source fixture. `@FastNative` is generated only for leaf functions with no blocking, allocation, callback, loop or handle effect. Android ART uses an opt-in emulator recipe because the system image is large.

```bash
rattle/snek.sh ffi slab --lang kotlin
just mir slab_kt
just c slab_kt
```

**An async function is a `suspend` function**, such as `Bindings.lent_routed_async(marks, true)` of [the tests' library](../snek-ffi/kotlin/gates/library.toml). A thread of `Dispatchers.Default` makes the call.

- **A cancellation resumes the coroutine at once.** It skips the call if that hasn't begun. Otherwise the call goes on to its end, and what it gives is dropped, also where the answer was already on its way back.
- **It moves its arguments as it starts**, but not in a coroutine that is cancelled already. A refused argument throws, and the others stay the caller's.
- **Native code never has a reference to a JVM object**, so there is none to release: one call moves the arguments into the work, and the other one, on the worker, ends the work and has its answer in that thread's own buffer. The first call has its handles pinned, as each call does.
- **The task and its cancellation are proven**, [as C's are](../rattle/ffi_runtime/README.md#tasks), and the Rattle under both calls as above. The Kotlin coroutines and calls through the JVM are only **tested**, by [cancellations against completions, refusals, and arguments that nothing else keeps](../snek-ffi/kotlin/tasks.kt) under `-Xcheck:jni`.

Compile `compileOnly/FastNative.kt` as a separate jar on the compiler classpath. Leave it out of the application. Compile the generated `kotlin/*.kt` with Kotlin’s standard library and, for a reader pump or an async function, kotlinx.coroutines. Put the shared library on the JVM library path, or in the JAR as `lib/TARGET/`, where [the packager](#packing-a-release) has it. [Java](../snek-ffi/kotlin/Caller.java) can call the static methods on `Bindings` directly.

For `moq_track`, `engine.readers.nextCopy(reader)` suspends and `stepsCopy(reader)` returns a `Flow`. A chunk includes a snapshot of the bytes copied before the next command invalidates the loan. Cancellation closes that reader. While using the pump, give each reader a single consumer, wait for writer capacity with `hold`, and run other commands through `change`. The pump owns the native wake queue. Use the underlying `Bindings` directly for a borrowed view with no copy. Generate a crate with a poll pair on its own. The generator refuses a combined library containing such a pair.

Run `just snek-ffi-kotlin` for HotSpot or `just snek-ffi-kotlin-android` for ART. `just snek-ffi-kotlin-measure hotspot` and `just snek-ffi-kotlin-measure android` report local timings for the generated Kotlin bindings.

## Node

`--lang node` writes a Node-API addon as Rattle, which Node, Bun and Deno load. It has [the API of `snek js`](mir2llvm.md#for-the-web), so a program goes from WebAssembly to native code by its import.

```bash
rattle/snek.sh ffi slab --lang node # the package, and the Rattle addon in rattle/slab_node and rattle/slab_node_raw
just mir slab_node                  # prove it. Git has the result, so no later step needs Rattle
nix develop .#llvm --command rattle/snek.sh c slab_node --name slab --node --out .tmp/ffi/slab/node
```

```ts
import { load } from "slab"; // or once packed "slab-web", of `snek js`
const api = await load();
const { Cache } = api.slab;
using cache = Cache.new(65536, 64, 1n << 20n); // dropped at the end of the block. A `u64` is a `bigint`, and a `u32` a `number`
const track = api.types.Option_slab_cache_TrackId.split(Cache.open(cache)); // moves the fields out: a use of the `Option` now throws
if (track.tag !== "Some") throw new Error("no room for a track");
const group = api.types.Option_slab_arena_GroupId.split(Cache.begin(cache, track.fields._0));
if (group.tag !== "Some") throw new Error("no room for a group");
Cache.push(cache, api.duplicate(group.fields._0), api.borrowBytes(frame)); // a `Uint8Array` where it lies. WebAssembly uses `api.copy`
const chunk = api.types.Option_Slice_u8.split(Cache.chunk(cache, group.fields._0, 0)); // a borrow, and no copy
if (chunk.tag === "Some") send(api.types.Slice_u8.bytes(chunk.fields._0)); // copies it to a `Uint8Array`
```

| Claim | How we know |
|---|---|
| The crate's MIR has what [its section](catalog.md) says | **Proven** by Rattle |
| A function that JavaScript calls uses the crate's only where its `requires` holds, stays in bounds and never overflows | **Proven** by Rattle about the MIR of [each addon](../rattle/slab_node), if [these 18 contracts](../rattle/slab_node/imports.axioms) hold. No contract says what a function gives back |
| Who may use a value, and how long a borrow stands | **Proven** [of the runtime](../rattle/ffi_runtime/README.md#who-may-use-a-handle) |
| An engine keeps those 18 contracts | Assumed, from the documentation of Node-API. [`mir2llvm` writes](../mir2llvm/src/node.rs) their functions over its calls |
| Each function of `slab` and `moq_wire` agrees with Rattle's interpreter across 527 calls and 1,164 test cases | **Tested** by [`snek-ffi/javascript/test.sh`](../snek-ffi/javascript/test.sh) through the public API in Node 24, Bun and Deno. AddressSanitizer checks both libraries in Node. It fails if nothing calls a function |
| A value that borrows keeps these rules: the lender's disposal before and after its borrower's, a second disposal, a use after one, exceptions, calls within calls, other threads, and collections in any order | **Tested** by [`snek-ffi/javascript/test.sh`](../snek-ffi/javascript/test.sh) in Node 24, Bun and Deno: [`kept.mjs`](../snek-ffi/javascript/kept.mjs) over [`kept`](../rattle/kept), with 40,000 random calls. AddressSanitizer checks the library in Node. The interpreter recorded none of these calls |
| One program compiles against the packages for Node and the web, and answers the same | **Tested** there, by `tsc --strict` on [`consumer.ts`](../snek-ffi/javascript/consumer.ts) |
| No number is rounded, and a handle that moved, was freed, or is of another type, library or thread is refused | **Tested** there too, by [`misuse.mjs`](../snek-ffi/javascript/misuse.mjs), with `u64`s up to 2^64 - 1, and forged handles below the API |
| A list of each kind of number is the right array, and wrong numbers never get to native code | **Tested** there too, by [`handshake.mjs`](../snek-ffi/javascript/handshake.mjs), with JavaScript in place of the native functions of those lists, as no library there has one of other than bytes |

- **Numbers:** 64 and 128 bits are `bigint`s, and at most 32 bits `number`s. A result of at most 32 unsigned bits has the type `U53`. No larger one has that type yet, also where a type says that it is at most 2^53 - 1. Any other argument throws, and none is converted.
- **A list of fixed-width numbers is the matching typed array**, as in `snek js`: `Vec_u64.split` gives a `BigUint64Array`, and `make` takes one or whatever else gives numbers, each of which is checked. A list of `bool`, `usize` or `isize` stays an array, and a native library refuses one of `u128` or `i128`. Only bytes cross to native code as they are: `index.mjs` makes an array of any other list and back, so each number is still a call of Node-API. The `map` of a typed array gives another one, so use `Array.from(list, String)` for anything but numbers of its kind.
- **Each conversion is a call.** `borrowBytes` lends JavaScript's bytes, `Vec_u8.make` and `String.make` copy to values of Rattle's, and `bytes` and `split` copy back.
- **WebAssembly regions are checked views.** Use `region.write` for a checked copy, `region.readBytes` for a fresh copy, and synchronous `region.fill` for a zero-copy callback. `withView` gives a writable TypedArray only inside its callback, and only of an unborrowed `Vec<T>` or `&mut [T]` of fixed-width integers or `MaybeNan` floats. Any other list takes `copyOut`. Do not retain callback views, and do not re-enter the API or return a thenable from either callback.
- **What a value keeps is never JavaScript's memory**, which a program may change, detach or transfer at any time. So a function whose result borrows its `&[u8]` or `&str` takes a `Vec_u8` or a `String`, and no region: `Reader.over(Vec_u8.make(bytes))`. `snek js` has a region there, and its wasm32 linear-memory handles are not garbage-collected.
- **Nobody makes a value that borrows** but a function of the crate, so its type has no `make`, and `duplicate` refuses it. `split` gives the fields of one that shows them, with what it borrows as a borrow of its own, and ends its use of the lender.
- **WebAssembly byte staging is limited to 4 GiB per instance.** A region past 4 GiB refuses, and after one that ends there no later byte conversion has room to stage.
- **`[Symbol.dispose]()` drops a value**, also at the end of a `using`, and does nothing the second time. It throws while [something borrows the value](#values-that-borrow-another). Native bindings eventually drop a value that their engine collects. WebAssembly has no finalizer, so web callers must use `using`, call `dispose`, or wrap synchronous work in `arena`. Otherwise linear memory grows until allocation fails.
- **A handle belongs to one `load`.** Each worker loads the library itself.
- **It refuses, by name:** callbacks, arrays, a `&mut` of a plain value, a list to borrow of other than bytes, a borrow within another value, as two functions of `snek-moq` have, a value that borrows another inside an `Option`, a tuple or any other value, one that isn't `Sync` or borrows for two lifetimes, and a call that changes two such values, or changes one and gives a borrow. The package for Node has no `package.json` until [the packager](#packing-a-release) writes one.

**An async function gives a promise**, and takes an `AbortSignal` after its own arguments. Node-API's pool makes the call, on another thread:

```ts
const sum = await api.lent.taken_async(marks, AbortSignal.timeout(100)); // rejects with the signal's reason
```

- **An abort rejects the promise at once.** It skips the call if that hasn't begun. Otherwise the call goes on to its end, and what it gives is dropped.
- **It moves its arguments before it returns.** A call that fails to start rejects the promise, and the failure says who has them:
  - **They stay the caller's** if the signal has aborted already, an argument is refused, or Node can't allocate the task's wrapper.
  - **They are gone** if the error's `code` is `SNEK_QUEUE_FAILED`: Node couldn't queue the work after native code took the arguments, which it has dropped.
- **A thread may end in the middle of one.** Node frees a thread-safe function as its environment ends, whether or not the pool still has it. So the addon waits there for those of its calls that have begun, which nothing interrupts, and drops their answers. The others are never made.
- **The task and its cancellation are proven**, [as C's are](../rattle/ffi_runtime/README.md#tasks). [One more contract](../rattle/tasks_node/imports.axioms) is assumed, that the work gets to the pool and its answer back, or to be dropped. `mir2llvm` writes that over Node-API, and it is only **tested**, as is the JavaScript around it: by [`tasks.mjs`](../snek-ffi/javascript/tasks.mjs) in Node, Bun and Deno, with AddressSanitizer in Node, and by [a host of ours](../snek-ffi/javascript/host.c), in which each of those calls fails once, with ThreadSanitizer and LeakSanitizer. ThreadSanitizer doesn't see the addon's own accesses.
- `snek js` has no async functions, as WebAssembly has no thread to run one.

`just snek-ffi-javascript-measure` runs the same operations through the native Node addon and the WebAssembly package from `snek js`. It reports the size of the addons and of the combined `.wasm`, how often native code copies a payload, what crosses into and out of WebAssembly, and CPU time for the current build. These are local measurements, not guarantees.

## Leaf calls

Python's GIL or a garbage collector may wait for a call that never waits itself. So each function in `api.json` has two facts, for the languages that need them. Losing one breaks callers in Python and Kotlin. C only has them in the file. Kotlin requires both for `@FastNative` and also checks that the wrapper only passes plain values and returns a scalar or unit. Python keeps the GIL across a call that has both, and Go gets `#cgo nocallback` for one with the first, and for a `Free` that only frees memory: Go panics if a call that is marked so calls back.

| Fact | What the crate's function never does, with all that it calls |
|---|---|
| `no_foreign_callback` | Run code that isn't the crate's own: a callback, or a [stand-in](mir2rs.md#stand-ins) |
| `no_block` | Loop, call itself again, wait on a futex, make a system call, or allocate or free, as an allocator may take a lock |

[`rattle-lower`](../rattle-lower/src/mono/effects.rs) reads both from the MIR of the function and of all that it calls. **A wrong yes is a deadlock, so whatever it can't follow is a no**: a function pointer or a method of a `dyn` loses both facts, and so do a stand-in, a function that isn't `#[total]`, and one where the glue may drop a value that another thread left behind. A function that calls itself again loses only `no_block`, unless it reaches foreign code too.

**These facts are about the crate's code, and not about the glue around it.** C's allocates a handle for each value with memory that a call returns, and takes the locks of the allocator, of its own pools and of each handle that it uses. No thread runs any code of the crate's while it holds one of those, but a getter that lends a field reads that under the handle's lock. A call or a release that ends the last use of a value whose handle C freed meanwhile drops that value too, whatever these facts say, which Go rules out as its `Free` waits for each use. A check of a borrow fails instead of waiting for whoever has the value. So a caller may hold the GIL meanwhile, but each language has to see to the same for its own glue. [Python's](../rattle/cpython_glue/src/lib.rt) allocates and frees while it has the GIL, and lets go of it to drop a value whose type, or that of a part, hides its fields or borrows, as only such a drop may run code of the crate's.

This is **tested**, and not proven. [Its tests](../rattle-lower/src/mono/effects/test.rs) have a small program for each rule, and [others](../snek-ffi/tests/committed.rs) check functions of `boundary`. 20 of `slab`'s 37 functions have both facts, and 5 of `moq_wire`'s 44, as most of its functions allocate or call through a pointer.

**Keeping the GIL makes a small call 1.2 to 1.5 times as fast.** We built `slab`'s extension twice, as it is and with `is_leaf` in [its generator](../snek-ffi/src/rattle/python.rs) always false, so that each call lets go of the GIL:

| Median of 40 rounds in turn | 3.15, keeps it | 3.15, lets go | 3.11, keeps it | 3.11, lets go |
|---|---:|---:|---:|---:|
| `Cache.contains` | 74 ns | 110 ns | 73 ns | 94 ns |
| `Cache.used` | 82 ns | 113 ns | 75 ns | 98 ns |
| `Cache.frame` | 100 ns | 133 ns | 89 ns | 110 ns |
| `Cache.chunk` | 104 ns | 136 ns | 94 ns | 116 ns |

That is the thread's CPU time on one thread of a busy x86-64 host. It says nothing of what other threads gain by getting the GIL.

## Publishing a packed FFI release

`snek ffi publish` validates a directory made by `snek ffi pack`, checks its source commit, version, committed MIR digests, Rattle pin, complete target coverage and per-archive `snek-ffi.json` attestations, then invokes the native ecosystem CLIs. Select targets with `--lang c,cpp,go,swift,python,kotlin,node,web` and use `--artifacts DIR` to resume from a particular pack. `--dry-run` runs validation and the platform dry-run commands without uploading or pushing the source baseline tag.

The command discovers the previous `<library>-ffi-v<version>` tag from `origin` and refuses a missing local baseline. `--first-release` is accepted only when no earlier FFI tag exists. `--max` tightens `[release].policy`, while `--no-check` skips that policy ceiling. FFI changes are checked against both the Rattle `Interface` reachable from the configured exports, with the names of parameters for Python and Kotlin, and what `api.json`, when it exists, says of each published language. A breaking change requires an incompatible package version.

Node and Web use `npm publish`, Python uses `uv publish` or `twine`, Kotlin uses Maven's deploy task, C and C++ use `gh release`, and Go and Swift commit and tag their configured destination repositories. Swift and Go require `--swift-repo` or `--go-repo` when no `[release.ffi.NAME]` destination is configured. Publishing always creates `<library>-ffi-v<version>` at the attested source commit, including npm- and PyPI-only releases.

Publish targets may be configured in the root `snek.toml`.

```toml
[release.ffi.NAME]
swift_repo = "git@github.com:OWNER/NAME-swift.git"
go_repo = "https://github.com/OWNER/NAME-go.git"
maven_group = "ai.kixel"
maven_url = "https://MAVEN_HOST/repository/releases"
```

`--swift-repo`, `--go-repo` and `--maven-group` override the matching per-library key. Maven can also take its upload URL from `MAVEN_REPOSITORY_URL`. Maven publication reuses the packed POM, checks that its coordinates match the requested group, library and version, attaches an Android AAR with the `android` classifier, checks the Maven DNS ownership record and performs a static AAR load preflight before upload. Direct Maven Central endpoints are refused because `snek ffi pack` does not produce signed, sources or javadoc JARs.

Rattle's proof covers the MIR only. Artifact attestation, wheel RECORD validation, target coverage, baseline export, Maven coordinate parsing, npm package selection, web and Python dry runs, phase ceilings, stale MIR refusal, a non-dry C release and its GitHub Release resume with stubbed `git` and `gh`, and Go and Swift destination commits and tags against bare repositories are tested with offline fixtures. Real registry uploads and Android loading remain platform operations that are not tested here. A failed publication keeps its temporary source reservation until the operator confirms no destination was published and clears it.
