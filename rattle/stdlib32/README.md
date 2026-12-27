# Rattle's `core` and `alloc` with pointers of 32 bits

<!-- proven -->
| Claim | How we know |
|---|---|
| The 32-bit stdlib spike does not yet produce a proven verdict | **Tested** by `just stdlib32` |
<!-- /proven -->

**The pinned `core` can't be proved for 32 bits, so `mir2rs` keeps its overflow checks on wasm32 and armv7.** Few functions are in the way, and most of our programs use none of them, but no program can get a 32-bit verdict from this Rattle.

`just stdlib32` measures all of this again and rewrites [`catalog.txt`](catalog.txt), which has every name and error. It takes 20 to 30 minutes, and only a new Rattle needs it.

`just stdlib32-programs NAME` prints which functions of a program that we translate need 64 bits, or of all without a name. It takes seconds for them all, as it only reads each program's MIR and what the catalog says of the library. No file has its answer.

## What is proven, and what is only tested

| Claim | Status |
| --- | --- |
| At 64 bits, the functions that the theorems of the pinned `core`, `alloc` and `std` have meet their contracts | **Proven** by Rattle, about their MIR, if what they use of other crates does too. Only a program's verdict checks that, down to its allocator |
| At 32 bits, `alloc`'s do too, with the same condition | **Proven**, as `alloc`'s theorem takes any valid target. `core`'s and `std`'s need 64 bits, for the sake of the functions below, so they say nothing about 32 |
| Those are all the functions in the theorems that need 64 bits | **Tested**: Rattle's own compiler prints them, with [a patch](census.patch). [`rattle-lower`](../../rattle-lower/src/mono/effects.rs) finds the same ones in the MIR of our programs, for `snek inspect wide` |
| Just what is listed below fails at 32 bits | **Tested**, with [a compiler that we patched](narrow.patch). Its proofs justify no code |
| A program does at 32 bits what Rattle's interpreter does at 64 | **Tested**, on the inputs that `just ci` runs. Arithmetic that overflows there aborts |

## What needs 64 bits

Rattle proves a crate for every valid target, unless it lists some, and the standard library lists none. But the compiler lowers a crate once, for x86-64. So a function gets the premise `Has64BitPointers` if its MIR has a `usize` or `isize` constant of more than 32 bits, an atomic of 64 bits, or a static with a negative `isize`. Then the crate's theorem has it too.

| Crate | Functions in its theorem | With the premise |
| --- | --- | --- |
| `core` | 10,215 | 31: 20 for a constant, such as `isize`'s `Neg::neg`, 10 for `Atomic<u64>` and `Atomic<i64>`, and one for a static |
| `alloc` | 516 | none |
| `std` | 7,689 | 14, all for a constant |
| `heap`, `os` | 293 | none |

A theorem leaves out some functions, such as those of a module that its crate lists as unproved. The catalog counts them, and they aren't in this table. No program of ours has one, as [it would get no verdict](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/REFERENCE.md#L72).

Most of our programs have none of these in their MIR. `just stdlib32-programs` names what the others have: mainly `usize`'s `Step::greatest` and atomics of 64 bits, and in `boundary` and `spike` functions of their own.

## What fails at 32 bits

[`narrow.patch`](narrow.patch) makes a compiler whose `usize` has 32 bits, and turns the logic's premise of 64 bits into one of 32. With it, the library as it is stops at the first of these. Each patch only serves to see what is behind the error.

1. **`wide` in [`AtomicTypes.antt:108`](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/library/core/specs/Lemmas/Threads/AtomicTypes.antt#L108)** shows that the host has atomics of 8 bytes from its pointers having 8. That is false for 32 bits, and all of `core`'s contracts wait for it. A host would have to state it, as wasm32 and armv7 could. [`atomics.patch`](atomics.patch) proves the lemma from two such facts, which `narrow.patch` adds to the premise.
2. **`InnerIsize::MIN` in [`nonzero.rt:194`](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/library/core/src/num/nonzero.rt#L194)**: the prover "can't generate a proof yet" for a static with a negative `isize` of 32 bits. [`nonzero.patch`](nonzero.patch) changes that constant to `MAX`, so it is no fix.

With both patches, `core`, `alloc`, `global`, `os`, `access` and `std` are proved. `heap`, Rattle's allocator, fails in two proofs that write down the order of a struct's fields, which the compiler chooses by their sizes: `Laws/Shapes.antt:377` and `Shared.antt:182`. `mir2rs` uses Rust's allocator instead.

Two [controls](controls) show that these runs do check for 32 bits. `count as usize * 0xffff` is refused for a `u32`, and accepted for a `u16`. The same crate with `#![targets("x86_64-linux")]` is accepted by the pinned compiler, and refused by the patched one.

## What no error shows

A 32-bit verdict needs these too, and nothing above fails for lack of them:

- **A host.** The only one is [x86-64 Linux](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/logic/linux/host/src/Host.antt), so a verdict is only ever about that.
- **A build target.** The compiler has [only x86-64](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/compiler/driver/src/outputs.rt#L44), and a static's first value and the types in MIR are checked for the build's target alone. So even a program that uses none of the 45 functions has parts that are checked just for 64 bits.
- **[`usize::BITS`](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/library/core/src/num/bits.rt#L179)**, which `core` defines as 64, with 8 bytes in `usize::to_le_bytes`. Both are proved at 32 bits all the same, since their contracts say just that. A program that takes `BITS` for the width of its pointers would be wrong there.

## Proof times

On an Azure host that other work shared, with 12 threads for each proof. Both compilers here are built without optimization, unlike the pinned one, and four runs went on at once.

| Step | 64 bits | 32 bits, both patches |
| --- | --- | --- |
| `core`'s contracts | 226 s | 219 s |
| `core`'s theorem | not measured | 626 s |
| `alloc`'s contracts | 32 s | 31 s |
| `alloc`'s theorem | not measured | 78 s |
| `std`'s contracts | 146 s | 159 s |
| `std`'s theorem | not measured | 651 s |

So 32 bits cost no more for contracts. In a run before, with another load, `core`'s theorem took 431 s and `std`'s 399 s. By itself, the pinned compiler proves `core`, `global` and `alloc` for 64 bits in 129 s, and the patched one took 457 s for 32.
