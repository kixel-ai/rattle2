# Other languages without rust2

<!-- proven -->
| Claim | How we know |
|---|---|
| [`snek ffi`](#other-languages-without-rust2) gives C, C++, [Go](#go) and [Python](#python) the functions of a proven crate, and says which of them [never wait](#leaf-calls) | **Tested**, [in detail](#other-languages-without-rust2), against Rattle's interpreter |
<!-- /proven -->

`snek ffi` writes the C, the C++, the [Go](#go) or the [Python](#python) of a proven crate from [its package](proving.md#the-package-of-a-crate), with no `rustc` and no rust2. It began as [a port](../snek-ffi/src/lib.rs) of rust2's generator and [its runtime](../snek-std/src/lib.rs), for what Rattle has. [One library may hold several crates](#a-library-of-several-crates), as `rattle2-moq`'s does for C, C++ and Go. Its Python and TypeScript stay on rust2 until [their quests](../quest/m13/README.md).

```bash
rattle/snek.sh ffi slab --lang c --out FOLDER   # slab.h, snek/std.h and the Rust under them
rattle/snek.sh ffi slab --lang cpp --out FOLDER # those, slab.hpp and snek/std.hpp
rattle/snek.sh ffi slab --lang go --out FOLDER  # the C ones, and a package for cgo
rattle/snek.sh ffi ffi --lang c --out FOLDER    # one library of the crates that ffi/library.toml lists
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

**What Rattle gives stays Rattle's, in every language**, until the caller converts it:

- **A type with memory is a handle**, `T`, and a borrow of one a `T_ref`, or a `TRef` in Go and Python. A function that takes a `String` moves the caller's, and one that takes a `&str` takes a borrow. So what one call gives goes into the next without a copy.
- **A type of numbers alone is a plain value**, which the language copies as its own.
- **Each conversion is a call.** `view` borrows the language's own bytes, text or numbers, and `clone` copies to a value of Rattle's. The documentation of each function says what passing its values copies and allocates.
- **Fields** are read by getters, where they lie. `from_fields`, `into_fields` and their like for the variants of an enum move and don't copy.
- **`==` and a hash** are there where Rattle derives both. A type that hides its fields only has them if it is `Copy` and has numbers alone, with no enum such as an `Option`.
- **Two libraries share no type.** Each has its own `Bytes`, and lends another a view, which copies what it keeps. So link all crates that an app uses into [one library](#a-library-of-several-crates).

| Claim | How we know |
|---|---|
| The crate's MIR has what [its section](../README.md#what-is-proven-and-what-is-only-tested) says | **Proven** by Rattle. That ends at the MIR: no proof covers the Rust, the glue, the runtime, C or C++ |
| Each of the 1,481 C functions of `boundary`, `moq_wire`, `slab` and [a small library written by hand](../snek-ffi/replay/src/lent.rs) does what Rattle's interpreter does | **Tested** by [`snek-ffi/test.sh`](../snek-ffi/test.sh), with AddressSanitizer in C and Rust: each call that the interpreter recorded. It fails if no test calls a function |
| Each of the 1,644 C++ functions over them does too, and every value is freed once | **Tested** by the same calls [from C++](../snek-ffi/examples/replay/cpp.rs), also with AddressSanitizer |
| A string, a list, a message and bytes go from one call into another with no copy | **Tested** in [C](../snek-ffi/replay/handles.c), [C++](../snek-ffi/replay/handles.cpp) and [Go](../snek-ffi/go/uses_test.go), by counting copies and allocations |
| A handle that moved, and a borrow whose value was changed, moved or freed since a function lent it, are refused, and not read | **Tested** there too, also from several threads |
| The checks behind that hold in every order of a few threads | **Tested** with [`loom`](../snek-std/tests/models.rs), about small models of the runtime's own code |

**What C has to see to itself**, as nothing checks it:

- Each handle is freed once, also one whose value moved out, which stays as an empty shell. No thread uses a handle while another frees it, and no `T_ref` that `T_as_ref` made is used after that. A second free, and a use after one, are only seen with AddressSanitizer.
- `ptr` and `len` of a borrowed text or list are read before anything changes what lent it. If another thread may do that, `slab_hold` keeps the borrow until `slab_release`, and such a call fails meanwhile.
- What `view` borrows stays as it is for as long as anything borrows from it.

**Any thread may use a handle**, and many at once may read one. If its type isn't `Sync`, only one call at a time may use it, and another fails with a status, also one within the first.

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
- a result that borrows from more than one value, from one that the call takes, or from a plain one
- a result that borrows what borrows itself or isn't `Sync`, and a `&mut` in a result of anything but bytes
- a type that keeps a borrow, inside another type or of what it got as a `&mut`
- a callback that takes or gives a borrow, and an optional callback
- an optional `&mut`, an optional borrow of a plain value, and one in a field
- a `&Vec<T>` or a `&String`, where a `&[T]` or a `&str` is fine
- an `Option` in an `Option`, or a `Result` in another type, if it has memory
- a struct without fields, an array without items, and two names that are the same in C

Five crates never crossed, as each exports one of those shapes: `comb`, `kodecs_h264`, `kodecs_h265`, `kodecs_rtmp_wire` and `moq_json`. `boundary` has more shapes than any other crate, to test `mir2rs`. [Eleven of its exports](../snek-ffi/replay/refused.rs) are refused, [each by its reason](../snek-ffi/tests/committed.rs), and the tests here replay the rest.

rust2 has futures, callback traits and constants too, which we left out, as no proven crate exports any.

**A change that breaks callers is refused.** `snek ffi --lock` writes what a crate exports to its `api.json`, as for [`moq_wire`](../rattle/moq_wire/api.json), [`slab`](../rattle/slab/api.json) and [`ffi`'s library](../ffi/api.json). Each later run compares C's declarations with those, the types that are the same in C, such as `Cache` and `Option<Cache>`, and which handles many threads may read at once. `--breaking` lets a change through, and `just ci` fails if the file isn't of the MIR. For `boundary`, whose examples may change, [its C surface](../snek-ffi/surface/boundary.h) is there for a review to read.

**What it costs:** a handle for each value with memory, which is about 28 ns to make and to free. So a message costs more than when it crossed as a struct, which is what "before" means below, or by rust2. What Rust lends, and bytes that go in, cost as much as before, and a datagram that is read and written is copied twice in place of three times. In C, with a payload of 1,200 bytes, in ns and instructions:

| | Calls | Before | `snek ffi` | Before | rust2 |
|---|---:|---:|---:|---:|---:|
| Push a frame to `slab` | 1 | 1 | 34 / 695 | 37 / 658 | 37 / 634 |
| Borrow one | 1 | 1 | 13 / 204 | 12 / 163 | |
| Get one, copied, and free it | 4 | 2 | 74 / 1,102 | 26 / 752 | 23 / 691 |
| Make a handle, and free it | 2 | | 28 / 409 | | |
| Read a `GROUP` | 4 | 2 | 94 / 1,228 | 50 / 880 | 42 / 806 |
| Write one | 5 | 2 | 101 / 1,455 | 42 / 986 | 37 / 928 |
| Read one, and write it | 7 | 3 | 171 / 2,510 | 84 / 1,776 | 74 / 1,650 |
| Read a datagram | 5 | 2 | 110 / 1,844 | 69 / 1,573 | 58 / 1,392 |
| Write one | 9 | 2 | 202 / 3,573 | 71 / 2,058 | 66 / 1,966 |
| Read one, and write it again | 7 | 3 | 205 / 3,806 | 119 / 3,164 | 104 / 2,902 |

From C++:

| | `snek ffi` | Before | rust2 |
|---|---:|---:|---:|
| Push a frame to `slab` | 35 / 744 | 39 / 701 | 38 / 679 |
| Borrow one | 13 / 252 | 12 / 211 | |
| Get one, copied, and free it | 77 / 1,192 | 27 / 750 | 23 / 707 |
| Make a handle, and free it | 27 / 412 | | |
| Read a `GROUP` | 100 / 1,354 | 48 / 961 | 39 / 882 |
| Write one | 108 / 1,542 | 53 / 1,104 | 46 / 1,060 |
| Read one, and write it | 181 / 2,702 | 100 / 2,019 | 85 / 1,896 |
| Read a datagram | 126 / 1,983 | 72 / 1,694 | 57 / 1,523 |
| Write one | 205 / 3,559 | 94 / 2,735 | 87 / 2,668 |
| Read one, and write it again | 210 / 3,803 | 157 / 3,960 | 134 / 3,754 |

Both languages copy the payload once for a push, a copied frame and a datagram read, twice for one written, and never for a borrow or a `GROUP`, as before and as rust2. These are medians of nine rounds of CPU time on a shared Core Ultra 7 270K, all with fat LTO, and each row frees what it made. The programs aren't in Git. Most of a handle's cost is its allocation and the atomic operations of its checks, which [the runtime in Rattle](../rattle/ffi_runtime/README.md#who-may-use-a-handle) is to replace.

## A library of several crates

A `library.toml` lists proven crates and what the library exports of each. [`ffi`'s](../ffi/library.toml) has `moq_wire`, `slab`, `moq_auth` and `moq_mux_core`:

```toml
name = "rattle2_moq"

[[crates]]
crate = "slab"
module = "slab"               # the crate's name, without this
exports = ["slab::cache::*"]  # all of `[rs] exports` but the `interpreted` ones, without this
```

`rattle/snek.sh ffi ffi --lang c,cpp,go --out FOLDER` writes a Cargo package that builds the shared and the static library, with its headers. With `--size`, its Rust is for size. What one crate gives goes into another's function as it is:

```c
rattle2_moq_mux_to_length_prefixed(unit, &payload, &nal_error, &status);
datagram = rattle2_moq_wire_Datagram_from_fields(3, none, 4, payload, &status);            // moves mux's bytes into wire's message
rattle2_moq_slab_Cache_push(cache, group, rattle2_moq_Bytes_as_ref(bytes, &status), &status); // slab copies what wire wrote, once
chunk = rattle2_moq_slab_Cache_chunk(rattle2_moq_slab_Cache_as_ref(cache), group, 0, &status);
rattle2_moq_wire_read(version, kind, chunk, &read, &read_error, &status);                 // wire reads it where slab has it
```

- **A name has the library and the module in front**: `rattle2_moq_slab_Cache` in C, `rattle2_moq::slab_Cache` in C++ and `rattle2moq.SlabCache` in Go. What has no name in Rattle, such as `rattle2_moq_Bytes`, is the library's, and all crates share it.
- **One program.** `snek ffi` [joins](../rattle-ir/src/join.rs) the crates' MIR and interfaces, so what two of them use is there once: 3,991 functions for `ffi`, of 6,434 in the four. It refuses two that differ under one path, as if two versions of a crate were proven. `mir2rs` makes one Rust crate of it, with a module for each listed crate.
- **A type belongs to the crate that declares it.** `moq_session` and `moq_ietf_session` both name streams by `session_edge::Stream`. If a library lists all three, `session_edge` has it, and a stream of one session goes into a function of the other. `session_edge` needs no proof of its own for that.
- **Refused, by name:**
  - a type that two modules would each define. The error says which crate to list, whose module then has it
  - two items with one name in one module
  - an export that the crate doesn't have, and a pattern without any
  - a crate with a [stand-in](mir2rs.md#stand-ins) or a `#[global_allocator]` of its own
  - Python, [which isn't there yet](../quest/m13/ffi-python-and-kotlin.md) for such a library

| Claim | How we know |
|---|---|
| Each of the four crates' MIR has what its section says | **Proven** by Rattle, crate by crate. It knows nothing of the library: that joining them changes nothing is only tested |
| Each of the 960 C, 979 C++ and 916 Go functions of `ffi`'s does what Rattle's interpreter does | **Tested** by [`snek-ffi/libraries.sh`](../snek-ffi/libraries.sh), with AddressSanitizer, on the 409 calls that the interpreter recorded of them. [Tests by hand](../ffi/test.c) write and read a message of four kinds. It fails if no test calls a function |
| Bytes of `moq_mux_core` move into a message of `moq_wire` and stay where they are. `slab` copies what `moq_wire` wrote only into its slab, and `moq_wire` reads it there | **Tested** there in C, C++ and Go, by the address, and in C and C++ by counting allocations |
| A stream of `moq_session` is one of `moq_ietf_session` too | **Tested** in [C](../snek-ffi/replay/sessions/test.c) and [C++](../snek-ffi/replay/sessions/test.cpp). These are the only two crates whose exports share a type |

The 63,500 calls that TypeScript and Python make no longer go through C. They vary what the crates compute, which is the same Rust, and not how a value crosses. A few errors are in no recorded call, so nothing checks their numbers in C but [the shared generator's tests](../snek-ffi/test.sh).

**How large it is**, with fat LTO and without symbols, in bytes:

| | `opt-level = 3` | Gzipped | `"z"` with `--size` | Gzipped |
|---|---:|---:|---:|---:|
| `.wasm`, with `simd128` | 1,047,445 | 257,098 | 658,476 | 188,556 |
| `.so` for x86-64 | 1,660,808 | 649,796 | 1,187,176 | 491,397 |

rust2's `.wasm` of the same crates has [643,185](rust2.md#other-languages) at `opt-level = 3`. It had 399 kB when we planned this library, and 99 kB before `moq_auth` and `moq_mux_core`. Of the 941 kB of code in ours, the crates' own is 232 kB. Most of the rest is a C function for each getter, constructor, comparison, hash and text for debugging of each type, and an app that links the static library only gets those that it calls.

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
- **A `TRef` is a borrow**, which needs no `Free`, and keeps its lender from the garbage collector. It blocks nothing: a call that changes the lender ends it, and each later use returns `ErrOutlived`. Only during a `Read` does such a call return `ErrBorrowed`.
- **An `error` is only a call that Rust's borrow checker would refuse**, and which did nothing: `ErrFreed`, `ErrExclusive`, `ErrBorrowed` or `ErrOutlived`. It never waits. What the crate itself returns as an error is in the `Result[T, E]`, a value.
- **`Copy`** makes a value of Go's own of text, bytes and lists of numbers, and `Read` looks at them where they lie. Only the function given to it may use the bytes, and only those of a `BytesMut` may be written to. Go can't check either, nor that what `Bytes_View` borrows stays as it is.
- **Go's `==`** only compiles where it is Rattle's too. Others, such as the ids of `slab`, have `Equal` and `Hash`, and can't be the key of a `map`.
- **Left out**, and refused by name: callbacks, and what every language refuses. So `fanout` and `wait` don't cross.

**All of it is tested, and none of it proven.** [The tests](../snek-ffi/go/) are part of [`snek-ffi/test.sh`](../snek-ffi/test.sh), with AddressSanitizer and Go's own check of pointers:

- Go makes each call that Rattle's interpreter recorded of `boundary`, `moq_wire` and `slab`, and gets the same, through 1,440 functions. One that no test calls fails them.
- [Others](../snek-ffi/go/uses_test.go) use values and borrows after and while another goroutine frees them, take them twice, panic in a `Read`, and leave them to the garbage collector.
- On a Mac, where Go has no AddressSanitizer, they run without it. So nothing there finds a leak or a use after free.

**A borrow costs less than before, and a message more**, as each message is a handle: about 150 ns with its memory in Go, the finalizer that ends it if nobody does, and the call that frees it. The CPU time of the whole process for each call and the `Free` of what it returned, with a payload of 1,200 bytes, by [the same benchmark](../snek-ffi/go/bench_test.go) in the words of each:

| | `snek ffi` | Before | rust2 |
|---|---:|---:|---:|
| Call a function of numbers | 26 ns | 26 ns | 19 ns |
| Call a method | 48 ns | 43 ns | 41 ns |
| Borrow a chunk of `slab`, and look at it | 140 ns | 168 ns | 424 ns |
| Look at it again | 64 ns | 12 ns | |
| Borrow one, and copy it | 265 ns | 305 ns | 622 ns |
| Get a plain value | 87 ns | | 191 ns |
| Make a handle, and free it | 152 ns | 166 ns | 159 ns |
| Make one, and leave it to the garbage collector | 238 ns | 216 ns | 314 ns |
| Read a `GROUP`, and look at it | 310 ns | 137 ns | 93 ns |
| Write one, and look at it | 495 ns | 212 ns | 135 ns |
| Read one, and write it | 704 ns | 366 ns | 238 ns |
| Read a datagram, and look at it | 470 ns | 298 ns | 419 ns |
| Write one, and look at it | 897 ns | 363 ns | 476 ns |
| Read one, and write it again | 763 ns | 604 ns | 980 ns |

These are medians of nine rounds on a shared Core Ultra 7 270K, taken in turn. rust2's function of numbers is another one, and it makes handles in batches, which we left out.

## Python

`--lang python` writes a CPython extension that calls the safe Rust directly, with no C between, and the package around it with its types. One build works on every CPython from 3.11 on, and another, with `--no-default-features --features abi3t`, from 3.15 on also without a GIL.

```bash
rattle/snek.sh ffi slab --lang python --out FOLDER
PYO3_NO_PYTHON=1 cargo build --release --manifest-path FOLDER/python/Cargo.toml
cp FOLDER/python/target/release/libslab_native.so FOLDER/python/slab/_native.abi3.so # .dylib on a Mac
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
| The crate's MIR has what [its section](../README.md#what-is-proven-and-what-is-only-tested) says | **Proven** by Rattle, and nothing after that is |
| Each function of `moq_wire`, `slab` and `boundary` does what Rattle's interpreter does, but for the [seven of `boundary`](../snek-ffi/replay/by_language.rs) that Python refuses | **Tested** by [`snek-ffi/python/test.sh`](../snek-ffi/python/test.sh) on CPython 3.11, 3.15 and 3.15 without a GIL: each recorded call, by position and by name, and 43,024 other inputs. AddressSanitizer checks the Rust and finds what leaks. It fails if nothing calls a function |
| A string, a list, a message and bytes go from one call into another with no copy, and no call allocates without saying so | **Tested** [there](../snek-ffi/python/test.py), by [counting](../snek-ffi/python/allocations.c) each allocation |
| Threads may use one value, free it and read what it lent, all at once | **Tested** there too, with eight threads |
| A call or a drop that waits for another thread lets that one have the GIL, and a value that isn't `Sync` has one user at a time | **Tested** with [a library written by hand](../snek-ffi/waits/src/lib.rs), as no proven crate has either yet |
| The types fit | **Tested**: `mypy --strict` checks each recorded call, and `stubtest` the names |

- **Every type is Rust's.** A `T` owns a value, and a `TRef` is a borrow of one. A function that takes a `T` moves the value out and leaves an empty `T`, and one that takes a `TRef` takes a `T` too. A `TRef` keeps the value that lent it.
- **Each conversion is a call.** `Bytes.view`, `String.view` and `Vec_u64.view` borrow Python's own memory, `clone` copies to a value of Rust's, and `copy` to one of Python's. `read` gives a `memoryview` of the numbers where they lie, and `Bytes.as_mut().write()` one that can be written to. Until that is released, no call may change what it is of.
- **`view` takes `bytes`**, and a `memoryview` of those or of what `read` gave. Another thread may write to any other buffer, so `TypeError` asks for a copy.
- **A plain value** has only numbers and never changes. It has `from_fields` and a `get_` for each field. Numbers, `bool`, tuples and enums without data, as an `IntEnum`, are Python's own.
- **A `Result` raises** an exception of its error's class, whose `error` has the value. A call that breaks a rule of Rust's borrows raises `BorrowError` and does nothing.
- **`==`, `hash()` and `repr()`** are Rust's, without a conversion, [where they are there](#other-languages-without-rust2). `==` raises `TypeError` for any other type.
- **Losing the last reference drops a value**, and so does `free`, which raises `BorrowError` while something borrows it.
- **It refuses, by name:** what [every language does](#other-languages-without-rust2), callbacks, a `&mut` of a plain value, a tuple of more than four, and an `Option` or a `Result` in another that Python couldn't tell apart.

**A call costs less than before if it passes on what another gave, and more if its arguments start as Python's own values**, as each of those takes a call. `just snek-ffi-python-measure` makes the same calls through both, in turn and in one process. Each starts from Python's `bytes`, `str` and `int` and looks at all that it gets. Before is the `snek ffi` that converted in every call:

| With a payload of 1,200 bytes | Copies of it | Before | By rust2 | `snek ffi` | Before | rust2 | `snek ffi` without a GIL |
|---|---:|---:|---:|---:|---:|---:|---:|
| Read a `GROUP` | | | | 230 ns | 271 ns | 255 ns | 274 ns |
| Write one | | | | 293 ns | 382 ns | 457 ns | 337 ns |
| Read one, and write it | | | | 384 ns | 361 ns | 519 ns | 446 ns |
| Read a datagram | 1 | 1 | 1 | 399 ns | 361 ns | 364 ns | 439 ns |
| Write a datagram | 2 | 2 | 2 | 466 ns | 454 ns | 551 ns | 513 ns |
| Read one, and write it again | 2 | 3 | 3 | 452 ns | 631 ns | 737 ns | 485 ns |
| Put a frame in the cache | 1 | 1 | 1 | 223 ns | 171 ns | 190 ns | 284 ns |
| Get one | 0 | 0 | 1 | 124 ns | 100 ns | 151 ns | 158 ns |
| Find the sample of a fragment | 0 | 0 | 0 | 343 ns | 338 ns | 615 ns | 375 ns |
| Find an Annex B unit | 0 | 0 | 0 | 258 ns | 237 ns | 497 ns | 297 ns |
| Rescale a timestamp | | | | 60 ns | 59 ns | 317 ns | 82 ns |
| Authorize a path | | | | 524 ns | 382 ns | 534 ns | 569 ns |

These are medians of nine rounds of CPU time on a shared Core Ultra 7 270K, with CPython 3.15 and fat LTO for all.

## Leaf calls

Python's GIL or a garbage collector may wait for a call that never waits itself. So each function in `api.json` has two facts, for the languages that need them. C only has them in the file, and Python keeps the GIL across a call that has both:

| Fact | What the crate's function never does, with all that it calls |
|---|---|
| `no_foreign_callback` | Run code that isn't the crate's own: a callback, or a [stand-in](mir2rs.md#stand-ins) |
| `no_block` | Loop, call itself again, wait on a futex, make a system call, or allocate or free, as an allocator may take a lock |

[`rattle-ir`](../rattle-ir/src/mono/effects.rs) reads both from the MIR of the function and of all that it calls. **A wrong yes is a deadlock, so whatever it can't follow is a no**: a function pointer or a method of a `dyn` loses both facts, and so do a stand-in, a function that isn't `#[total]`, and one where the glue may drop a value that another thread left behind.

**These facts are about the crate's code, and not about the glue around it.** C's allocates a handle for each value with memory that a call returns, and takes the locks of the allocator and of its own pools for that. No thread runs anything but an allocation while it holds one of those, and a check of a borrow fails instead of waiting. So a caller may hold the GIL meanwhile, but each language has to see to the same for its own glue. [Python's](../snek-python/src/lib.rs) allocates and frees while it has the GIL, and lets go of it to drop a value whose type, or that of a part, hides its fields or borrows, as only such a drop may run code of the crate's.

This is **tested**, and not proven. [Its tests](../rattle-ir/src/mono/effects/test.rs) have a small program for each rule, and [others](../snek-ffi/tests/committed.rs) check functions of `boundary`. 20 of `slab`'s 37 functions have both facts, and 5 of `moq_wire`'s 44, as most of its functions allocate or call through a pointer.
