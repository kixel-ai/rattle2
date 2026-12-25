# Straight to WebAssembly GC

<!-- proven -->
| Claim | How we know |
|---|---|
| [`mir2wasmgc`](#straight-to-webassembly-gc), a prototype, translates MIR to WebAssembly that has the engine collect its garbage | **Tested**, [in detail](#straight-to-webassembly-gc), against Rattle's interpreter and `mir2rs` |
<!-- /proven -->

[`mir2wasmgc`](../mir2wasmgc/src/lib.rs) is a prototype that writes WebAssembly whose structs and arrays the engine's own garbage collector frees, from the same MIR and with the same [frontend](../rattle-ir/src/typed) as `mir2js`. **Nothing ships it.** It was made to pick what the web gets of MoQ's cores.

**Go, in place of `mir2js`:** MoQ's two cores take half of the bytes or less and a tenth of the time, also in Bun, whose JavaScriptCore is Safari's. What keeps `mir2js` ahead is a call that does next to nothing: reading one varint out of a `Uint8Array` costs 75 to 112 ns, and 41 to 51 in TypeScript, as the bytes are copied first.

| | How we know |
|---|---|
| The MIR does what its contracts say | **Proven** by Rattle |
| The module does what the MIR says | **Tested**, in Node, Bun and headless Chromium: each export of `varint`, `comb`, `moq_auth`, `moq_wire`, and of `collections` but two, gives what Rattle's interpreter gave on every call and input that it recorded. It also gives what `mir2rs`'s Rust gives on random inputs, for [every operator with every type](../mir2wasmgc/tests/programs.rs) and [programs about memory](../mir2js/tests/run/memory.mir) |
| So does a module that a host only gives arrays, and one without the destructors that only free memory | **Tested**, on the same |
| `instead.mir` does what Rattle's own functions do, and `wasm-opt` changes nothing | **Tested**, the latter only [as it is timed](../mir2wasmgc/bench/run.py), on the answers of what it times |
| It refuses what it can't translate | **Tested**, [each construct by its name](../mir2wasmgc/tests/refuse.rs) |
| `mirtext` and the engine | Trusted |

- **Two memories:** all that a program allocates is the garbage collector's, so there is no allocator to ship and nothing to free by hand. Only a slice of numbers that a host lends for a call is in a linear memory, where [`Lender`](../mir2wasmgc/glue.mjs) copies it. A `pure` module takes an array of the garbage collector's there, and has no linear memory.
- **A slice is on one of the two.** A function that has one from the host and one of its own in the same place, as `moq_wire` does with `ietf`'s, gets a copy of the host's, and copies a `&mut` one back.
- **Lengths:** Rattle proves an index less than a length of 64 bits, and WebAssembly's arrays count in 32. So a longer allocation than 2^31 - 1 fails, as Rattle lets one, and a longer slice from a host traps.
- **A NaN loses the bits that say which it is,** once a program looks at them.
- **It refuses** `HashMap`, whose table has two types in one block, `CompareExchange` and with it `Arc::get_mut`, `Wait` and `Wake`, addresses as numbers, comparisons and fills of anything but bytes, `dyn`, pointers to functions, thread locals, arithmetic on `i128` and some of it on `u128`, a float's remainder, `mul_add`, and vectors of any size but 16 to 64 bytes.

`just gc-bench` measures these on an ARM server that others share, and stops if any two answers differ. The gzipped bytes are with the JavaScript to load each, of the exports that all kinds have. Those of `mir2rs` have no JavaScript for its objects yet, and those need a `free`.

| | `mir2js` | `mir2rs`, `-Oz` / `-O3` | V0 | V1 | V0, `-Oz` / `-O3` | V1, `-Oz` / `-O3` | pure V1, `-O3` |
|---|---:|---:|---:|---:|---:|---:|---:|
| `varint` | 5,208 | 13,500 / 13,362 | 1,900 | 1,900 | 1,225 / 1,166 | 1,225 / 1,166 | 1,246 |
| `comb` | 2,641 | 13,818 / 13,455 | 1,577 | 1,577 | 1,406 / 1,409 | 1,406 / 1,409 | 1,468 |
| `moq_auth` | 106,747 | 45,519 / 55,571 | 92,593 | 87,505 | 58,242 / 54,292 | 55,169 / 51,446 | 48,499 |
| `moq_wire` | 539,909 | 156,795 / 222,569 | 419,916 | 399,040 | 267,506 / 260,404 | 257,101 / 250,817 | 240,757 |
| `moq_wire`, all exports | 601,669 | | 443,261 | 421,668 | 292,354 / 285,111 | 281,336 / 274,607 | 263,189 |

V0 is as translated. V1 leaves out each destructor that only frees memory, a rule that no proof covers. V2 is either after `wasm-opt`.

| Node / Bun / Chromium | `mir2js` | `mir2rs`, `-O3` | V0 | V1, `-O3` | pure V1, `-O3` |
|---|---:|---:|---:|---:|---:|
| `moq_auth`, its cases, ms | 262 / 363 / 197 | 8.4 / 8.0 / 7.8 | 27 / 28 / 24 | 19 / 21 / 17 | 26 / 40 / 20 |
| `moq_wire`, its cases, ms | 1,633 / 2,154 / 1,217 | 34 / 31 / 30 | 163 / 164 / 143 | 131 / 134 / 119 | 143 / 176 / 127 |
| `comb`, 960 samples, µs | 9.1 / 10.7 / 9.0 | 2.2 / 2.6 / 2.2 | 2.1 / 2.9 / 2.1 | 2.1 / 2.7 / 2.1 | 2.2 / 2.9 / 2.1 |
| `varint::value`, bytes in place, ns | 51 / 51 / 41 | 25 / 64 / 29 | 26 / 65 / 30 | 25 / 64 / 29 | 41 / 85 / 30 |
| and from a `Uint8Array`, ns | 50 / 50 / 41 | 80 / 79 / 76 | 82 / 113 / 78 | 79 / 112 / 75 | 282 / 882 / 111 |
| `BTreeMap<u64, u64>`, ns for a key | 1,376 / 2,126 / 1,383 | | 108 / 106 / 110 | 83 / 72 / 78 | 83 / 71 / 78 |

Bytes from a `Uint8Array` into a module, in ns:

| Node / Bun / Chromium | 10 B | 200 B | 3.8 kB | 64 kB |
|---|---:|---:|---:|---:|
| Hybrid, one `set` | 56 / 45 / 44 | 61 / 51 / 52 | 94 / 84 / 88 | 752 / 705 / 717 |
| Pure, through a linear memory | 70 / 58 / 58 | 192 / 208 / 164 | 2,434 / 2,579 / 2,106 | 41,645 / 45,832 / 35,122 |
| Pure, a call for each byte | 226 / 811 / 84 | 4,759 / 15,994 / 1,892 | 89,891 / 285,912 / 35,122 | 1.5 / 5.3 / 0.6 ms |

- **The linear memory earns its place.** JavaScript has no way to copy a whole array into the garbage collector's, so pure modules pay up to 65 times as much for the copy.
- **JavaScriptCore doesn't fall behind V8** where the garbage collector is used. An `array.copy` of 64 kB takes 0.71 µs there and 1.3 in V8, a read behind a `ref.cast` 1.5 and 1.3 times one without, and maps the same in both.
- **What was planned and isn't built, so these numbers aren't of it:**
  - An enum was to be a WebAssembly struct with a subtype for each variant, and `Option<Box<T>>` a reference that may be null. Here each is a tag and slots that the variants share, in locals wherever MIR has the value in one, and in the slots of whatever struct holds it. That allocates nothing for an enum, but a large one, such as `moq_wire`'s messages, is many slots to copy. We didn't measure the other way.
  - A payload was to stay a `Uint8Array` that the module only refers to, by an `externref`. MIR has no type for one, and these four crates take slices alone, so whatever a host lends is copied whole. A host that keeps a payload to itself lends just its header.
- **`mir2rs` is still smaller for `moq_wire`, by 38%, and four times as fast.** Its shortcomings on the web are the allocator that each package brings, a `free` for each object, and `rustc` in between, which [this repository's plan](../quest/m14/README.md) for the web rejected.
