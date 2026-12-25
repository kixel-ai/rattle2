# Straight to WebAssembly

<!-- proven: varint -->
| Claim | How we know |
|---|---|
| [`mir2wasm`](#straight-to-webassembly), a spike of a compiler in Rattle, always ends, and gives only valid modules of WebAssembly | **Proven** by Rattle, about its MIR, [in detail](#straight-to-webassembly) |
| Those modules compute what the MIR says, for functions without floats such as all of `spike` and `varint` | **Proven** by Rattle, against its own semantics of MIR and ours of WebAssembly, for what our parser makes of the MIR, [in detail](#what-the-modules-compute) |
| So do the rest, such as `comb`, and that parser and our semantics are right | **Tested**, [in detail](#what-the-modules-compute) |
<!-- /proven -->

[`rattle/mir2wasm`](.) is a spike: a compiler from MIR to WebAssembly, written in Rattle itself. It takes the text that `snek inspect mir` prints and writes a module, without `mir2rs`, `rustc` or LLVM. **Nothing ships it.**

| | How we know |
|---|---|
| It never panics and always ends, on any text at all | **Proven** by Rattle, about its MIR, for all but the `main` that reads and writes files |
| Whatever it writes is a valid module of WebAssembly 2.0: each number fits its type, each size and section is encoded right, every instruction has operands of its types, and every jump, call and variable exists | **Proven**, by [`wasm`](../wasm), against [our own reading](../wasm/specs/Module.antt) of the standard. V8 also takes every module that came of 2,000 damaged programs |
| The module computes what the MIR says, for the functions that `mir2wasm --covered EXPORT...` calls covered: all of `spike` and [`varint`](../varint), and `comb::fade` | **Proven**, [as below](#what-the-modules-compute), from the parsed program on |
| So does it for what isn't covered: floats, and what calls such a function, so the rest of `comb` | **Tested.** `spike`, `comb` and `varint` give the same as Rattle's interpreter on all 2,716 answers, in wasmtime and in V8, and so do [two small programs](tests/small.py) what we worked out by hand |
| It refuses what it can't translate | **Tested**, on [14 constructs](tests/refuse.py), each by its name |
| `mirtext`, the engines, and that Rattle compiles the compiler as it proved it | Trusted |

## What the modules compute

[`IsRight`](specs/Means.antt) says it of every program and every set of covered functions that call only each other. Say that each run of such a function, in **Rattle's own semantics of MIR**, ends within a number of steps, never has undefined behavior, meets a condition on its result and memory, and aborts only where that is allowed. Then its code, on the same arguments and bytes, meets the same condition. It may trap only where the MIR may abort, or if the stack has no room for that many calls. It says nothing of a function that doesn't end.

The compiler itself decides what is covered, and its answer is **proven** too. [One program](proofs/Example.antt), which reads a struct's field and adds one, goes through the whole theorem to 42, so the theorem doesn't ask for what can't be.

**What it rests on**, each only tested:

- **The parser**, which reads the MIR, makes the generic types concrete and lays them out. The theorem assumes that its table has the sizes, offsets, tags and niches that Rattle's types have. Of these, only the rule that places a struct's fields is **proven**, by Rattle's own `place_in_order`.
- **[Our semantics of WebAssembly](../wasm/specs/Run.antt)**, which [`random_modules.py`](../wasm/tests/random_modules.py) compares with wasmtime and V8 on random modules.
- **[How a single thread runs](specs/Runs.antt)** what Rattle's semantics gives. It isn't tied to Rattle's own proof that its contracts hold of such runs.

**The proof doesn't see a mistake in the parser**, such as `lt` read as `<=`, or an enum's fields over its tag. Only the comparison with Rattle's interpreter does.

`just mir2wasm-bench`, on a busy host, against `mir2rs`, `rustc` and LLVM for wasm32-wasip1, with one codegen unit, fat LTO and no `wasm-opt`:

| | `mir2wasm` | `opt-level = 3` | `opt-level = "z"` |
|---|---|---|---|
| Compiles `comb` | 0.6 ms | 368 ms | 367 ms |
| Compiles `varint` | 1.0 ms | 380 ms | 348 ms |
| Size of `comb` | 7,962 bytes | 34,508 | 34,743 |
| Size of `varint` | 15,074 bytes | 35,086 | 35,101 |
| `comb` filters 960 samples, in V8 | 1,072 ns | 768 ns | 870 ns |
| `varint` reads a number | 14.0 ns | 8.7 ns | 11.4 ns |
| `varint` writes a number, and hashes the bytes | 17.5 ns | 8.7 ns | 10.8 ns |

- The Rust also has the part of `std` that reports a panic, and checks arithmetic for overflow, as there is no whole proof for 32 bits. Its times include Cargo.
- A function of `mir2wasm`'s gives a struct or an enum as several results, which WebAssembly 1.0 doesn't have. JavaScript gets an array of them.
- `mir2wasm` keeps Rattle's 64-bit `usize`, and only the address of a load or a store has 32 bits. So the MIR has the meaning that was proven, but every pointer takes 8 bytes, and JavaScript passes a `BigInt`.
- `mir2rs` refuses `spike` for wasm32, so it has only `mir2wasm`'s 1,203 bytes, in 1.1 ms.

These three recipes need Node on the `PATH`, which the dev shell doesn't have. `just mir2wasm` proves it, compiles the three programs again and compares them. `just ci` does none of that, so a change to a program's MIR needs it by hand.

**Is it viable for all of moq?** It could be, but not yet, and it isn't worth it now:

- **Coverage.** Of the plain functions of nine larger crates, at most 120 each, its first version compiled 110 of 842, and it has learned no construct since. Most of the rest stop at closures and other types that `impl` names. After that come `u128`, shifts, `truncating_cast` and saturating arithmetic. Atomics, function pointers and enums with more than one variant in a niche are also missing. None of it needs another design, but [each](https://github.com/kixel-ai/rattle2/issues/217) needs its part of the theorem.
- **Speed.** It is 1.4 to 2 times slower than LLVM's best, as it optimizes nothing. It doesn't inline either, since that would be a second translation to prove.
- **Trust.** The theorem takes `rustc` and LLVM out of what has to be trusted, and puts in our parser and semantics. They are smaller, but only our tests cover them.
- **Cost.** The specs and proofs are 11,400 lines for 3,900 of code. Loops took about 60 of them, arrays 300, the placement of fields 350, and structs, enums and stores 4,500. Checking them all takes 18 s of CPU time.

So the question of whether a compiler in Rattle can be proven right is answered: it can, also for memory and layouts. We'd go on only once something needs WebAssembly without LLVM in what it trusts, and then with the parser first, as the theorem rests on it.
