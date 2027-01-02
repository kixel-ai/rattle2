# mir2rs, from Rattle to Rust

<!-- proven: spike boundary -->
| Claim | How we know |
|---|---|
| [`sum`](../rattle/spike/src/main.rt) of `spike` returns the sum of its bytes if that is below 2^64, stays in bounds, never overflows and ends | **Proven** by Rattle, about its MIR. That trusts [what Rattle trusts](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md#what-is-trusted) |
| [`mirtext`](../rattle/mirtext) writes that MIR and what each public item asks of a caller to [one package](proving.md#the-package-of-a-crate), [`rattle-ir`](../rattle-ir) reads it, and [`mir2rs`](../mir2rs) translates it to Rust | **Tested.** [What we translate](testing.md#what-is-tested) gives the same answers as Rattle's interpreter on [these inputs](../rattle/spike/mir/cases.txt) |
| The [safe functions](../mir2rs/src/surface.rs) around it ask nothing of a caller that Rust doesn't check | **Tested**, by [calling](../generated/boundary/tests/safe.rs) [them](../generated/boundary/tests/owned.rs) [from](../generated/boundary/tests/crossing.rs) [Rust](../generated/boundary/tests/values.rs), and by [what `mir2rs` refuses](../mir2rs/tests/refuse.rs) |
| A [stand-in](../stand-ins), a Rust module that runs in place of a crate that Rattle proved, does the same as that crate | **Tested** on the same inputs. The generated Rust is [`conditional`](#stand-ins) on it |
| rustc, LLVM, Node and Python | Trusted. A [test](../snek-ffi/python/test.py) calls `hash` from Python |
| [`boundary`](../rattle/boundary), which only exists to test the translators, never panics and always ends, but for the functions that say otherwise by `#[partial]` or `total_if` | **Proven** by Rattle, about its MIR. Its Rust is only tested, and `conditional` on [its stand-ins](../rattle/boundary/stand-ins.axioms). What it gives is only tested |
<!-- /proven -->

`tally` and [`boundary`](../rattle/boundary) only exist to test the translator. The inputs are short, so no test sees a sum above 32 bits. Nothing compares the printed MIR of `width` and `route` with anything, since we don't translate them.

## From Rattle to Rust

<table>
<tr><th>Rattle</th><th>MIR</th><th>Rust</th></tr>
<tr valign="top"><td>

```rust
#[total]
pub fn sum(bytes: &[u8]) -> u64
    requires { specs.total bytes.now < 2 ^ 64 }
    ensures { result ≡ specs.total bytes.now }
{
    let mut total = 0;
    let mut i = 0;
    while i < bytes.len() {
        total += bytes[i] as u64;
        i += 1;
    }
    total
}
```

</td><td>

```
fn spike::sum(_0: t1) -> u64 {
    term t0 = u8
    term t1 = core::slice::RefSlice<t0>
    let _1: u64
    let _2: u64
    let _3: usize
    let _4: bool
    let _5: usize
    let _6: usize
    let _7: u64
    let _8: usize
    let _9: u8
    let _10: non_null
    let _12: usize
    let _16: non_null
    _2 = 0:u64
    _3 = 0:usize
    block {
        loop {
            _5 = _3
            _6 = call "core::slice::impl-RefSlice-a-T-3::len"<t0>(_0)
            _4 = lt usize _5, _6
            cond _4 {
                _8 = _3
                _12 = extract _0.0.1
                _10 = extract _0.0.0
                _12 = sub.strict usize _12, _8
                _12 = sub.strict usize _12, 1:usize
                _16 = address_of *(_10: u8).further(_8)
                _9 = load *(_16: u8)
                _7 = cast u8 -> u64 _9
                _2 = add.strict u64 _2, _7
                _3 = add.strict usize _3, 1:usize
            } else {
                exit 1
            }
        }
    }
    _1 = _2
    return _1
}
```

</td><td>

```rust
pub unsafe fn f3_sum(mut _0: T1_RefSlice) -> u64 {
    let mut _1: u64;
    let mut _2: u64;
    let mut _3: usize;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: u64;
    let mut _8: usize;
    let mut _9: u8;
    let mut _10: *mut u8;
    let mut _12: usize;
    let mut _16: *mut u8;
    _2 = 0u64;
    _3 = 0usize;
    'b0: {
        'l1: loop {
            _5 = _3;
            _6 = f4_len(_0);
            _4 = _5 < _6;
            if _4 {
                _8 = _3;
                _12 = _0.f1;
                _10 = _0.f0;
                _12 = rt::Int::sub(_12, _8);
                _12 = rt::Int::sub(_12, 1usize);
                _16 = _10.wrapping_add(_8);
                _9 = _16.read();
                _7 = _9 as u64;
                _2 = rt::Int::add(_2, _7);
                _3 = rt::Int::add(_3, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    _1 = _2;
    return _1;
}
```

</td></tr>
</table>

The proof is [one invariant and one measure](../rattle/spike/proofs/Invariants.antt) for the loop, and [a set of lemmas](../rattle/spike/proofs/Lib.antt) for Rattle's tactic. The MIR on this page leaves out variables that are listed and never used. `rt::Int::sub` is `unchecked_sub` on a 64-bit machine, where a debug build checks it, and aborts on overflow on a 32-bit one.

## A drop flag

`route` moves its packet on only one branch, so its MIR keeps a flag, `_7`, for whether there is still a packet to drop. [The full MIR](../rattle/spike/mir/shown.mir) of all three functions is what Rattle's verdict covers.

```rust
pub fn route(packet: Packet, is_ours: bool, inbox: &mut Vec<Packet>) {
    if is_ours {
        inbox.push(packet);
    }
}
```

```
fn spike::route(_0: t0, _1: bool, _2: non_null) -> unit {
    term t0 = spike::Packet
    term t1 = alloc::alloc::Global
    term t2 = impl "alloc::alloc::impl-Allocator-for-Global"
    term t3 = alloc::vec::Vec<t0, t1, t2>
    term t4 = impl "spike::Packet::impl-Drop"
    let _3: non_null
    let _4: non_null
    let _5: unit
    let _6: t0
    let _7: bool
    let _8: non_null
    let _12: unit
    with_storage _3: t0 {
        _7 = 0:bool
        store *(_3: t0) = _0
        _7 = 1:bool
        cond _1 {
            _4 = address_of *(_2: t3)
            _6 = load *(_3: t0)
            _7 = 0:bool
            _5 = call "alloc::vec::impl-Vec-T-A::push"<t0, t1, t2>(_4, _6)
        }
        cond _7 {
            _8 = address_of *(_3: t0)
            _12 = call "spike::Packet::impl-Drop::drop"(_8)
        }
        _7 = 0:bool
        return 0:unit
    }
}
```

A getter such as `fn width(&self) -> u32` is one load:

```
fn "spike::impl-Rect::width"(_0: non_null) -> u32 {
    term t0 = spike::Rect
    let _1: u32
    _1 = load *(_0: t0).0.0
    return _1
}
```

## What the translator covers

- **Types**: integers, floats, `bool`, pointers, structs, arrays, vectors, enums with their niches, closures and `dyn`.
- **Values**: arithmetic, comparisons, casts, `load`, `store`, addresses, atomics, and [`Mutex`](../rattle/boundary/src/main.rt) with or without a level.
- **Vectors**: [`simd.rs`](../mir2rs-rt/src/simd.rs) has instructions for SSE2, SSSE3, SSE4.1, AVX2, NEON and wasm32's `simd128`, as the compiler's `target-feature`s say, and a loop over the lanes for everything else. A crate can also [pick AVX2 and FMA as it runs](simd.md#avx2-and-fma-in-a-build-for-any-x86-64). `--cfg mir2rs_scalar` leaves only the loops. Each of the six comparisons of `f32` and `f64` lanes is an instruction of its own, as none follows from another where a lane is NaN. For SHA-256 rounds and schedule expansion, the [runtime](../mir2rs-rt/src/rt.rs) checks for SHA-NI on x86-64 or SHA2 on little-endian ARM64 and uses scalar code if the instructions are unavailable. It refuses gathers, masked loads and stores, a lane at an index that varies, and swizzles within blocks.
- **Generics**: one instance for each use, so `Vec`, `Box`, closures and traits work. Instances with the same representation and operations [can share code](#size).
- **wasm32 with `+simd128`** requires a passing [rustc probe](../mir2rs-rt/src/wasm.rs). LLVM 23 in rustc 1.100.1 can [miscompile unsigned right shifts](https://github.com/kixel-ai/snek/issues/887) of `u8` or `u16` when it vectorizes ordinary loops. Even `--cfg mir2rs_scalar` leaves that optimization enabled. Generated Rust and the runtime refuse to compile unless every probe vectorizes and the shifts have zero-extended operands. Drop `+simd128` or upgrade rustc. This [test](../mir2rs/tests/wasm.rs) is independent of [the check on `llc`](mir2llvm.md#for-the-web).
- **Platforms** include 32-bit and 64-bit Rust targets of either byte order, subject to the [layout checks](#target-layouts). ARM64 uses NEON only on little-endian targets.
- **Rust**: 1.91 or newer, and a crate that has the Rust declares none of our `cfg`s. A [test](../mir2rs/tests/lints.rs) runs Clippy on such crates and denies all warnings.
- **Futexes**: Rattle's locks sleep by Linux's own on x86-64 and little-endian ARM64 and ARM, where our tests ran. Elsewhere, and in Miri, 64 condition variables of `std` stand in for them, so a wake may reach threads that wait for another address.
- **Hints**: `#[inline]`, `#[cold]` and `select_unpredictable`, as the Rattle source has them. A crate that Cargo builds [for size](#size) has `#[inline]` for `#[inline(always)]`.

It refuses anything else and names it, such as spawning a thread, files, the network and other system calls, coroutines, foreign functions, and code that needs a copy for each of endlessly many types.

All 26 of [Rattle's first programs](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/tests/first_programs) translate, so `mir2rs` refuses none, and each prints what Rattle expects. Six of them are meant to panic, and those abort.

Some of its rules guard against Rust's own undefined behavior:

- MIR has no aliasing rules, so there are only raw pointers and no references.
- A Rattle `Relaxed` atomic promises more than Rust's, so it becomes `Acquire`, `Release` or `AcqRel`.
- Rattle proved most arithmetic can't overflow, so on 64-bit machines it is `unchecked_add` and the like.
- MIR may point anywhere as long as it doesn't read there, so an address is a `wrapping_add`. An `add` counted no fewer instructions.
- Rattle proved that each float fits the integer it is cast to, so on 64-bit machines it is `to_int_unchecked`. Debug and 32-bit builds check it first and abort.
- Only a variable that might be read before it is written starts as zeros. `rustc` refuses the others if we are wrong.

### Target layouts

The generated crate selects a layout at compile time. Rust must give `u64` and `f64` the same alignment and size. The supported pairs of pointer size and eight-byte scalar alignment, in bytes, are (8, 8), (4, 8) and (4, 4). The last covers i686 Linux and Android. This keeps slices, vectors and plain `#[repr(C)]` structs containing these scalars zero-copy. MIR still aligns 128-bit integers to 16 bytes. A slice of them requires matching Rust alignment.

- On 32-bit x86, the crate requires SSE2 because x87 can round a floating-point result twice.
- A 64-bit atomic operation requires Rust's corresponding atomic type with the same alignment as `u64`. This rules out those operations on i686 Linux and Android. Crates that never use them have no such requirement.
- The pinned compiler accepts only `x86_64-linux` in `#![targets(...)]`. Such a crate requires 64-bit little-endian. The translator refuses unknown targets. A nonzero offset into a static requires its original layout.
- Enum tags, niches and transmutes use native byte order. Rattle's byte conversion routines handle the requested byte order, including when the [scalar SIMD path](../mir2rs-rt/src/simd.rs) runs on big-endian targets.

Rattle's proof covers the 64-bit MIR. The translation, the 32-bit layouts and big-endian execution are [tested](testing.md#which-tests-run-on-32-bits). Until [32-bit core and alloc proofs](https://github.com/kixel-ai/rattle/issues/11) are available, 32-bit `.strict` arithmetic checks for overflow and aborts on failure. Reaching an `unreachable` edge also aborts there, as does making a `NonZero` of zero, so one that MIR writes in place, as through a `&mut [NonZero<usize>; 2]` or in a `Vec` of them, is checked too. The checks cover construction, transmutes into aggregates and typed stores, including stores to the integer field. They follow arrays and the active variant of each enum. A bulk byte operation or a write through an unrelated pointer type carries no destination type from which to find a `NonZero`. A `usize` or `isize` literal or switch key outside the target’s range stops compilation. These target rules apply to `mir2rs` only.

### Size

Private `mir.rs` keeps one statement per line for `snek rs inspect`. It omits indentation and the list of every generic instance that shares a body. `mir.map` records the MIR paths. Unit locals carry no data, so calls that produce them run as statements. Size and alignment queries use constants selected for the [target layout](#target-layouts).

What each crate adds to a `wasm32-wasip1` program at `opt-level = "z"`, in bytes, measured by `just size` with rustc 1.100.1.

| | Translated | Gzipped | Original | Gzipped |
|---|---:|---:|---:|---:|
| [`moq_wire`](../rattle/moq_wire/README.md#wire-codecs) | 437,378 | 153,659 | 1,095,234 | 277,630 |
| [`moq_route`](../rattle/moq_route/README.md#routes) | 835,290 | 256,713 | 941,460 | 344,662 |
| [`wait`](../rattle/wait/README.md#waiting-in-rust), with a channel | 8,004 | 3,630 | 15,989 | 6,038 |
| [`slab`](../rattle/slab/README.md#slabs), its store | 7,268 | 3,315 | 2,909 | 1,286 |

At `"s"`, the translations of `moq_wire`, `moq_route` and `rangemap` add 483,832, 1,001,521 and 53,746 bytes. moq's side of `moq_wire` also describes each message for its fuzzer, so it is larger than it has to be. Both sides of `moq_route` run the scripts that test it, which are part of these sizes.

- **Instances can share storage types and functions at any optimization level.** [`rattle-lower`](../rattle-lower/src/mono/share.rs) compares storage fields, resolved operations and all three layouts before emitting Rust. It splits groups with different callees until the groups stop changing, including recursive calls. Bodies that take function or table addresses, compare types, dispatch through tables or open witnesses stay separate. Each addressed instance keeps its own out-of-line entry, which both the ordinary and AVX2 sets use.
- **32-bit builds can alias functions that ask about different types when the answer varies by ABI but matches across the two types on every ABI.** Queries that give one constant on every target keep their separate type keys. [Sharing those too](https://github.com/kixel-ai/snek/pull/966) saved 2,394 bytes in `moq_route` at `"z"` but added 179 in `wait`, 54 in `slab` and 79 in `moq_wire`. On 64-bit targets, sharing them slowed `moq_route`'s `moved` benchmark by 1.6% on ARM64, so these targets keep one function per type.
- **At `"s"` and `"z"`, `#[inline(always)]` becomes `#[inline]`.** Rattle's `BTreeMap` has it on what each caller would then have a copy of. In wasmtime, moq's codecs then take 18% longer. Level 3 keeps it, also for one crate by `[profile.release.package.NAME]`, and there `swole` counts the same instructions as before, within 0.3%.

A `BTreeMap` still has code of its own for each size of key and value. Checking arithmetic, which Rattle proved only for 64 bits, is another sixth of `moq_wire`.

## What safe Rust can call

`mir2rs` writes a safe function only if a caller can't break what Rattle's proof takes for granted. Otherwise it refuses, and says why:

| In Rattle | In Rust |
|---|---|
| Integers, floats, `&[u8]`, `&mut [u8]`, `&str`, `[u8; 4]`, tuples, `Option`, `Result` | The same. An array's length can be a constant, which Rust sees as its number, but no `const` parameter |
| `&[T; N]` and `&mut [T; N]` of what a slice can have, `&T` and `&mut T` of a number or a `bool` | [The same](#numbers-and-arrays-by-reference), with no copy |
| `NonZero<u32>` and that of any other integer, `Range<u32>` and that of any other number | [The same](#numbers-and-arrays-by-reference), as `core::num::NonZero` and `core::ops::Range` |
| `requires { ... }` | Refused. Take a type that has the condition as an invariant, such as [`Summable`](../rattle/spike/src/main.rt) |
| A public struct whose fields are all `pub`, with no invariant and no destructor of its own | [A Rust struct](#plain-structs) with the same `pub` fields |
| Any other public `Copy` struct | A type with private fields, which only proven code can make, such as its `TryFrom`, whose error can be a type of the crate too |
| `&[T]` and `&mut [T]` of a `Copy` struct or enum that both [lay out in one way](#one-layout) | The same, with no copy |
| A function that gives `&T` of a public struct or enum, or takes a deep shared `&T` of a struct | The same if both [lay it out in one way](#one-layout), and otherwise [a view](#borrowed-views), `TRef<'_>`, with no copy. A deep shared struct input takes `TRef<'_>` too. A `&mut T` of the latter is refused |
| A public `enum` | [A Rust enum](#enums-and-buffers) with the same variants, whose data can be anything in this table but a callback or a reference to one type, number or array. One with an invariant is refused |
| `Vec<T>`, `String`, `&mut Vec<T>`, `&mut String` | [The same](#enums-and-buffers), with no copy if both lay out a `T` in one way |
| `&Option<T>`, `&mut Option<T>` | [The same](#what-lasts-for-one-call), if MIR can read each `Vec` in it where Rust has it. A `&mut Option<T>` moves the value to MIR for the call and writes the updated value back on every return path |
| `&mut (dyn FnMut + Unconditional)`, `&(dyn Fn + Unconditional)` | `&mut dyn FnMut`, `&dyn Fn`. If the callback panics, the process aborts, since Rattle can't unwind. It can take and give any type here by value, but no reference to one type, number or array. A function that could keep it is refused |
| A public struct with `Drop`, its methods, and `&T` and `&mut T` of it | [The same](#owned-types), with private fields |
| A `Copy` struct of plain numbers and `bool`s that `zeroed` names | Also [`zeroed_box` and `zeroed_vec`](#large-values-of-zeros), which make it in place on the heap |
| A public type with neither `Copy` nor `Drop` | Refused, since safe Rust can forget a value |
| `Box`, `Duration` and others of the library | Refused |
| A public type of another Rattle crate | [The same type](#types-of-other-crates), by the rules above |
| The name of a parameter, and each doc comment | [The same](#names-and-docs) |
| `TryFrom` and `From` for a type of the crate | The same. For a type of another crate, export a function that calls it |
| `From` and `TryFrom` for a type of the crate, from one of another crate that no export has | Not written, as Rust has no such type |
| `PartialEq` and `Eq` on an opaque handle | [Numeric or translated equality](#plain-structs) when eligible |
| Any other `impl` of a trait, such as `Display` | Not written, but for the derives of a [plain struct](#plain-structs) or an enum |
| A generic function or a trait whose laws a proof uses | Refused |

```rust
let column = boundary::Column::try_from(5)?; // fails for 8 and above
boundary::mask(column); // 32, with nothing left to check
```

### Enums and buffers

```rust
let mut out = Vec::with_capacity(100); // Rust's block, which proven code fills or grows
boundary::encode(Signal::Span { start: 1, len: 2 }, &mut out);
match boundary::decode(&out)? {
    Signal::Level(level) => use_it(level),
    _ => {}
}
```

- **An enum has no secrets in Rust**, since anyone can make any of its values. So `mir2rs` refuses one with a `ghost` field, an `Owns` or a destructor of its own, and names it. Put an invariant in a struct, which an enum can hold.
- **By value it is converted variant by variant.** Behind a reference, in a slice or in a `Vec` it stays where it is if both [lay it out in one way](#one-layout).
- **A `Vec` or a `String` keeps its block.** Rattle's allocator is Rust's here, and both give it the same size and alignment, so either side can grow or free what the other made. Only a `Vec` of what Rust lays out in its own way, such as a `Vec<String>`, has each element converted, when it crosses by value.

### What lasts for one call

```rust
let mut out = Vec::new();
let event = session.receive(&message, &mut out)?; // an `Event<'a>` that borrows from `message`
out.clear();                                      // and not from `out`
```

- **MIR has a value of its own in place of what Rust lays out in its own way**: what a `&mut` parameter to a `Vec`, a `String` or a struct or enum without [one layout](#one-layout) leads to, and a shallow `&` to one. That moves a few words and copies no block. It is gone after the call. A deep shared `&T` uses a borrowed view, which keeps MIR's value in place.
- **A `&Option<T>` or `&mut Option<T>` gets a value for the call** when `T` can cross without per-element vector conversion, and that value is gone after the call too. A `&mut Option<T>` moves the caller's value into MIR and writes the updated `Option<T>` back on every return path (`None`↔`Some`, in-place updates, early returns, and opaque `Drop` handles, since MIR cannot unwind). A `&Option<Vec<T>>` or `&mut Option<Vec<T>>` whose elements each need conversion is refused by name, as is a `&mut` to that `Vec`.
- **So such a reference can't have a lifetime with a name**, `'static` included, by which a receiver or another argument could keep it. Leave the lifetime out.
- **A result beside one may borrow from another argument**, as in `receive<'a>(&mut self, data: &'a [u8], out: &mut Vec<u8>) -> Result<Event<'a>, Short>`. Each of its lifetimes needs a name, also that of a type such as `Event`, which has to be one of an argument that MIR has as Rust does, and of no argument that it has only for the call. Otherwise the function is refused.
- **Refused, by name:** a deep shared `&Enum` input, a shared reference to something that could change behind it (including `&Option<T>` of an opaque non-`Copy` type), a `&Option<Vec<T>>` or `&mut Option<Vec<T>>` whose elements each need conversion, and a `&mut` whose `Vec` elements would each need conversion. Keep it in an owned type of the crate, which can lend [a view](#borrowed-views).

### Numbers and arrays by reference

```rust
let mut block = [0i16; 16];
boundary::mirrored(&mut block, 5);        // MIR changes this block
let by = NonZero::new(7).ok_or(Error)?;   // Rust checks it once
boundary::reduced(&30, by);               // which divides with nothing left to check
```

- **MIR gets the address**, and the wrapper copies nothing and checks no length, as the type has it. So a function can also give a reference to a part of what it got. The build compares the size and the alignment of the type with MIR's.
- **`&u128` and `&[u128; 4]` don't build for 32-bit ARM**, nor does a slice of them, as Rust aligns a `u128` to 8 bytes there and Rattle to 16.
- **Refused, by name:** an array behind a reference whose elements would need a copy, such as a `String`, an `Option<u32>` or a struct that isn't `Copy`, a reference to a `NonZero`, a `Range`, a tuple or a `char`, and a `Range` of anything but numbers.
- **A `NonZero` has the layout of its integer**, so a slice, a `Vec` or a plain struct of them needs no conversion. One of 128 bits is the exception, as Rust may align it less: a slice or an array reference of them is refused, and a `Vec` of them has each converted. A `Range` has two numbers that move.
- **An `Option` of a `NonZero` is its integer too**, with zero for `None`. Rust promises that, and `mir2rs` checks that MIR has the same. So a struct can have one and keep [one layout](#one-layout), but for one of 128 bits.
- **Only Rust gets these.** A caller in C, Python or JavaScript could pass zero, or too few numbers, so `snek ffi` and the web packages refuse each by its name.

### Plain structs

```rust
let mut message = boundary::Message::new("track", [1, 2, 3, 4]);
message.body = vec![5, 6]; // Rust's block
message.push(7);           // which proven code grows
assert_eq!(message.body, [5, 6, 7]);
let number = message.number();
let shared = std::sync::Arc::new(message);
assert_eq!(shared.number(), number);
```

- **It has nothing to hide**, so anyone can make one, and each binding can make it a record in each language. It derives `Clone`, `Debug`, `PartialEq`, `Eq` and `Hash` where its fields allow that. If Rattle's type has one of these that it doesn't derive, Rust's lacks it, as a derived one could answer differently.
- **Any other struct stays opaque.** If all its fields are `pub`, its doc comment says why.
- **An opaque handle can implement `PartialEq`.** For a `Copy` handle of integers and booleans with derived equality, Rust compares the fields individually and hashes them if no part has a custom `Hash`. Otherwise it calls the [recorded](proving.md#the-package-of-a-crate) Rattle comparison on two shared addresses, which may be the same. Rust adds `Eq` only if Rattle implements it for all lifetimes. This lets a record of handles derive equality while a handle around a float can still compare unequal to itself. Translated comparisons supply no `Hash` and add nothing to [foreign bindings](snek-ffi.md).
- **An opaque handle implements `Debug` by its exported Rust type name alone.** Its private fields never appear in the formatting, and this Rust-only trait does not add an FFI `debug` method.
- **Rust has the fields in Rattle's order** if it can lay out each as MIR does, and would still drop them in the order of the source. Then a `&T`, a `&mut [T]` and a `Vec<T>` need no conversion, and the build checks the size and each offset. Any other struct is converted field by field.

Rattle **proved** the MIR behind these functions, for any value of these types. That the values cross intact is only **tested**: [the same operations](../generated/boundary/tests/crossing.rs) from safe Rust and in Rattle's interpreter agree on [its inputs](../rattle/boundary/mir/cases.txt), on each target [below](testing.md#what-is-tested).

### Large values of zeros

```toml
[rs]
exports = ["codec::impl-State::init", "codec::impl-Path::adapt"]
zeroed = ["codec::State", "codec::Path"]
no-boundary-alloc = true
```

```rust
let mut state = codec::State::zeroed_box(); // a `Box<State>`, and never a `State` on the stack
state.init(48_000);                         // proven code sets what isn't zero
let paths = codec::Path::zeroed_vec(8);     // a `Vec<Path>`, by one allocation
let state = codec::State::try_zeroed_box()?; // returns TryReserveError on OOM
let paths = codec::Path::try_zeroed_vec(8)?; // also fallible
```

A `new()` gives its value by the stack, which a debug build copies more than once. That is too much for a state of hundreds of KiB on a worker's thread, and a template of it in a `static` makes a wasm32 binary as much larger. For each exported type in `zeroed`, `mir2rs` writes these constructors instead. Use `try_zeroed_box` and `try_zeroed_vec` to get `Err(std::collections::TryReserveError)` on allocation failure or capacity overflow. The original constructors can abort on allocation failure or panic on overflow. All four explicitly request heap storage and remain available with `no-boundary-alloc`.

- **Only a type that zeros are surely a value of can be there.** It is a `Copy` struct, and each field is an integer, a float, a `bool`, or an array, a tuple or such a struct of these. MIR says so of private fields too, with each generic argument filled in.
- **Refused, by the path of the field:** a `NonZero`, any enum, `Option` among them, a pointer, a reference, a vector register, a cell, and a type with a lifetime or a destructor of its own. `#[derive(Drop)]` is fine, as it does nothing in a `Copy` struct.
- **Nor can a type or any part of it have an invariant**, a `ghost` field or an `Owns` of its own, even one that zeros would keep, or a number that the compiler knows isn't zero. Nothing here proves that they do.
- **A struct inside it has to be `pub`, in a `pub` module**, since a package has the invariants of public types only.
- **A type isn't there unasked**, as its private fields may mean something that no invariant says. By naming it, the crate says that zeros are fine.
- `snek release` treats removing a type from `zeroed` as a breaking change.

The check and the constructors are **tested** only: [what is refused](../mir2rs/tests/refuse.rs), and [a value of over 512 KiB](../generated/mir2rs_portability/tests/layout.rs) on a thread with a stack of 256 KiB, without optimizations.

### One layout

A `&T`, a `&mut T`, a `&[T]` or a `Vec<T>` needs no conversion if the Rust reference fixes a layout for `T` that is also MIR's. The build checks each size, alignment and offset.

| | Rust's layout | Not if |
|---|---|---|
| Numbers of up to 64 bits, `bool`, `NonZero`, `Option<NonZero>` and arrays of what is here | Their own | |
| A struct of these | `#[repr(C)]`, with the fields in Rattle's order | It has fields without names in another order, or two with a destructor |
| An enum of these | `#[repr(u8)]` or that of another integer, with MIR's numbers for its variants. Each variant is then a `#[repr(C)]` struct that starts with the tag | As above, or Rattle has the tag in a niche, such as that of a `bool`, or it isn't one integer on each target, as before a `u64` |
| A type whose fields are private | A `#[repr(transparent)]` one around MIR's | |

For each exact enum, rustc computes the discriminants again from the same variant declarations without their payloads. A constant assertion compares each one with MIR's tag for that target.

It isn't `#[repr(C, u8)]`, which would put the fields of all variants behind the largest alignment. **An enum that needs one layout can have a `#[repr(u8)]` in Rattle**, which keeps its tag in front. Any other `Option`, a `Result`, a tuple, a `Vec` or a `String` has no layout that Rust promises, and `mir2rs` never reads one as MIR's.

### Borrowed views

```rust
let store: views::Store = filled();
let entry: views::EntryRef<'_> = store.entry(0)?; // the address of MIR's `Entry`
entry.bytes();                                    // `&[u8]`, MIR's block
entry.items().get(3)?.name();                     // `&str`, of one item
entry.number();                                   // a `&self` method, on MIR's own value
let own: views::Entry = entry.to_owned();         // explicitly copy the blocks
let own: views::Entry = entry.try_to_owned()?;    // fallible copy, with partial values dropped
```

- **When a function lends a `T` that Rust lays out in its own way**, such as by `-> Option<&T>` or by taking a shared `&T`, Rust gets a `TRef<'_>` instead. It is one address, `Copy`, and lives as long as the `&T` would, as does all that it gives. A shallow `T` keeps its ordinary `&T` signature.
- **Each field is a method** with the field's name, or `field0` and so on for those without one. It gives a number, an `Option` or a tuple by value, and the rest where it is: `&[E]`, `&str`, `&F` of what has [one layout](#one-layout), and an `FRef` of any other struct. An enum without a block is a copy.
- **A list whose items Rust has in another way**, such as a `Vec<String>` or a `[Option<u16>; 3]`, is an iterator that also has `len` and `get`, and reads an item when you ask for it.
- **The view of an enum with a `Vec` or a `String` is an enum**, whose variants have views of their fields.
- **A `&self` method on a view can also be called on an owned `T` or `Arc<T>`** when the receiver can be [lent for one call](#what-lasts-for-one-call) and its result borrows nothing. For example, `Message::number` borrows the buffers of both `Vec<u8>` and `Vec<Sample>`. The wrapper builds temporary MIR headers on the stack. It neither clones the buffers nor converts their elements.
- **Every vector element must have [one layout](#one-layout) for that loan.** In `Entry.items: Vec<Item>`, an `Item` contains a Rust `String`, so `EntryRef::number` stays on the view. Exporting the method alone fails with the field name and vector type. For a bounded collection, an inline array such as `[Option<Item>; 7]` lets the wrapper borrow each string buffer.
- **`to_owned` copies it all.** It is there if Rust's `T` is `Clone`. `try_to_owned` performs the
  same copy with `try_reserve_exact` for every `Vec` and `String`, returning
  `std::collections::TryReserveError` while dropping any elements already built.
- **Set `[rs] no-boundary-alloc = true` to refuse hidden vector copies.** By default, moving a
  `Vec<T>` across the boundary can allocate another block when the element layouts differ.
  With this flag, translation fails by export or `From`/`TryFrom` impl, parameter or return,
  field and element, even inside an enum or a `Result`. Use an opaque handle, a borrowed
  `TRef<'_>`, or an exact element such as `u8` or a layout-checked `#[repr(C)]` struct.
  Exact vectors transfer their existing blocks. A type used only by reference needs no
  by-value converter. The flag leaves explicit copies and allocations inside MIR unchanged.
- **Refused, by name:** a `&mut T` of such a type, a view of a field that is a `&mut [T]`, a field with the name of a method, and a `&'a self` whose `'a` is also the type's.

Rattle's `fallible_allocations` proofs cover 64-bit MIR only. The Rust translation, runtime,
refusals and fallible helpers are **tested only**. The [view](../generated/views/tests/oom.rs)
and [zeroed constructor](../generated/mir2rs_portability/tests/oom.rs) tests fail each allocation
in turn and check that partial results are freed on native Rust, wasm32 and Miri.

That a view reads the right place is **tested**: [safe Rust reads each field](../generated/views/tests/views.rs) of [`views`](../rattle/views) and gets what Rattle's interpreter got, also on wasm32, with AddressSanitizer, and in Miri for x86-64, i686 and big-endian s390x.

### Types of other crates

```rust
let weight = boundary::weighed(1_200)?; // a `parcel::Weight`, whose invariant `parcel` declares
boundary::price(weight);
```

- **The crate that declares a type says what it is**: its fields, its docs, and whether it has an invariant or a destructor.
- **It is one type in each generated crate that uses it.** Two generated crates each have their own, which Rust doesn't mix. [A library of several crates](snek-ffi.md#a-library-of-several-crates) is one generated crate, so there they share it.
- **An alias stands for the type behind it**, as Rattle's compiler resolves it, also if it takes arguments: `Result<Route>` of [`aliases.rt`](../rattle/boundary/src/aliases.rt) is a `Result<Route, (u16, bool)>` in Rust. So does a callback that takes one. What we refuse of a type, we refuse behind an alias too, by its own name: `Raw` there is a `*const u8`.
- **Refused, by name:** a type of a crate that a [stand-in](#stand-ins) replaces, one with generic arguments, one that its crate doesn't make public, and two types with one name in one module of a generated crate, unless [`[rs.types]`](#types-of-one-name) gives them others.

### Types of one name

`api.rs` is flat, so `node::Op` and `tap::Op` would both be `Op`. `mir2rs` refuses them until the crate's `snek.toml` says what to call them:

```toml
[rs.types]
"lite08_cases::node::Op" = "NodeOp"
"lite08_cases::tap::Op" = "TapOp"
```

- **Every place has the new name**: signatures, methods, fields, conversions and callbacks, and [the foreign bindings](snek-ffi.md) of `snek ffi`, but not JavaScript's, which keep Rattle's paths in Node and on the web. Rattle's source, its MIR and its proof keep theirs, and the doc comment of the type still says its path. That the names are right is only **tested**.
- **A name starts with an uppercase ASCII letter**, and has only ASCII letters, digits and `_`. One that the generated Rust uses for something else is refused, such as `Option`, and so is one that another type or export of the module has. If either name comes from `[rs.types]`, no type can be called `TRef` beside a `T`, since that is what [a borrow of `T`](#borrowed-views) is called. Each foreign language refuses more by itself, such as `Handle` in Kotlin.
- **A path has to be that of a public type**, of this crate or of one that it uses, and some export has to use it. A build of only a part of the exports skips the names that it has no type for, but still refuses a path that no public type has.
- **In [a library of several crates](snek-ffi.md#a-library-of-several-crates)**, each crate's `[rs.types]` counts for all of them, so two that call one type differently are refused. Types in different modules can share a name.
- **Changing a name breaks callers.** `cargo-semver-checks` in `snek release` finds that in the Rust, and `snek ffi publish` compares the names too. `snek-semver` by itself compares only Rattle's own paths.

### Names and docs

- **A parameter keeps its name**, since Python and TypeScript show it. One without a plain name is refused: a pattern, `_`, `__` or `r#type`.
- **A name that another language reserves gets changed by its binding**, never by `mir2rs`. TypeScript has `isWhole` for `is_whole`. C and Python put `_` behind a reserved word.
- **Doc comments go along**, on functions, types, fields and variants. Code in them is marked as text, since it is Rattle's and Rust would run it as a test. A line on what Rattle proved follows.
- **[The package](proving.md#the-package-of-a-crate) says which functions end**, with `is_total` for each that `#[total]` or its crate's `#![total]` has Rattle prove. That is false for one that only ends under a condition (`total_if`), or that is `#[partial]`. The function's doc comment in Rust says it too.

### Owned types

`Drop` in Rust calls the destructor that Rattle proved, which also drops what the value holds:

```rust
let vault = boundary::Vault::new(); // a `Mutex<Vec<u64>>` in Rattle
std::thread::scope(|scope| {
    for amount in 0..4 {
        let vault = &vault;
        scope.spawn(move || vault.deposit(amount)); // it is `Sync`
    }
}); // `vault` is freed at the end of its scope
```

| Claim | How we know |
|---|---|
| A destructor and each method have no undefined behavior, on any value that proven code made | **Proven** by Rattle, about their MIR |
| Forgetting a value is safe | Rattle's own `forget` is a safe function of any type, so its proofs allow that |
| A type is `Send` or `Sync` where Rust says so | By Rattle's compiler, from the type's fields. An `unsafe impl` of it is **proven**. A type that gets neither from there has neither in Rust |
| `mirtext` copies that, and what each reference leads to, from [the compiler's file](../rattle/mirtext/src/checked.rt), and `mir2rs` writes the right wrapper | **Tested**: the same operations [from safe Rust](../generated/boundary/tests/owned.rs) and in Rattle's interpreter agree on [its inputs](../rattle/boundary/mir/cases.txt), with threads, and for leaks and double frees |
| A lifetime of an opaque type varies as [the package](proving.md#the-package-of-a-crate) says | Rattle's logic has that variance **proven**, for 64-bit MIR. That Rust's type varies no more is **tested**: [rustc takes or refuses each kind](../mir2rs/tests/variance.rs) |
| Opaque comparisons agree with Rattle, including aliased borrows and NaNs | **Tested** by [interpreter replay](../generated/mir2rs_portability/tests/equality.rs) and [Rust trait bounds](../mir2rs/tests/equality.rs) |
| An opaque handle's `Debug` output contains only its exported Rust type name | **Tested**: [mir2rs's boundary tests](../mir2rs/tests/refuse.rs) cover aliases, lifetimes and values containing opaque fields. [snek-ffi's collector test](../snek-ffi/src/collect/test.rs) checks that its API is unchanged |
| An opaque type is `RefUnwindSafe` only if nothing that it owns can change through a `&` | **Tested**: [a walk of its MIR](../rattle-ir/src/unwind.rs), and [rustc takes or refuses each kind](../mir2rs/tests/unwind.rs) |

A panic of Rust's own between two calls can leave a value half changed only if a `&` can change it. So `mir2rs` gives a type with a destructor `RefUnwindSafe`, and `catch_unwind` takes a borrow of one, if no field has any of these, however deep:

- An `UnsafeCell`, which `Cell`, `RefCell`, `Mutex`, `RwLock`, `OnceLock` and the atomics have, or an `Rc`, an `Arc` or a `dyn`.
- A pointer, a function or a reference to one value. MIR has the same address for a `&u32` and a `&Cell<u32>`, so it refuses both. `&[T]` and `&str` are fine, and so are the library's `Box`, `Vec`, `String`, `VecDeque`, maps and sets, if their elements, allocators and hashers are.
- A public or private type with an `Owns` of its own, or a type that holds itself.

A private field can take it away, so `snek-semver` calls that `lost RefUnwindSafe`, which is breaking for `snek release`. `snek ffi` ignores it, as no other language can see it.

A `Reader<'a>` that shares what it borrows can stand for one of a shorter borrow, as a `&'a [u8]` can:

```rust
fn left<'a>(readers: [&Reader<'a>; 2]) -> [&'a [u8]; 2] {
    readers.map(Reader::rest)
}
left([&long.reader(), &short.reader()]); // both have the shorter lifetime here
```

- **Each lifetime has its own rule**, which `mir2rs` writes as a `PhantomData`: `&'a ()` for one that may get shorter, `fn(&'a ())` for one that may get longer, and `fn(&'a ()) -> &'a ()` for one that may do neither. Nothing in `snek.toml` changes it.
- **Many can do neither**: one inside a `Cell` or behind a `&mut`, and each of a type that may hold a function pointer. A private `&'a T` counts as one, until [the compiler tells them apart](https://github.com/kixel-ai/rattle/issues/149). A private `&'a [T]` doesn't.
- **What it borrows must still outlive it**, even if nothing uses it again, since its destructor may read that.

### Stand-ins

A crate can use another that only its proof needs in Rattle. [`boundary`](../rattle/boundary/snek.toml) is proven with [`rattle/clock`](../rattle/clock) and [`rattle/codec`](../rattle/codec), and runs with [`stand-ins`](../stand-ins/src/lib.rs): `kio`'s clock, and Rust that works on buffers, as a cipher or a compressor does. [`kuic_connection`](../rattle/kuic_connection/README.md#a-connection-for-rust) takes its TLS that way.

```rust
pub fn write_hex(bytes: &[u8], out: &mut [u8]) -> Result<usize, usize>
```

A stand-in takes numbers, `bool`, `&[u8]`, `&mut [u8]`, `String`, and arrays, tuples, `Vec`, `Option` and `Result` of what isn't a slice. It gives the same but a slice, as nothing says how long that lives. A pointer, a float or a type of a crate is refused by name.

**The MIR stays proven, and the Rust is `conditional`.** Rattle proves the crate against the Rattle crate in `deps`. The Rust runs a module that nothing proves in its place, so it is as good as that module: only tested, and `conditional (stand-ins.axioms)` in the comments of the generated Rust, in `snek prove` and in `snek status`.

**`stand-ins.axioms` has what that module is trusted to keep**, beside the `snek.toml`, [as `boundary`'s does](../rattle/boundary/stand-ins.axioms). It has the declaration of each function that the exports reach in the replaced crate, with its `#[total]`, `requires` and `ensures`, and a `// Why:` for each that says why the Rust keeps it. `mir2rs`, `snek rs` and `snek prove` compare it with the package, and print the whole text where it differs. So a new contract, or another function that the exports reach, builds no Rust until someone has read it. That compares text, and checks nothing of the module.

These are refused by name:

- a stand-in for `core`, `alloc`, `std` or the crate itself
- a value that isn't the path of a Rust module, such as `stand_ins::clock`
- a stand-in that replaces no function
- a function without a declaration in the package, such as a trait's method or what a macro makes

**`model-only = true` in a crate's `snek.toml` says that its bodies are only for proofs**, as those of [`kuic_provider`](../rattle/kuic_provider/snek.toml), which give zeros and plaintext. `mir2rs` and `mir2llvm` refuse a program that reaches one of its functions, unless a stand-in replaces it. So a forgotten stand-in can't ship them. Rattle's own binaries and the interpreter still run them, for tests.
