# Other languages without rust2

<!-- proven: waits lent kept moq_wire_c snek_moq_c sessions_c slab_c kept_c boundary_c lent_c boundary_py moq_wire_py snek_moq_py slab_py waits_py moq_wire_node slab_node kept_node cpython_cases slab_kt moq_auth_kt moq_wire_kt moq_track_kt gates_kt snek_moq_kt -->
| Claim | How we know |
|---|---|
| [`snek ffi`](#other-languages-without-rust2) gives C, C++, [Go](#go), [Python](#python), [Kotlin](#kotlinjvm-and-android) and [Node](#node) the functions of a proven crate, and says which of them [never wait](#leaf-calls) | **Tested** against Rattle's interpreter, [in detail](#other-languages-without-rust2) |
| The binding test programs [`waits`](../rattle/waits) and [`lent`](../rattle/lent) never panic except for [`Tally::add` and `sum_after`](../rattle/lent/src/cases.rt) in `lent`, which call a callback that may panic | **Proven** by Rattle, about the MIR |
| [`kept`](../rattle/kept), the binding test program for a value that borrows another, never panics | **Proven** by Rattle, about the MIR |
| The C entry points in [`moq_wire_c`](../rattle/moq_wire_c), [`snek_moq_c`](../rattle/snek_moq_c), [`sessions_c`](../rattle/sessions_c), [`slab_c`](../rattle/slab_c), [`kept_c`](../rattle/kept_c) keep the underlying functions’ `requires` and add no panics | **Proven** by Rattle, about the MIR |
| The C entry points in [`boundary_c`](../rattle/boundary_c), [`lent_c`](../rattle/lent_c) keep the underlying functions’ `requires` and add no panics | **Proven** by Rattle, about the MIR assuming the foreign contracts of [boundary_c](../rattle/boundary_c/imports.axioms), [lent_c](../rattle/lent_c/imports.axioms) |
| The Python entry points in [`boundary_py`](../rattle/boundary_py), [`moq_wire_py`](../rattle/moq_wire_py), [`snek_moq_py`](../rattle/snek_moq_py), [`slab_py`](../rattle/slab_py), [`waits_py`](../rattle/waits_py) keep the underlying functions’ `requires` and stay in bounds | **Proven** by Rattle, about the MIR assuming the foreign contracts of [boundary_py](../rattle/boundary_py/imports.axioms), [moq_wire_py](../rattle/moq_wire_py/imports.axioms), [snek_moq_py](../rattle/snek_moq_py/imports.axioms), [slab_py](../rattle/slab_py/imports.axioms), [waits_py](../rattle/waits_py/imports.axioms) |
| The Node-API entry points in [`moq_wire_node`](../rattle/moq_wire_node), [`slab_node`](../rattle/slab_node), [`kept_node`](../rattle/kept_node), which Node, Bun and Deno call, keep the underlying functions’ `requires`, stay in bounds and never overflow | **Proven** by Rattle, about the MIR assuming the 18 foreign contracts about Node-API of [moq_wire_node](../rattle/moq_wire_node/imports.axioms), [slab_node](../rattle/slab_node/imports.axioms), [kept_node](../rattle/kept_node/imports.axioms) |
| The hand-written CPython extension [`cpython_cases`](../rattle/cpython_cases) meets its Rattle contracts | **Proven** by Rattle, about the MIR assuming the foreign contracts of [cpython_cases](../rattle/cpython_cases/imports.axioms) |
| The Rattle functions behind JNI in [`slab_kt`](../rattle/slab_kt), [`moq_auth_kt`](../rattle/moq_auth_kt), [`moq_wire_kt`](../rattle/moq_wire_kt), [`moq_track_kt`](../rattle/moq_track_kt), [`gates_kt`](../rattle/gates_kt) and [`snek_moq_kt`](../rattle/snek_moq_kt) keep the underlying functions’ `requires` and stay in bounds | **Proven** by Rattle about the MIR, assuming the `jni_raw::address` contract in [slab_kt](../rattle/slab_kt/imports.axioms), [moq_auth_kt](../rattle/moq_auth_kt/imports.axioms), [moq_wire_kt](../rattle/moq_wire_kt/imports.axioms), [moq_track_kt](../rattle/moq_track_kt/imports.axioms), [gates_kt](../rattle/gates_kt/imports.axioms), [snek_moq_kt](../rattle/snek_moq_kt/imports.axioms) |
<!-- /proven -->

**Contents:** [Borrowed values](#values-that-borrow-another) · [Packing releases](#packing-a-release) · [Multi-crate libraries](#a-library-of-several-crates) · [Go](#go) · [Swift](../snek-ffi/swift/README.md) · [Python](#python) · [Kotlin/JVM & Android](#kotlinjvm-and-android) · [Node](#node) · [Leaf calls](#leaf-calls)

`snek ffi` writes the C, the C++, the [Go](#go), the [Swift](../snek-ffi/swift/README.md), the [Python](#python), the [Kotlin](#kotlinjvm-and-android) or the [Node](#node) binding of a proven crate from [its package](proving.md#the-package-of-a-crate), with no `rustc` and no rust2. **What crosses is Rattle too**, a crate of small functions over the proven one and [its runtime](../rattle/ffi_runtime/README.md#who-may-use-a-handle), which Rattle proves too and [LLVM builds](../rattle/c_abi/README.md#a-library-that-c-calls). So no such library has Rust in it. [One library may hold several crates](#a-library-of-several-crates), as `snek-moq`'s does for C, C++, Go, Python and Kotlin. Browser TypeScript uses [`snek js`](mir2llvm.md#for-the-web), while `ffi/` still keeps a legacy [rust2](rust2.md#other-languages) TypeScript harness. Node's binding [refuses two of `snek-moq`'s functions](#node).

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
snek_status status = 0;
slab_Cache *cache = slab_Cache_new(65536, 64, 1 << 20);
slab_option_TrackId track = slab_Cache_open(cache, &status);
slab_option_GroupId group = slab_Cache_begin(cache, track.value, &status);
slab_Cache_push(cache, group.value, slab_Bytes_view(bytes, len), &status); // borrows C's bytes, which slab copies
slab_Bytes_ref chunk = slab_Cache_chunk(slab_Cache_as_ref(cache), group.value, 0, &status); // a borrow, and no copy
slab_Cache_push(other, newest, chunk, &status); // into another cache from where it lies
slab_Bytes *copy = slab_Bytes_clone(chunk, &status);
```

**Git has the small crates of glue whole**, such as `slab_c`, `boundary_py` and `kept_node`, for a review to read what a change of `snek ffi` does. Of `moq_wire`'s, `snek_moq`'s and `sessions_c`, which have over 100,000 lines, it has only the `snek.toml`, the `imports.axioms` and the hashes in `mir/`:

- `generated = { from = "moq_wire", lang = "c" }` in the `snek.toml` says so. To have it for another crate, add that line below the first, delete its `src/` and `proofs/`, and run `snek ffi`.
- `snek prove`, `check`, `status` and `fetch` write the rest to `.tmp/ffi-glue/CRATE` from the MIR of the crates that it is for, and prove that. An edit there does nothing. Its hashes are in [`mir/sources.sha256`](../rattle/moq_wire_c/mir/sources.sha256) as if it were in rattle/, so once `snek ffi` writes anything else, `snek fetch` and `just ci` fail until `just mir --upload CRATE` proves that. **What is proven is the same**, and that the right files are written is **tested**, by those hashes.
- If the `snek.toml` or the `imports.axioms` would change too, it names the `snek ffi` command that writes them.
- `snek ffi --check --out FOLDER` fails if the MIR that Git has is of something else than it writes. The tests of each language use that.

**What Rattle gives stays Rattle's, in every language**, until the caller converts it:

- **A type with memory is a handle**, `T`, and a borrow of one a `T_ref`, or a `TRef` in Go and Python. A function that takes a `String` moves the caller's, and one that takes a `&str` takes a borrow. So what one call gives goes into the next without a copy.
- **A type of numbers alone is a plain value**, which the language copies as its own.
- **An enum without fields and the tag of one with fields** cross as signed 32-bit integers. C and C++ use an `int32_t` typedef and an anonymous enum for the constants. Use the typedef for storage and output pointers, even with `-fshort-enums`. Go uses a named `int32` and Swift keeps its public enum.
- **Each conversion is a call.** `view` borrows the language's own bytes, text or numbers, and `clone` copies to a value of Rattle's. The documentation of each function says what passing its values copies and allocates.
- **A value that borrows another**, such as `boundary`'s `Reader`, is a handle too, and keeps its lender borrowed until its value is freed or moves into a call. So nothing changes or moves the lender before. What the handle lends in turn is of the lender. [When it ends](#values-that-borrow-another), and what a program can do to the lender before, depends on the language. It needs a `from_parts` and an `into_parts`, named by `parts` in its crate's `snek.toml`, if its fields are private.
- **Fields** are read by getters, where they lie. `from_fields`, `into_fields` and their like for the variants of an enum move and don't copy.
- **`==` and a hash** are there where Rattle derives the `==`, but no hash if the crate writes its own. A type that hides its fields only has them if it is `Copy` and has numbers alone, with no enum such as an `Option`.
- **Two libraries share no type.** Each has its own `Bytes`, and lends another a view, which copies what it keeps. So link all crates that an app uses into [one library](#a-library-of-several-crates).

| Claim | How we know |
|---|---|
| The crate's MIR has what [its section](catalog.md) says | **Proven** by Rattle, for 64 bits. That ends at the MIR: no proof covers what LLVM makes of it, or C, C++ and Go |
| A C function calls the crate's only where its `requires` holds, stays in bounds and never overflows. It panics only if the crate may, as `boundary` does. Else it ends the process where C broke a rule that it can see, such as a null handle | **Proven** by Rattle, about the MIR of [each crate that `snek ffi` writes](../rattle/slab_c). No contract says what a function gives back |
| Who may use a value that has a handle, and how long a borrow stands | **Proven** [of the runtime](../rattle/ffi_runtime/README.md#who-may-use-a-handle), for any number of threads |
| No function leaks what it takes, frees it twice or uses it after | **Checked by Rattle's compiler**, by types that are linear. No theorem states it. `unsafe` could get around it, so [a test](../snek-ffi/tests/committed.rs) looks for it in all that `snek ffi` writes: no body has any |
| Each of the 1,483 C functions of `boundary`, `moq_wire`, `slab` and [a small library written by hand](../rattle/lent) does what Rattle's interpreter does, through LLVM | **Tested** by [`snek-ffi/test.sh`](../snek-ffi/test.sh), with AddressSanitizer in C and in the library: each call that the interpreter recorded. It fails if no test calls a function. The interpreter calls nothing of [`kept`](../rattle/kept), which only tests by hand do, in [Swift](../snek-ffi/swift/kept.swift) and [JavaScript](../snek-ffi/javascript/kept.mjs). That leaves out the `==`, hash and `zeroed` of its `Bytes` |
| Each of the 1,641 C++ functions over them does too, and every value is freed once | **Tested** by the same calls [from C++](../snek-ffi/examples/replay/cpp.rs), also with AddressSanitizer |
| Enum values and tags match Rattle's `#[repr(i32)]` with `-fshort-enums` | **Tested** by compiling the generated headers and replaying [`boundary`'s recorded calls](../rattle/boundary/src/calls.rt) in C11, C23 and C++23 |
| A string, a list, a message and bytes go from one call into another with no copy | **Tested** in [C](../snek-ffi/replay/handles.c), [C++](../snek-ffi/replay/handles.cpp) and [Go](../snek-ffi/go/uses_test.go), by counting copies and allocations |
| A handle that moved, and a borrow whose value was changed, moved or freed since a function lent it, are refused, and not read | **Tested** there too, also from several threads |

**What C has to see to itself**, as nothing checks it:

- Each handle is freed once, also one whose value moved out, which stays as an empty shell. No thread uses a handle while another frees it, and no `T_ref` that `T_as_ref` made is used after that. A second free, and a use after one, are only seen with AddressSanitizer.
- Each `slab_hold` is released. A handle may be freed during one: nothing new may use its value then, and whatever ends the last use drops it, on its thread: a `slab_release`, a call through a borrow, or the free itself if both happen at once.
- `ptr` and `len` of a borrowed text or list are read before anything changes what lent it. If another thread may do that, `slab_hold` keeps the borrow until `slab_release`, and such a call fails meanwhile. A hold allocates nothing: the caller gives it room.
- What `view` borrows stays as it is for as long as anything borrows from it.

**Any thread may use a handle**, and many at once may read one. If its type isn't `Sync`, only one call at a time may use it, and another fails with a status, also one within the first. Each call then ends what the value lent before, also one that changes nothing. The header says so at each such type.

**A value that no type has ends the process**: an enum whose number no variant has, or null for a handle that isn't optional. `status_holder` gives no name of who else uses a value yet, so it is always null.

**C++ is a header over C's**, for C++23 with exceptions:

```cpp
slab::Cache cache = slab::Cache::new_(65536, 64, 1 << 20);
slab_TrackId track = cache.open().value;
slab_GroupId group = cache.begin(track).value;
cache.push(group, slab::Bytes::view(bytes));
slab::Bytes_ref chunk = cache.as_ref().chunk(group, 0).value(); // a borrow, and no copy
other.push(newest, chunk); // into another cache from where it lies
slab::Bytes copy = chunk.clone();
```

- A handle is a class that moves, never copies, and frees itself. A `T &&` parameter takes the value out of one. Plain values are C's own structs.
- What Rust's borrow checker would refuse throws a `snek::error`, and takes nothing from the caller.
- The methods that only borrow a value are those of its `T_ref`, and the others are the class's.
- Reads through `ptr` and `len` are as unchecked as in C, and so is a `T_ref` of `x.as_ref()` that outlives `x`.

[All that `boundary` gives C++](../snek-ffi/surface/boundary.hpp) is there for a review to read.

**What it refuses, by name**, and the whole crate with it:

- a type that isn't `Send`
- an opaque `Copy` struct that needs more than 8 bytes of alignment by value in C, C++, Go or Swift. Remove `Copy` or wrap the value behind a handle. Python and Node call Rattle directly, so they can still use [`waits::Ticket`](../rattle/waits/src/gate.rt)
- a result that borrows from more than one value, from one that the call takes, or from a plain one
- a result that borrows what borrows itself or isn't `Sync`, and a `&mut` in a result of anything but bytes
- a type that keeps a borrow, inside another type, optional, or of what it got as a `&mut`. Its fields may have one slice that it borrows
- a call that changes two such values, or changes one and gives a borrow or another such value
- a callback that takes or gives a borrow, and an optional callback
- an optional `&mut`, an optional borrow of a plain value, and one in a field
- a `&Vec<T>` or a `&String`, where a `&[T]` or a `&str` is fine
- an `Option` in an `Option`, or a `Result` in another type, if it has memory
- a struct without fields, an array without items, and two names that are the same in C
- a `NonZero` and a `Range`, and a reference to a number or an array, which [only rustc checks](mir2rs.md#numbers-and-arrays-by-reference). A struct whose fields are all `pub` and that has one is refused too, so make a field private, which hides them all

Three crates never crossed, as each exports one of those shapes: `comb`, `kodecs_h264` and `moq_json`. `boundary` has more shapes than any other crate, to test `mir2rs`. [Twenty-five of its exports](../snek-ffi/replay/refused.rs) are refused, [each by its reason](../snek-ffi/tests/committed.rs). The tests here replay the rest.

rust2 has futures, callback traits and constants too, which we left out, as no proven crate exports any.

**A change that breaks callers is refused.** `snek ffi --lock` writes what a crate exports to its `api.json`, as for [`moq_wire`](../rattle/moq_wire/api.json), [`slab`](../rattle/slab/api.json) and [`ffi`'s library](../ffi/api.json). Each later run compares C's declarations with those, the types that are the same in C, such as `Cache` and `Option<Cache>`, and which handles many threads may read at once. `--breaking` lets a change through, and `just ci` fails if the file isn't of the MIR. For `boundary`, whose examples may change, [its C surface](../snek-ffi/surface/boundary.h) is there for a review to read.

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

## Packing a release

`snek ffi pack CRATE` writes the packages of the seven native languages from the MIR of one clean checkout, and publishes nothing:

```bash
rattle/snek.sh ffi pack slab                                     # all seven, for every target, in .tmp/ffi-pack/slab/VERSION
rattle/snek.sh ffi pack slab --lang python,go --target mac-arm64 # while developing. Each package says which targets it has
rattle/snek.sh ffi pack slab --lang web                          # the npm package of what `snek js` writes
just ffi-release slab                                            # pack it in two new checkouts, and compare the bytes
just ffi-release-consume                                         # install those of `moq_wire`, and make the recorded calls
```

| Language | Package | Targets |
|---|---|---|
| Python | `cp311-abi3` and `cp315-abi3t` wheels, and an sdist that has their libraries | Linux, macOS and Windows |
| Swift | One zip: a SwiftPM package around a static XCFramework | macOS, iOS and its simulator on ARM64 |
| Kotlin and Java | A JAR that loads its own library, and an AAR | Linux, macOS and Windows, and Android |
| C and C++ | An archive each, with files for CMake and `pkg-config` | All ten of `snek c` |
| Go | A module that links the static library in it | Linux, macOS and Windows |
| Node | The npm package `NAME` | Linux, macOS and Android. Windows needs a list of Node-API's exports, which `snek c` doesn't write |
| The web, by `--lang web` | The npm package `NAME-web`, of what `snek js` writes | Any with WebAssembly |

- **What each says of itself:** a `snek-ffi.json` has the version, the commit, the hash of each crate's MIR, the commit of Rattle that proved it, the targets, and the hash of each file.
- **What it refuses:** a checkout with changes, a crate without committed MIR, bindings of other MIR, and a library that isn't the one it built of this commit and MIR. For C, C++, Go and Swift, it also refuses a library that lacks a function of the header.
- **A break needs an incompatible version.** It compares what the crate exports to C with the `api.json` of the last release: the highest `NAME-ffi-vVERSION` tag below this commit, or `--baseline COMMIT`. Without either, there is nothing to break. If that release has no `api.json`, it counts as a break. This is so whichever native languages are packed.
- **The license and the repository** in the metadata for npm, PyPI and Maven are those of the crate's `Cargo.toml`, or else of its workspace. Without them it packs nothing.
- **CMake** gets an error for a system or a processor that the package has no library for, and never another's. A build for iOS gets iOS's, or its simulator's by `CMAKE_OSX_SYSROOT`.
- **Go 1.24** is the oldest that takes the module, as its cgo is the first with `noescape` and `nocallback`.
- **The web's package of [several crates](#a-library-of-several-crates)** exports what `library.toml` picks of each, as `snek js FOLDER` does.
- **A pack that fails** leaves the output folder as it was.
- **Any host packs all of it**, also the XCFramework, as no step needs Xcode.

| Claim | How we know |
|---|---|
| The crate's MIR and that of its glue have what [their sections](catalog.md) say | **Proven** by Rattle. No proof covers what LLVM makes of it, the bindings in each language, or anything of a package |
| Two checkouts of one commit, at different paths, give the same bytes | **Tested** by [`reproduce.sh`](../ffi/release/reproduce.sh), for all packages of `slab` and every target, and for those of `moq_wire` for the host. Both checkouts are on one host. That an ARM64 Mac and x86-64 Linux give the same bytes of all of `slab`'s was **tested once**, on 2026-12-27, before the web's came from `mir2llvm` |
| Each package works with nothing of this checkout | **Tested** by [`consume.sh`](../ffi/release/consume.sh): it installs those of `moq_wire`, and makes the calls that Rattle's interpreter recorded, from C, C++, Go, Python 3.11, 3.15 and 3.15 without a GIL, the sdist, Kotlin on HotSpot, Node, Bun and the web's in Node. Only for the host's own system, and Swift's only on a Mac |
| CMake picks the library of each system | **Tested** by `consume.sh`, which sets the variables that a toolchain of that system would, and links only the host's. With Xcode, a C program over the packed `slab` **linked once**, on 2026-12-28, for macOS on both processors, iOS and its simulator. The iOS ones did not run |
| The iOS and Windows libraries, and the AAR, work once installed | Not tested |
| It refuses a stale library, a missing symbol and a timestamp in an archive, and its metadata has the license and the repository | **Tested** by [`test_package.py`](../ffi/release/test_package.py), and the version of a break by [a test of `snek`](../snek/src/ffi/pack/test.rs). Nothing was uploaded to a registry |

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
snek_moq_mux_to_length_prefixed(unit, &payload, &nal_error, &status);
datagram = snek_moq_wire_Datagram_from_fields(3, none, 4, payload, &status);            // moves mux's bytes into wire's message
snek_moq_slab_Cache_push(cache, group, snek_moq_Bytes_as_ref(bytes, &status), &status); // slab copies what wire wrote, once
chunk = snek_moq_slab_Cache_chunk(snek_moq_slab_Cache_as_ref(cache), group, 0, &status);
snek_moq_wire_read(version, kind, chunk, &read, &read_error, &status);                 // wire reads it where slab has it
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
| Each of the four crates' MIR has what its section says | **Proven** by Rattle, and so are the library's C functions over them, as [those of one crate](#other-languages-without-rust2) |
| Each of the 960 C, 979 C++ and 916 Go functions of `ffi`'s does what Rattle's interpreter does | **Tested** by [`snek-ffi/libraries.sh`](../snek-ffi/libraries.sh), with AddressSanitizer, on the 409 calls that the interpreter recorded of them. [Tests by hand](../ffi/test.c) write and read a message of four kinds. It fails if no test calls a function |
| Bytes of `moq_mux_core` move into a message of `moq_wire` and stay where they are. `slab` copies what `moq_wire` wrote only into its slab, and `moq_wire` reads it there | **Tested** there in C, C++ and Go, by the address, and in C and C++ by counting allocations |
| A stream of `moq_session` is one of `moq_ietf_session` too | **Tested** in [C](../snek-ffi/replay/sessions/test.c) and [C++](../snek-ffi/replay/sessions/test.cpp). These are the only two crates whose exports share a type |

The 33,480 calls that TypeScript and Python make no longer go through C. They vary what the crates compute, which is the same MIR, and not how a value crosses. A few errors are in no recorded call, so nothing checks their numbers in C but [the shared generator's tests](../snek-ffi/test.sh).

**How large it is** is [above](#other-languages-without-rust2). Most of it is a C function for each getter, constructor, comparison, hash and text for debugging of each type, and an app that links the static library only gets those that it calls. This native FFI has no WebAssembly package. Browser packages use `mir2llvm` directly.

## Go

`snek ffi --lang go` writes a package over that C, for [cgo](https://pkg.go.dev/cmd/cgo): `go/slab/` with the headers it needs. The caller builds the library, and names it in `CGO_LDFLAGS`.

```go
cache := slab.NewCache(65536, 64, 1<<20)
defer cache.Free()
track, err := cache.Open() // an Option[TrackId], a plain value
group, err := cache.Begin(track.Value)
kept, err := cache.Push(group.Value, slab.Bytes_View(payload)) // borrows Go's bytes, which slab copies

chunk, err := cache.AsRef().Chunk(group.Value, 0) // an Option[BytesRef]: a borrow, and no copy
err = chunk.Value.Read(func(bytes []byte) { hash.Write(bytes) }) // where they lie
kept, err = other.Push(newest.Value, chunk.Value) // into another cache from there
bytes, err := chunk.Value.Copy() // Go's own

read, err := moqwire.Read_(moqwire.Version_Lite07, moqwire.Kind_Group, moqwire.Bytes_View(wire)) // a Result
parts, err := read.Value.IntoFields() // moves the message out
sent, err := moqwire.Write(moqwire.Version_Lite07, parts.V0) // and into the next call
```

- **A `*T` owns a value.** `Free` ends it, or else the garbage collector does, which may take minutes. `Free` may be called again, and one during a call or a `Read` returns at once: the last user frees the value.
- **A `TRef` is a borrow**, which needs no `Free`, and keeps its lender from the garbage collector. It blocks nothing: a call that changes the lender ends it, and each later use returns `ErrOutlived`. Such a call only returns `ErrBorrowed` during a `Read`, or while a `*T` that borrows the lender lives. `Free` that one or move it into a call, and don't leave it to the garbage collector.
- **An `error` is only a call that Rattle's borrow checker would refuse**, and which did nothing: `ErrFreed`, `ErrExclusive`, `ErrBorrowed` or `ErrOutlived`. It never waits. What the crate itself returns as an error is in the `Result[T, E]`, a value.
- **`Copy`** makes a value of Go's own of text, bytes and lists of numbers, and `Read` looks at them where they lie. Only the function given to it may use the bytes, and only those of a `BytesMut` may be written to. Go can't check either, nor that what `Bytes_View` borrows stays as it is.
- **Go's `==`** only compiles where it is Rattle's too. Others, such as the ids of `slab`, have `Equal`, and `Hash` unless their crate has its own, and can't be the key of a `map`.
- **Left out**, and refused by name: callbacks, and what every language refuses. So `fanout` and `wait` don't cross.

**None of the Go is proven**, only [the C functions that it calls](#other-languages-without-rust2). [The tests](../snek-ffi/go) are part of [`snek-ffi/test.sh`](../snek-ffi/test.sh), with AddressSanitizer and Go's own check of pointers:

- Go makes each call that Rattle's interpreter recorded of `boundary`, `moq_wire` and `slab`, and gets the same, through 1,439 functions. One that no test calls fails them.
- [Others](../snek-ffi/go/uses_test.go) use values and borrows after and while another goroutine frees them, take them twice, panic in a `Read`, and leave them to the garbage collector.
- [One](../snek-ffi/go/cut_test.go) has [a library written by hand](../snek-ffi/cut/cut.c) cut a borrow of nothing from the end of Go's own bytes, as no proven crate has such a function yet. Go gets the address of a constant for it, as its garbage collector stops the program for one behind the bytes.
- On a Mac, where Go has no AddressSanitizer, they run without it. So nothing there finds a leak or a use after free.

**A borrow costs less than by rust2, and a message more**, as each message is a handle: about 190 ns with its memory in Go, the finalizer that ends it if nobody does, and the call that frees it. The CPU time of the whole process for each call and the `Free` of what it returned, with a payload of 1,200 bytes, by [the same benchmark](../snek-ffi/go/bench_test.go) in the words of each:

| | In Rattle | In Rust | rust2 |
|---|---:|---:|---:|
| Call a function of numbers | 25 ns | 26 ns | 19 ns |
| Call a method | 69 ns | 48 ns | 41 ns |
| Borrow a chunk of `slab`, and look at it | 176 ns | 140 ns | 424 ns |
| Look at it again | 77 ns | 64 ns | |
| Borrow one, and copy it | 287 ns | 265 ns | 622 ns |
| Get a plain value | 113 ns | 87 ns | 191 ns |
| Make a handle, and free it | 191 ns | 152 ns | 159 ns |
| Make one, and leave it to the garbage collector | 291 ns | 238 ns | 314 ns |
| Read a `GROUP`, and look at it | 363 ns | 310 ns | 93 ns |
| Write one, and look at it | 623 ns | 495 ns | 135 ns |
| Read one, and write it | 890 ns | 704 ns | 238 ns |
| Read a datagram, and look at it | 554 ns | 470 ns | 419 ns |
| Write one, and look at it | 1,171 ns | 897 ns | 476 ns |
| Read one, and write it again | 956 ns | 763 ns | 980 ns |

The first is the median of five rounds. The others are of nine earlier ones on the same shared Core Ultra 7 270K, when C's functions were Rust. rust2's function of numbers is another one, and it makes handles in batches, which we left out.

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
| A function that CPython calls uses the crate's only where its `requires` holds, stays in bounds and never overflows | **Proven** by Rattle about the MIR of [each crate that `snek ffi` writes](../rattle/slab_py), if [these 66 contracts](../rattle/slab_py/imports.axioms) hold. Rattle also proves that the generated glue never panics unless the library declares `may-panic`, as [boundary](../rattle/boundary/snek.toml) does. No contract says what a function gives back |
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
- **`==`, `hash()` and `repr()`** use Rattle’s traits, without a conversion, [where they are there](#other-languages-without-rust2). `==` raises `TypeError` for any other type.
- **Losing the last reference drops a value**, and so does `free`, which raises `BorrowError` while something borrows it.
- **A library of several crates** is one package with a module for each, as `snek_moq.wire`, which has the names of its own crate. What they share, such as `Bytes` and `BorrowError`, is one type.
- **`BorrowError` doesn't say who** has the value, only how to end that.
- **It refuses, by name:** what [every language does](#other-languages-without-rust2), callbacks, a `&mut` of a plain value, a tuple of more than four, and an `Option` or a `Result` in another that Python couldn't tell apart. A value that keeps a borrow has to keep one slice of numbers, and a call may only return it by itself, not in an `Option`, a `Result` or a tuple. If its fields are private, its crate needs a `from_parts` and an `into_parts`, named by `parts` in its `snek.toml`.

**A call takes 1.2 to 1.5 times as long as when this extension was Rust**, and copies as much. `just snek-ffi-python-measure` makes the same calls through this and through rust2's Python, in turn and in one process. Each starts from Python's `bytes`, `str` and `int` and looks at all that it gets:

| With a payload of 1,200 bytes | Copies of it | By rust2 | `snek ffi` | In Rust | rust2 | `snek ffi` without a GIL | In Rust |
|---|---:|---:|---:|---:|---:|---:|---:|
| Read a `GROUP` | | | 526 ns | 394 ns | 430 ns | 670 ns | 451 ns |
| Write one | | | 677 ns | 519 ns | 576 ns | 817 ns | 583 ns |
| Read one, and write it | | | 908 ns | 630 ns | 756 ns | 1,075 ns | 794 ns |
| Read a datagram | 1 | 1 | 969 ns | 668 ns | 623 ns | 1,121 ns | 788 ns |
| Write a datagram | 2 | 2 | 1,161 ns | 805 ns | 734 ns | 1,327 ns | 902 ns |
| Read one, and write it again | 2 | 3 | 1,018 ns | 734 ns | 1,170 ns | 1,106 ns | 861 ns |
| Put a frame in the cache | 1 | 1 | 466 ns | 388 ns | 369 ns | 572 ns | 462 ns |
| Get one | 0 | 1 | 299 ns | 220 ns | 260 ns | 388 ns | 308 ns |
| Find the sample of a fragment | 0 | 0 | 726 ns | 582 ns | 876 ns | 860 ns | 626 ns |
| Find an Annex B unit | 0 | 0 | 605 ns | 499 ns | 661 ns | 759 ns | 506 ns |
| Rescale a timestamp | | | 129 ns | 111 ns | 507 ns | 202 ns | 147 ns |
| Authorize a path | | | 1,399 ns | 908 ns | 915 ns | 1,566 ns | 976 ns |

These are medians of nine rounds of CPU time on a shared and busy host, with CPython 3.15, so only compare them with each other. Python uses the shared handle lock. The [fast path for reads](../rattle/ffi_runtime/README.md#who-may-use-a-handle) applies to C-family callers.

## Kotlin/JVM and Android

`snek ffi --lang kotlin` writes a direct JNI module from Rattle MIR. JNI entry points take flat `Long` words and addresses into a per-thread direct `ByteBuffer` in native byte order. A `u64` keeps its bits in a signed `Long`. The wrapper checks the range of narrower integers and rejects negative sizes. There is no C ABI or Rust glue layer. Kotlin owns handles with a synchronized close gate, retains active roots while a call is in native code, and keeps each thread’s last 64 returned handles in a nursery. Close owned handles explicitly with Kotlin’s `use` or Java’s try-with-resources. A phantom reference handles eventual cleanup after eviction. Opaque ids compare and hash through Rattle, so a copy can look up the original key in a map.

Generated bindings give each parameter a name and document copies and loans in KDoc. `BytesRef.view` lends the remaining bytes in a direct buffer. Keep those bytes unchanged during every call that uses the view. Give `BytesMut.view` exclusive access for the duration of each call. Use `copyOf` for an independent snapshot. A thread reuses a direct scratch buffer for `copy` and `write` up to the largest transfer so far.

Rattle proves the MIR of each generated crate assuming the [contract for `jni_raw::address`](../rattle/slab_kt/imports.axioms). The generated LLVM `Java_*` JNI entry points, Kotlin wrappers, JVM and ART layers are tested by [replay](../snek-ffi/examples/replay), [HotSpot race tests](../snek-ffi/kotlin/race.kt), and the `moq_track` `suspend`/`Flow` reader pump. `@FastNative` is generated only for leaf functions with no blocking, allocation, callback, loop or handle effect. Android ART uses an opt-in emulator recipe because the system image is large.

```bash
rattle/snek.sh ffi slab --lang kotlin
just mir slab_kt
just c slab_kt
```

Compile `compileOnly/FastNative.kt` as a separate jar on the compiler classpath. Leave it out of the application. Compile the generated `kotlin/*.kt` with Kotlin’s standard library and, for a reader pump, kotlinx.coroutines. Put the shared library on the JVM library path, or in the JAR as `lib/TARGET/`, where [the packager](#packing-a-release) has it. [Java](../snek-ffi/kotlin/Caller.java) can call the static methods on `Bindings` directly.

For `moq_track`, `engine.readers.nextCopy(reader)` suspends and `stepsCopy(reader)` returns a `Flow`. A chunk includes a snapshot of the bytes copied before the next command invalidates the loan. Cancellation closes that reader. While using the pump, give each reader a single consumer, wait for writer capacity with `hold`, and run other commands through `change`. The pump owns the native wake queue. Use the underlying `Bindings` directly for a borrowed view with no copy. Generate a crate with a poll pair on its own. The generator refuses a combined library containing such a pair.

Run `just snek-ffi-kotlin` for HotSpot or `just snek-ffi-kotlin-android` for ART. To reproduce the [ten timings](rust2.md#other-languages), run `just snek-ffi-kotlin-measure hotspot` or `just snek-ffi-kotlin-measure android`.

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
Cache.push(cache, api.duplicate(group.fields._0), api.view(frame)); // a `Uint8Array` where it lies. WebAssembly only has `api.copy`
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

- **Numbers:** 64 and 128 bits are `bigint`s, and at most 32 bits `number`s. A result of at most 32 unsigned bits has the type `U53`. No larger one has that type yet, also where a type says that it is at most 2^53 - 1. Any other argument throws, and none is converted.
- **Each conversion is a call.** `view` lends JavaScript's bytes, `Vec_u8.make` and `String.make` copy to values of Rattle's, and `bytes` and `split` copy back.
- **What a value keeps is never JavaScript's memory**, which a program may change, detach or transfer at any time. So a function whose result borrows its `&[u8]` or `&str` takes a `Vec_u8` or a `String`, and no region: `Reader.over(Vec_u8.make(bytes))`. `snek js` has a region there, and its wasm32 linear-memory handles are not garbage-collected.
- **Nobody makes a value that borrows** but a function of the crate, so its type has no `make`, and `duplicate` refuses it. `split` gives the fields of one that shows them, with what it borrows as a borrow of its own, and ends its use of the lender.
- **WebAssembly byte staging is limited to 4 GiB per instance.** A region past 4 GiB refuses, and after one that ends there no later byte conversion has room to stage.
- **`[Symbol.dispose]()` drops a value**, also at the end of a `using`, and does nothing the second time. It throws while [something borrows the value](#values-that-borrow-another). Native bindings eventually drop a value that their engine collects. WebAssembly has no finalizer, so web callers must use `using`, call `dispose`, or wrap synchronous work in `arena`. Otherwise linear memory grows until allocation fails.
- **A handle belongs to one `load`.** Each worker loads the library itself.
- **It refuses, by name:** callbacks, arrays, a `&mut` of a plain value, a list to borrow of other than bytes, a borrow within another value, as two functions of `snek-moq` have, a value that borrows another inside an `Option`, a tuple or any other value, one that isn't `Sync` or borrows for two lifetimes, and a call that changes two such values, or changes one and gives a borrow. The package for Node has no `package.json` until [the packager](#packing-a-release) writes one.

**A call costs less natively than through WebAssembly where it has a payload.** `just snek-ffi-javascript-measure` makes the same calls through rust2's Node addon, `snek ffi`'s, and the wasm32 package of `snek js` in one Node 24 process. The WebAssembly package has to copy a payload into its own memory first.

| With a payload of 1,200 bytes | rust2 copies | `snek ffi` copies | rust2 | `snek ffi` | WebAssembly by `snek js` |
|---|---:|---:|---:|---:|---:|
| Call a method that gives a number | 0 | 0 | 0.051 µs | 0.312 µs | 0.312 µs |
| Read a `GROUP` | 0 | 0 | 0.234 µs | 4.245 µs | 6.015 µs |
| Write one | 0 | 0 | 1.266 µs | 6.054 µs | 4.642 µs |
| Read one, and write it | 0 | 0 | 1.487 µs | 7.274 µs | 8.850 µs |
| Read a datagram | 3 | 2 | 1.479 µs | 7.006 µs | 12.436 µs |
| Write a datagram | 4 | 3 | 1.748 µs | 6.516 µs | 25.115 µs |
| Read one, and write it again | 7 | 3 | 2.997 µs | 9.342 µs | 25.979 µs |
| Put a frame in the cache | 2 | 1 | 0.218 µs | 0.686 µs | 2.747 µs |
| Get one, copied | 2 | 1 | 1.734 µs | 3.208 µs | 6.138 µs |
| Make a cache, and drop it | 0 | 0 | 0.203 µs | 0.812 µs | 0.999 µs |

These are medians of nine rounds of CPU time on a shared and busy ARM64 Linux host, so only compare them with each other.

| Bytes of the addon for x86-64 Linux | `snek ffi` | rust2 |
|---|---:|---:|
| `slab` | 112,584 | 466,016 |
| `moq_wire` | 1,513,768 | 875,872 |

## Leaf calls

Python's GIL or a garbage collector may wait for a call that never waits itself. So each function in `api.json` has two facts, for the languages that need them. C only has them in the file. Kotlin requires both for `@FastNative` and also checks that the wrapper only passes plain values and returns a scalar or unit. Python keeps the GIL across a call that has both, and Go gets `#cgo nocallback` for one with the first, and for a `Free` that only frees memory: Go panics if a call that is marked so calls back.

| Fact | What the crate's function never does, with all that it calls |
|---|---|
| `no_foreign_callback` | Run code that isn't the crate's own: a callback, or a [stand-in](mir2rs.md#stand-ins) |
| `no_block` | Loop, call itself again, wait on a futex, make a system call, or allocate or free, as an allocator may take a lock |

[`rattle-lower`](../rattle-lower/src/mono/effects.rs) reads both from the MIR of the function and of all that it calls. **A wrong yes is a deadlock, so whatever it can't follow is a no**: a function pointer or a method of a `dyn` loses both facts, and so do a stand-in, a function that isn't `#[total]`, and one where the glue may drop a value that another thread left behind. A function that calls itself again loses only `no_block`, unless it reaches foreign code too.

**These facts are about the crate's code, and not about the glue around it.** C's allocates a handle for each value with memory that a call returns, and takes the locks of the allocator, of its own pools and of each handle that it uses. No thread runs any code of the crate's while it holds one of those, but a getter that lends a field reads that under the handle's lock. A call or a release that ends the last use of a value whose handle C freed meanwhile drops that value too, whatever these facts say, which Go rules out as its `Free` waits for each use. A check of a borrow fails instead of waiting for whoever has the value. So a caller may hold the GIL meanwhile, but each language has to see to the same for its own glue. [Python's](../rattle/cpython_glue/src/lib.rt) allocates and frees while it has the GIL, and lets go of it to drop a value whose type, or that of a part, hides its fields or borrows, as only such a drop may run code of the crate's.

This is **tested**, and not proven. [Its tests](../rattle-lower/src/mono/effects/test.rs) have a small program for each rule, and [others](../snek-ffi/tests/committed.rs) check functions of `boundary`. 20 of `slab`'s 37 functions have both facts, and 5 of `moq_wire`'s 44, as most of its functions allocate or call through a pointer.
