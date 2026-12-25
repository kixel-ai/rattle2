# Straight to TypeScript

<!-- proven: js_std collections -->
| Claim | How we know |
|---|---|
| [`mir2js`](#straight-to-typescript) translates MIR to TypeScript without WebAssembly | **Tested**, [in detail](#straight-to-typescript), against Rattle's interpreter and `mir2rs` |
| [`js_std`](../rattle/js_std), Rattle's `Vec` and `String` for that TypeScript, does what its contracts say. [`collections`](../rattle/collections), a test, never panics | **Proven** by Rattle, about their MIR |
<!-- /proven -->

`just js varint` has [`mir2js`](../mir2js/src/lib.rs) translate a crate's MIR to strict TypeScript, with no WebAssembly. It takes [MoQ's proven cores](#moqs-cores-and-their-maps), [`moq_json`](../rattle/moq_json/README.md#json-tracks), [`moq_msf`](../rattle/moq_msf/README.md#msf-catalogs), `spike`, `varint`, `comb`, `kuic_base` and most of `boundary`. **Nothing ships it.**

It writes two packages side by side: the crate's, and `js_std`, which every crate's package imports. That one has the runtime and what [`rattle/js_std`](../rattle/js_std/src/main.rt) exports of Rattle's `Vec` and `String`.

```ts
import { cut } from "./boundary/index.ts";
import { type Vec, Vec_u8_from_js, Vec_u8_push, Vec_u8_to_js } from "./js_std/index.ts";

const all: Vec<"u8"> = Vec_u8_from_js(Uint8Array.of(1, 2)); // a copy, which you ask for
Vec_u8_push(all, 3);
const [isCut, rest] = cut(all, 1); // boundary takes js_std's Vec as it is, and gives one
if (rest !== undefined) console.log(isCut, Vec_u8_to_js(all), Vec_u8_to_js(rest)); // 1, [1], [2, 3]
```

| | How we know |
|---|---|
| The MIR does what its contracts say, `js_std`'s too | **Proven** by Rattle |
| The TypeScript does what the MIR says | **Tested**, in Node, Bun and headless Chromium. For each export that isn't refused, it gives what Rattle's interpreter gave on [each call that it recorded](../rattle/js_std/mir/calls.txt) and each input. In Node a debug build does too, which also checks what `mir2js` took for granted. In Node and Bun it also gives what `mir2rs`'s Rust gives on 2,000 random inputs for each function that takes bytes, on [every operator with every type](../mir2js/tests/programs.rs), and on [programs about memory](../mir2js/tests/run/memory.mir) and [about ranges](../mir2js/tests/run/bounds.mir) |
| A `Vec` and a `String` go between two packages of one bundle, and to JavaScript's own values and back | **Tested**, by [one program](../mir2js/tests/packages.ts) in all three engines. No proof is about the conversions |
| Integers past 2^53 | **Tested** against `BigInt`, on [every pair of numbers where a limb or a type ends](../mir2js/tests/wide.mjs) |
| It refuses what it can't translate | **Tested**, [each construct by its name](../mir2js/tests/refuse.rs) |
| `tsc --strict` accepts it, and only its [runtime](../mir2js/runtime/rs.ts) has a cast | **Tested** |
| `mirtext`, TypeScript, the bundler and the engine | Trusted |

- **Memory:** a block is a JavaScript array with a number, a boolean or another block in each slot, and a pointer is a block and an index. MIR's pointers have no type, so `mir2js` finds what each leads to, and refuses one that leads to two types or steps by another type than its memory has. It trusts that a pointer to a field never goes on to the next field.
- **Rattle's `Vec`, `String`, `Box`, `Rc`, `Arc`, `BTreeMap` and `BTreeSet` are translated too,** as `mir2rs` does it, so their proofs count here as well. By hand are only:
  - the heap below them, and one function that skips ahead in ASCII text, which answers that it skipped nothing.
  - [twelve functions of MIR](../rattle-ir/src/typed/instead.mir) in place of Rattle's own. A block has slots of one type, so a map's node gets one for its keys and one for its values. Its entries shift in one move, as JavaScript has no vector registers. Each function has to keep the contract of Rattle's, and only tests say that it does. `mir2js` refuses a program in which Rattle's own has changed.
- **An atomic is a plain slot,** since a module has one thread. Whatever waits for another thread is refused.
- **A vector is an array of its lanes, and an operator a loop over them.** That is 10 to 20 times slower than a loop over the bytes, so nothing is won by it here. Up to 16 lanes are an array literal, which is 1.5 times as fast as a typed array in V8 and half as fast in Bun. More are a typed array.
- **Functions with the same text become one,** also those that call themselves or each other. Rattle's generic code has many, and `moq_route` shrinks from some 24,600 functions to 10,490 by that.
- **Integers** of 64 and 128 bits, `usize` too, are plain numbers up to 2^53 and an object of 32-bit limbs above. The runtime for that is rust2's. An operator on two of them has to look at both, unless [the MIR says](../mir2js/src/bounds.rs) that they are always plain. Then it is JavaScript's own:
  - Integers of up to 32 bits and constants, whatever they are cast to.
  - The length of a slice or a `Vec`, since no JavaScript array has more. One of a type without size, such as `()`, can be longer. The output looks at each length that a caller gives or that it reads from memory, and throws past 2^48.
  - An index that the program has used, since Rattle proved that it is in the block.
  - A difference that Rattle proved not to wrap, and what a test leaves, such as `i` where `i < n` holds.
  - The result of an operator on those, if their ranges leave it no room for 2^53, and what every caller gives a function.
  - Anything else goes to the runtime. A debug build checks each range.
- **An export trusts its caller.** It takes a slice as its array, start and length, and gives the parts of a struct as a list. Nothing checks a number's range. There is no `.d.ts` in a caller's terms yet, and [the quest for Node](../quest/m13/ffi-node-and-react-native.md) writes it.
- **An export converts nothing, and its types don't say where that matters:**
  - Text in a `&str` is its UTF-8 bytes, which `RattleString_as_str` gives.
  - An integer of 2^53 or more has to be the object of limbs, which `u64_from_js` makes of a `bigint`. A plain number that large is accepted too, and then compares as less than every such object.
  - An array that Rattle takes or gives by value is shared and not copied, so whoever changes it later changes the other's too.
  - Any typed array is accepted as a slice, and one of a narrower type cuts what is stored there.
- **A panic** is one `throw`. Rattle doesn't unwind, so the module can't be used after it.
- **It refuses** `dyn`, pointers to functions, locks and what else needs a second thread, thread locals, comparisons and fills of anything but bytes, floats made of their bits, addresses as numbers, and what no crate of ours does with a vector. Nor does it take a function that its crate only declares, as [the definition that the program has may be a model](../rattle/c_abi_models). JavaScript proves nothing, so it gets no export with a `requires` or a linear type. There is no `HashMap`, whose table fills words that it reads as bytes. Each crate's `[js]` lists [the exports that this rules out](../rattle/boundary/snek.toml) as `refused`, and [a test](../mir2js/tests/crates.rs) checks why. `moq_msf` also refuses `fits`, which would translate, but which the interpreter never ran.
- **Some exports are called by a script.** `moq_msf`'s own cases make floats of their bits, and `moq_json`'s never call four functions that only a caller needs. So [`msf.mjs`](../mir2js/tests/msf.mjs) and [`json.mjs`](../mir2js/tests/json.mjs) take the same steps by the exports, and have to give what the interpreter gave.
- **Text has one `TextEncoder` and one `TextDecoder`** for all calls, as `workerd` keeps the memory of each one: 75 MB over 200,000 calls. [A test](../mir2js/tests/text.mjs) counts them.

## Rattle's values in JavaScript

- **A `Vec<u8>` is a `Vec<"u8">`, and a `String` is a `RattleString`.** Each is a class of its own, which TypeScript tells from an array, a string and a `Vec` of anything else. A reference to one, which only functions give, is a `VecRef` or a `RattleStringRef`, or a `VecRefMut` or a `RattleStringRefMut` if Rattle's is a `&mut`. TypeScript refuses a change through one of the first two. In an `Option` or a `Result` it is `undefined` unless the variant's number, which comes before it, says that it is there.
- **The functions are named after the type:** `Vec_u8_push`, `Vec_f32_len`, `RattleString_push_str`. `js_std` has those of a `Vec` for each number and for `String`. For an element that is `Copy` there is `get`, which gives its fields, and for any other one `at`, which gives a reference.
- **Each package has those of any other `Vec` that its exports take or give,** translated from Rattle's own like the rest: `Vec_Shelf_push`, `Vec_Tuple2_u16_bool_push`, `Vec_Vec_u8_push`. The struct may be another crate's. If two packages have a `Vec` of the same one, it goes from one into the other. Each has its own copy of the functions, 240 to 1,260 gzipped bytes of a whole package. TypeScript tells two structs of one name apart by their whole path, as in `Vec<"track_demand::demand::Range">`, and so do the functions' names in a package that has both. A `Vec` of anything but numbers, `String`, structs, enums, and an `Option`, a `Result`, a tuple, an array or a `Vec` of those is refused, by name. So is one of a generic struct.
- **A call that takes a value by value empties it.** Any later use throws. **A stale reference isn't seen:** a `VecRef`, a slice or a view is only valid until the `Vec` changes, as in Rattle, but here nothing checks it.
- **Each conversion is a call that you write:**

| Call | What it costs |
|---|---|
| `Vec_u8_from_js(array)`, `Vec_u8_to_js(vec)` | A copy. Also for the other types that have a typed array |
| `Vec_u8_from_js_owned(array)` | Nothing. The array is the `Vec`'s from then on |
| `Vec_u8_view_js(vec)` | Nothing. It is what the `Vec` has now, and writing there changes that |
| `RattleString_from_js(text)`, `RattleString_to_js(string)` | An encoding or a decoding. The first throws for half of a surrogate pair |
| `u64_from_js(bigint)`, `u64_to_js(integer)` | A `BigInt`. The first throws for one that isn't a `u64`. Also for `usize`, `i64`, `isize`, `u128` and `i128` |

- A `Vec` of floats takes no NaN, since a float of Rattle's is never one. Nothing looks at what you write to a view.
- **One version of `js_std` for all.** The names in its `link.ts` end in a hash of everything in there, and each package takes at least one, so a page that has packages of two versions doesn't load, instead of mixing them. Generate all packages with one commit: if two of them share a third crate's struct, nothing checks that both have the same version of it.
- A `Vec` of 64-bit integers has no call for a whole array, and none for its slice as a `BigUint64Array`, since its block is a plain array.

## MoQ's cores and their maps

These are whole packages, minified and gzipped, with the runtime and `js_std`. A page that calls less gets less.

| | Exports | Calls and inputs that are compared | Bytes | without its maps |
|---|---|---|---|---|
| `slab` | 37 | 53 and 406 | 29,793 | |
| `moq_mux_core` | 74 | 138 and 4,720 | 54,856 | 41,367 |
| `moq_auth` | 47 | 106 and 12,930 | 107,807 | 98,666 |
| `moq_track` | 82 | 108 and 4,470 | 239,837 | 187,400 |
| `qmux` | 54 | 924 inputs of 2 exports | 275,137 | 191,162 |
| `moq_wire` | 44 | 467 and 39,776 | 602,271 | 538,507 |
| `moq_route` | 60 | 235 and 1,000 | 782,692 | 367,283 |

- **The interpreter recorded no single calls of `qmux`,** only two scripts. The other 52 exports pass `tsc`, and nothing has called them yet.
- **The functions for a `Vec` of a struct, such as `Vec_Range_push`, are only type-checked** in these packages. They are translated from the same MIR as `Vec_u8_push`, which is compared with the interpreter, and [tests](../mir2js/tests/packages.ts) call those of `boundary`.
- **Not compared with `moq/js` yet,** nor timed.
- **We kept Rattle's own `BTreeMap`,** and didn't replace it by the B-tree that rust2 has for TypeScript. [`collections`](../rattle/collections/src/maps.rt) has the same scripts on both. With 1,000 entries, `mir2js/bench/maps.py` gives, in nanoseconds for each entry:

| Rattle's / rust2's | insert | look up | two ranges | iterate | remove |
|---|---|---|---|---|---|
| V8, keys are `u64` | 1,088 / 142 | 675 / 95 | 2,982 / 340 | 111 / 20 | 900 / 105 |
| V8, `(i64, u64)` | 1,080 / 196 | 762 / 164 | 3,074 / 479 | 112 / 31 | 887 / 175 |
| V8, `String` | 1,930 / 502 | 1,426 / 488 | 5,315 / 1,261 | 391 / 43 | 1,542 / 514 |
| Bun, `u64` | 2,361 / 159 | 996 / 114 | 5,391 / 310 | 126 / 17 | 1,657 / 130 |
| Bun, `(i64, u64)` | 2,089 / 204 | 851 / 183 | 4,207 / 446 | 131 / 20 | 1,208 / 184 |
| Bun, `String` | 4,114 / 384 | 2,505 / 383 | 9,526 / 803 | 466 / 32 | 3,132 / 378 |

- So Rattle's is 3 to 18 times slower, but a call takes microseconds, and a client makes few of them for a frame. rust2's is at its best here, with keys and values as JavaScript has them. It would need a function of ours for each of the 72 that these crates call, for keys, references, iterators and drops as Rattle has them, and every one to trust.
- The time goes to many small functions that give several values in an array, as in all other code here. The bytes go to one copy of the map for each layout of a key and a value, of which `moq_route` has 74.

## How fast and how large

`just js-bench` compares it with the WebAssembly of `mir2rs` at `opt-level = 3`, and with the varints that people wrote for [`moq/js`](https://github.com/moq-dev/moq/blob/e0c7a57fbdca1d71c3e7b57f670f848f2e3d18a5/js/net/src/varint.ts). These are the ranges of five short runs, each of which gives its fastest sample, with a load of 5 on 24 threads.

| In V8 (Node) | `mir2js` | WebAssembly | `moq/js` |
|---|---|---|---|
| `varint` reads a number | 28 to 29 ns | 10 ns | 34 ns |
| `varint` reads one and gives what is left | 26 to 29 ns | 11 to 12 ns | 32 to 35 ns |
| `varint` says how long a number is | 22 to 23 ns | 9 ns | 6 ns |
| `varint` writes a number, and hashes the bytes with 64-bit products | 278 to 286 ns | 11 to 12 ns | |
| `comb` filters 960 samples | 4.7 µs | 0.86 µs | |

| In Bun | `mir2js` | WebAssembly | `moq/js` |
|---|---|---|---|
| `varint` reads a number | 27 to 31 ns | 12 ns | 48 to 52 ns |
| `varint` reads one and gives what is left | 28 to 32 ns | 12 to 13 ns | 48 to 52 ns |
| `varint` says how long a number is | 23 to 25 ns | 10 to 11 ns | 5 to 6 ns |
| `varint` writes a number, and hashes the bytes with 64-bit products | 306 to 321 ns | 12 ns | |
| `comb` filters 960 samples | 5.9 to 6.6 µs | 0.89 to 0.90 µs | |

| Bytes, minified and gzipped | `mir2js` | WebAssembly, `opt-level = "z"` | `moq/js` |
|---|---|---|---|
| `varint` | 5,208 | 14,255 | |
| `varint` without the function that hashes | 3,408 | | 1,065 |
| `comb` | 2,641 | 14,562 | |
| `spike` | 1,340 | refused | |
| what `boundary` exports | 29,237 | | |
| what `kuic_base` exports, with a `BTreeMap` | 37,972 | | |
| those five on one page | 66,944 | | |
| `js_std`: bytes and text, from JavaScript and back | 1,018 | | |
| all of `js_std` | 9,070 | | |

- Most of the WebAssembly is the part of Rust's `std` that reports a panic, and it still needs JavaScript to call it, which isn't counted. Nor is what a friendlier API would add to `mir2js`.
- `moq/js` returns a `bigint` for a number that it reads, and only reads QUIC's form here, where ours looks at a byte for the form first.
- **What ranges won,** timed side by side with [the spike](https://github.com/kixel-ai/rattle2/pull/185): in V8, `comb` takes 4.7 µs instead of 16.5, reading a varint 26 ns instead of 54, and hashing 280 instead of 338. Bun gains 13 to 36%. Nothing got slower. What is left in `varint` is real 64-bit arithmetic.
- **What sharing costs a page with one crate:** `boundary` grew by 2,718 bytes (10%) and `kuic_base` by 1,004 (7%). Of that, 2,003 and 834 bytes are the functions for a `Vec` of their structs, which a bundler drops if the page doesn't call them. The rest is what makes and opens the classes. `comb` grew by 49 bytes for its ranges, and `varint` and `spike` shrank. It costs no time.
- **What it saves:** the five crates together take 6% less than before, as they have one `Vec`.

**Is it worth going on?** Yes for protocol code, and no for loops over samples:

- **Size** is why. `varint` takes 37% of what it does as WebAssembly and `comb` 18%, and both load like any other module.
- **Speed** is enough for messages and headers. Reading a varint is no slower than handwritten JavaScript, in V8 and in Bun. WebAssembly is three times faster still.
- `comb` is 5 times slower than WebAssembly in V8, so a codec stays there.
