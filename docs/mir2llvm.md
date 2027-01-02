# Straight to LLVM

<!-- proven -->
| Claim | How we know |
|---|---|
| [`mir2llvm`](#straight-to-llvm) writes LLVM's IR without `rustc`, and its objects compute what the MIR says | **Tested**, [in detail](#straight-to-llvm) |
| The covered C and web wrappers pass the intended values and call the right functions | **Validated** before `opt` by [symbolic execution](#each-function-against-its-mir). C guard paths are solver-checked, and signatures, bytes and wasm32 layouts are independently checked. Agreement with clang and execution after optimization remain **tested** |
| That IR, before LLVM optimizes it, means what the MIR does, for reachable functions in the covered native, wasm32, SIMD and split builds | **Validated** by [`mir2llvm-tv`](#each-function-against-its-mir) with Z3 and Bitwuzla. Rattle's unchanged proof covers 64-bit MIR. The translation validation is pre-`opt` and trusts more, [in detail](#each-function-against-its-mir) |
| `mir2llvm` calls Rust by the shims that Rattle's compiler writes for `extern "Rust"`, and makes a large program as several modules at once | **Tested**, [as below](#a-program-that-calls-rust), on x86-64 and ARM64 Linux and ARM64 macOS |
| `mir2llvm` at `-O0` and `-O3`, `mir2rs` and Rattle's interpreter give the same answers for [random programs](testing.md#random-programs-through-all-that-runs-mir) | **Tested** with fixed seeds in `just ci`, and with others by `just fuzz-mir`. That proves nothing about a program that no seed made |
| With `--debug`, debuggers and crash reports show the lines of the `.rt` source in it, and the names of parameters | **Tested**, [in detail](#lines-for-a-debugger). No proof covers a line |
| `mir2llvm` writes the same MIR for wasm32, as [a package for JavaScript](#for-the-web) where whatever overflows at 32 bits traps | **Tested** in Node, Bun and Chromium against Rattle's interpreter. Rattle's proof is about 64 bits. [What is validated](#what-is-validated-for-wasm32) are the reachable functions of 32 crates before `opt`, and nothing of the JavaScript |
<!-- /proven -->

**Contents:** [Hosted Rust shims](#a-program-that-calls-rust) · [SMT validation (`mir2llvm-tv`)](#each-function-against-its-mir) · [Build speed](#how-fast-it-builds) · [Runtime speed](#what-it-builds) · [Optimization facts](#what-llvm-is-told) · [Target platforms](#every-platform) · [Debug lines](#lines-for-a-debugger) · [WebAssembly (`snek js`)](#for-the-web) · [Limits](#what-it-lacks-for-a-binding)

[`mir2llvm`](../mir2llvm) writes LLVM's IR, as text, from the same MIR as `mir2rs`, without `rustc`. **It builds what [`snek ffi`](snek-ffi.md#language-bindings) writes for C, C++, Go, Swift, Python, Kotlin, and Node** with no Rust in between, plus wasm32 packages via [`snek js`](#for-the-web). `mir2rs` stays for callers in Rust, which can then move to Rattle crate by crate. [What it lacks](#what-it-lacks-for-a-binding) is below.

**The goals are build time, correctness, and closing the measured runtime gap to Rattle's `-O3` compiler.** Under the hybrid LLVM-first short-term strategy (`kixel-ai/rattle#27`), `mir2llvm` is planned to carry new MIR hardware ops added in the fork. `snek` has an explicit [opt-in hosted x86-64 Linux path](proving.md#executable-backends), while Rattle's verified `x86-model` backend stays intact for self-hosting (with the compiler binary itself trusted) and verified x86-64 defaults. Rattle's **proof** remains unchanged and covers 64-bit MIR. `mir2llvm-tv` **SMT-validates** the reached MIR-to-LLVM translation before `opt` for the crates and MIR files in [`coverage.toml`](../mir2llvm-tv/coverage.toml). The gate covers Linux x64, Linux ARM64, the other 64-bit C-library triples, and wasm32 feature paths. It also checks the covered C wrappers and split code-generation units, plus web wrappers and their wasm32 layouts. For floats it checks only that the operators and operands match. `min`, `max`, `minimum` and `maximum` are the exception: it checks which operand they give for a NaN and for two zeros, and that a NaN of the last two is the canonical one. Operations outside that coverage, hosted programs, LLVM lowering (`opt`/`llc`), ThinLTO, linkers, runtimes, and language-engine behavior are **tested** only.

- **An unoptimized build from nothing takes a 7th to a 15th of the time** of `mir2rs` and `rustc`: 1.2 s of the processor's time for `moq_wire`, in place of 18 to 20 s. After an edit it is 1.7 to 7 times faster.
- **An optimized build takes a third of the time on small crates, and a bit more than half on large ones**: 8 to 10 s for `moq_wire`, in place of 16 to 17 s. LLVM is nearly all of that.
- **Rust is a poor step on the way from Rattle to C.** Its rules for `unsafe` code, such as those for aliasing, come on top of what the MIR says, and `mir2rs` has to keep them all. Without it there is no `rustc` to trust, and whoever builds a binding needs no Rust toolchain.
- **Closing the runtime gap to Rattle's `-O3` compiler is now an active goal**, measured with `just llvm-bench run` (and checked against MIR semantics with `mir2llvm-tv` before `opt` for covered crates). Today the code is as fast as that of `mir2rs`, and slower than that of Rattle's own compiler, which [is faster by 8% to 39% of the cycles](#what-it-builds) on five of six crates; what Rattle proved gains about 1%.

`just ci` tests it when it, [`rattle-ir`](../rattle-ir), [`rattle-lower`](../rattle-lower), `mir2rs` or the MIR of one of these crates changes. That takes 50 to 70 seconds of the processor's time, of which `moq_wire` at `-O3` is 11, `moq_track` 9 and [all calls of C and CPython](../rattle/c_abi/README.md#a-library-that-c-calls) 8 on x86-64. On ARM64 Linux and on a Mac it runs the same, and skips nothing. It makes a library for [each other target](#every-platform) too and looks at the file, but only `just platforms` runs those. Each crate runs once at `-O0`, with AddressSanitizer and a test of each fact, and all but `moq_track` once at `-O3`, where LLVM is told the facts. `just llvm` also runs each kind of fact alone and compiles all crates for each target, in 7 minutes of the processor's time. `just llvm-bench run` and `just llvm-bench compile` measure it.

| | How we know |
|---|---|
| The objects of `spike`, `boundary`, `varint`, `h264_transform`, `wire_simd`, `moq_wire`, `moq_track` and `mir2rs_portability` compute what the MIR says | **Tested.** Every export gives what Rattle's interpreter recorded, at `-O0` and `-O3`, with no facts, with each kind alone and with all, on x86-64 Linux, ARM64 Linux and ARM64 macOS. |
| They stay inside their memory and leak none, and each fact holds | **Tested** on the same calls, with AddressSanitizer, which also looks for leaks, and in a build that checks each fact where it is used. The [runtime](../mir2llvm/src/runtime.c), 309 lines of C for allocation, `abort`, a wait on an address, output and [a call by address](../rattle/c_abi/README.md#a-library-that-c-calls), also runs with UndefinedBehaviorSanitizer |
| They work on x86-64 macOS under Rosetta, the iOS simulator, Android on both processors and x86-64 Windows | **Tested**, on [fewer calls](#every-platform) |
| They work on an iPhone | **Tested** on iOS 27.2.1 on a physical iPhone 12, with the runtime, random C ABI, `c_abi`, `wide`, `moq_wire`, `moq_track` and backtrace suites |
| They work on ARM64 Windows | **Not tested.** They are only compiled, and `clang` has the same data layout for each |
| Atomic fetch on a raw pointer uses a `usize` operand and returns the old pointer | **SMT-validated** from [handwritten MIR](../mir2llvm/tests/pointers.mir) to LLVM IR before `opt` on x86-64 Linux and wasm32. The eight operations act on the address bits, with offsets in bytes and unsigned min/max. **Tested** separately on native builds against [48 answers](../mir2llvm/tests/pointers.txt) from Rattle's interpreter |
| It refuses what it has no rule for | **Tested**, by [name](../mir2llvm/tests/translate.rs). That includes what `boundary` takes from Rust: its stand-ins, and four exports that call a closure |
| It calls Rust as `rustc` compiled it, and several modules compute what one does | **Tested**, [as below](#a-program-that-calls-rust) |
| `mirtext`, `rattle-ir`, `rattle-lower`, `opt`, `llc` and `clang` | Trusted |

**`noalias` on two equal pointers** goes unseen in every translated crate, as no recorded call passes one address twice. Only [a function that we wrote for it](../mir2llvm/tests/small.mir) has two such pointers.

**`snek c --simd-report` lists each vector operation that goes lane by lane**, by its function and statement in the MIR, with the reason, and with the line for a crate that has a `lines.sha256`. For another processor, take `cargo run -p mir2llvm --example emit -- rattle/CRATE --simd-report --cpu haswell`, or `--features +ssse3`. Only the processors and features on [our lists](../mir2llvm/src/processor.rs) have a name there, and `just llvm gate` compares those with what `clang` says of each. An unknown one is refused, and so is one of another architecture. **A processor by itself also brings its instructions:** `--cpu x86-64-v3` uses `pdep` and `pext`.

**What goes together is checked before LLVM runs, and is tested.** [`Facts`](../mir2llvm/src/options.rs) need a [`ProvenProgram`](../mir2llvm/src/witness.rs), which only a verified package, or joined MIR that equals its verdict's byte for byte, gives. `assume_proven_for_testing` is for tests and measurements, and [clippy](../snek/clippy.toml) refuses it in `snek`. Each `Module` keeps the options that it was written with, and a build with others, or of a library as an executable, is refused by name. No two public names of an image can be the same, whether they come from an export, an import, a shim or the runtime.

## A program that calls Rust

Rattle's own compiler calls the checker of its proofs, which is Rust, through 136 functions of an `extern "Rust"` block. The [ARM64 Linux bootstrap](../rattle/bootstrap-arm64.sh) uses the [hosted runtime](../mir2llvm/tests/hosted/README.md), which also runs on x86-64 Linux and Apple Silicon macOS. On macOS we have tested the hosted fixture and C ABI. Building the compiler there is separate work. **Rattle's proofs end at MIR. Tests cover the translator and runtime.**

**Calls of Rust.** `rattle shims` writes a function of Rust for each one declared, as `rattle_shim_…` with C's calling convention. Our packages of MIR have no such function, so [`rattle/hosted`](../rattle/hosted/src/main.rt) writes the whole program with the list of its shims, and [`rattle_ir::pkg::hosted`](../rattle-ir/src/pkg/hosted.rs) reads that. It isn't a package: each reader refuses the other's file, and no `mir/` has one. `mir2llvm` then calls the shims directly.

- **What crosses:** `bool`, `char`, numbers of up to 64 bits, addresses, references, a type of Rust's own as the address of its `Box`, and `&str`, `&[T]` and `&mut [T]` as an address and a length. Any other type is refused by name, and so are a result with a length for Windows, and a shim that doesn't fit its function's MIR.
- **A panic in a shim ends the process.** Nothing unwinds into our code.

**Several modules.** [`translate_units`](../mir2llvm/src/units.rs) splits a program into as many modules as asked for, always the same way. At `-O2` and above, `units::objects` and `hosted::objects` emit optimized bitcode and use LLVM 23's `ld.lld` ThinLTO path on ELF, or `llvm-lto2` on Apple and Windows targets, across multiple units. `-O0`, sanitizers and an explicit `Lto::None` keep independent `opt` and `llc` objects. A name that another module uses is `hidden`, so no other library sees it, and starts with a hash of the program's public names, so that two programs in one image never share one. Each module still has copies of the functions of up to 64 statements that it calls in others, for LLVM to inline before ThinLTO. `translate` still writes one, and the same text as before.

ThinLTO is **tested**, together with its linker and code generation. It does not change Rattle's proof boundary. The runtime bitcode is compiled through [`whole::runtime`](../mir2llvm/src/whole.rs) and [`whole::settle`](../mir2llvm/src/whole.rs), whose `no-builtin-malloc`, `no-builtin-calloc`, `no-builtin-realloc` and `no-builtin-free` attributes keep libc allocator calls opaque. `allockind` and `alloc-family` remain refused. `fallible_allocations`, over-aligned and zeroed allocations, and `realloc` growth and shrink cases are runtime tests, not MIR proofs.

Standalone hosted executables may opt into a mimalloc object or a Rattle
`library/heap` object with `Allocator`. Shared FFI libraries made by
[`mir2llvm::library`](../mir2llvm/src/library.rs) have no allocator option and
continue to use the host `malloc` ABI. A custom allocator cannot be combined
with `--asan`. The allocator choice and ThinLTO mode are part of `snek`'s
hosted executable cache key. Independently of `hosted::Allocator`, single-program
hosted builds run a program's custom Rattle `#[global_allocator]`
(`global::extern-*`) as normal lowered code on top of the underlying `HeapOp`
runtime (`Program::join` still refuses joining programs with custom heaps;
**tested only**).

Hosted executables are for the target's baseline processor unless a caller names
[features](../mir2llvm/tests/hosted/README.md#processor-features), with `--features`
or `MIR2LLVM_HOSTED_FEATURES`. Such a program checks the processor at its start, and
ends with the name of what is missing. This is **tested** only.

On 2027-01-01, the [hosted fixture](../mir2llvm/tests/hosted/src/main.rt) hashed 8,388,608 blocks
(512 MiB) with the library's `sha256::rounds` and `sha256::schedule`, as one unit at `-O2` without
facts. Each number is the median of seven alternating trials of CPU time, pinned to one CPU on Linux,
less that of a run that hashes nothing. All gave one digest.

| Processor | Feature | Baseline | With it | Change | Instructions in the code |
|---|---|---:|---:|---:|---|
| x86-64 Linux, Ryzen 9 9950X | `+sha` | 408 MB/s | 1,464 MB/s | 3.58× | `sha256rnds2`, `sha256msg1`, `sha256msg2` |
| ARM64 Linux, Neoverse-V3 | `+sha2` | 235 MB/s | 685 MB/s | 2.91× | `sha256h`, `sha256h2`, `sha256su0`, `sha256su1` |
| ARM64 macOS, Apple M5 Pro | `+sha2` | 279 MB/s | 866 MB/s | 3.10× | `sha256h`, `sha256h2`, `sha256su0`, `sha256su1` |

These are the library's steps, which are vectors also in the baseline. The scalar loops of
[`rattle/sha256`](../rattle/sha256/README.md) have neither, and no feature changes them much.

The **proven** claim remains Rattle's unchanged 64-bit MIR. If a
`library/heap` crate is compiled, Rattle proves that crate's MIR as well.
`mir2llvm-tv` **validates** the pre-`opt` translation where its coverage says
so. ThinLTO, allocator objects, runtime behavior, linking, benchmarks and
cross-target builds are **tested only**.

| | One module | 4 modules | 64 modules | 64 without copies |
|---|---|---|---|---|
| `moq_wire`, to objects | 10.4 s | 5.5 s | 1.6 s | 0.5 s |
| `moq_track`, to objects | 5.4 s | 3.6 s | 1.2 s | 0.4 s |
| `moq_wire`, its program | 1 | 1.06 | 1.06 | 3.79 |
| `moq_track`, its program | 1 | 1.05 | 1.11 | 4.58 |
| `varint`, its program | 1 | 1.20 | 1.19 | 2.02 |
| `h264_transform`, its program | 1 | 1.00 | 1.00 | 10.15 |
| `wire_simd`, its program | 1 | 1.12 | 1.01 | 12.68 |

The time by the clock for `opt` and `llc` at `-O3` with 16 at a time, and the processor's time of [each program](../mir2llvm/bench) relative to one module, as the least of 7 runs, on a busy ARM64 Linux host. In 64 modules the text of `moq_wire` is 40 MB in place of 10. No process took more than 242 MiB for it, and `objects` starts no more at once than its `jobs`.

**How we test it.** [A program of ours](../rattle/hosted/example/src/main.rt) passes each kind of value both ways, drops handles in structs and enums, and has generics, a `dyn`, statics, function pointers, a thread local and a `HashMap`. `rustc` compiles the same source as Rust, and both have to print the same lines for six seeds and leave no handle. That runs as one module and as 1, 4 and 64, at `-O3`, and at `-O0` with AddressSanitizer and a test of each fact, natively on ARM64 and x86-64 Linux and ARM64 macOS. `rustc`'s own IR of the shims has to have the same signatures. The recorded calls of `moq_wire` run through 64 modules too. Only x86-64 Linux can write the MIR of that program again, with `just hosted`, and `just hosted --check` says whether it is what the tests have. `just ci` doesn't run that.

## Each function against its MIR

[`mir2llvm-tv`](../mir2llvm-tv) reads the MIR and the IR that `mir2llvm` wrote for it before `opt`, with all facts on for native targets and none for wasm32. It checks for each reachable function that whatever MIR defines, LLVM does the same, for all inputs and any number of rounds of a loop. The gate covers Linux x64, Linux ARM64, Mac x64 and ARM64, iOS and iOS simulator ARM64, Android x64 and ARM64, Windows x64 and ARM64, and wasm32. It also covers the emitted x86-64 `+ssse3`/`x86-64-v3`, wasm32 `+simd128`, default AArch64 `tbl1`, and four-unit split configurations. `just ci` runs it when `mir2llvm`, `rattle-ir`, `rattle-lower` or the MIR, `snek.toml` or `imports.axioms` of any crate changes. One [CI task](../quest.toml) runs the quick set, and the other every configuration.

**Of floats it shows only that both sides do the same operators on the same operands.** Integers, memory and control flow are exact, but a float's operator is a function that the solvers know nothing of, so no verdict says what IEEE 754 makes of it. For rounding ties away from zero on wasm32, the checker assumes the decomposition into truncation and a signed unit step when the absolute fraction reaches one half. [Web tests](../mir2llvm/tests/web.rs) exercise the numerical results. [Negative controls](../mir2llvm-tv/tests/wasm32.rs) change the comparison and the step in the IR and require validation to fail.

| | How we know |
|---|---|
| Each function returns the same, writes the same to memory, and calls, waits and does atomics with the same arguments in the same order | **Validated**: Z3 or Bitwuzla decides what isn't the same term already. Floats only as above |
| It reads and writes only memory that MIR does there, divides and shifts by what LLVM defines, and computes with no byte that nobody set | **Validated**, the same way |
| Each `nuw`, `nsw`, `nneg`, `exact`, `!range`, `!nonnull`, `llvm.assume`, `unreachable`, alignment and `noalias` holds | **Validated**, from what MIR's `strict` operators and valid values say. A `noalias` parameter of a function with a loop is refused, and `mir2llvm` writes none |
| Statics have the right bytes, a `dyn` has a case for each type that can be there, and a function that C calls passes on its arguments | **Validated** |
| It sees a mistake | **Tested** with [deliberately changed modules](../mir2llvm-tv/tests/controls.rs) covering arithmetic, control flow, layout, aliasing, memory operations and [wasm32 traps](#what-is-validated-for-wasm32) |
| It detects mistakes in pointer fetches and float operations | **Tested** in the same suite. The parser refuses unordered comparisons in place of ordered equality or less-than. The walk rejects an atomic fetch of the wrong width, operation or ordering. Solvers refute changes to the byte offset or returned pointer, rounding ties away from zero instead of to even, skipped NaN canonicalization and reversed NaN preference in min/max. Float counterexamples are in the uninterpreted model |
| C, CPython and Node-API wrappers check raw boolean bytes, reference and `Box` addresses, slices and each element of a slice that needs it | **Validated** against the C ABI and MIR layouts for the covered signatures, with an induction over the elements. The walk assumes that C has valid storage where an address of its leads, and for indirect ABI parameters and results |
| JNI entries check `jlong` booleans, addresses, slices, tags and borrows, pass the right bytes and clear absent borrows. The address import forwards the environment and buffer through slot 230 with `nounwind` | **SMT-validated** for the covered pre-`opt` IR under the JNI assumptions below. The [negative controls](../mir2llvm-tv/src/subject/controls.rs), Kotlin wrappers and JVM/ART ABI agreement are **tested** only |
| Its own terms and layouts are right | **Tested** on [random terms and concrete float-to-integer bounds](../mir2llvm-tv/tests/terms.rs). The bounds tests evaluate truncation and comparison on `f32` and `f64` values for signed and unsigned widths from 8 to 128 bits. The [layout tests](../mir2llvm-tv/tests/layouts.rs) compare random types at 64 and 32 bits with `rattle-ir`'s independent layouts |

**JNI assumptions.** A `jlong` used as an address and accepted by the entry guards designates valid host storage of the required size and access, with separate output buffers. Kotlin keeps direct buffers and lenders alive through the call. The JVM supplies a valid `JNIEnv` whose `JNINativeInterface` slot 230 is [`GetDirectBufferAddress`](https://docs.oracle.com/en/java/javase/21/docs/specs/jni/functions.html#getdirectbufferaddress). It returns the direct buffer address or null without unwinding. Rattle's 64-bit MIR proofs remain conditional on the foreign contracts in [courier_kt](../rattle/courier_kt/imports.axioms), [gates_kt](../rattle/gates_kt/imports.axioms) and [slab_kt](../rattle/slab_kt/imports.axioms).

**62 crates and four [MIR files](../mir2llvm/tests) pass on every native target, and 41 of those crates and the files on wasm32.** `loudness` has no LLVM there, so nothing of it is validated. The other 20 crates are C, CPython, JNI and Node-API bindings, which only have native targets. No validator refusals, failures or timeouts occurred. These counts are for the default CPU and features in a single unit, including separate instantiations, wrappers, statics, tables and module-wide checks.

| Target | Validated items | Unreached items | Exports without LLVM |
|---|---:|---:|---:|
| `linux-x64` including C and JNI bindings, and the same on each other native target | 146,274 | 526 | 29 |
| `wasm32` including web wrappers | 88,759 | 217 | 80 |

[`coverage.toml`](../mir2llvm-tv/coverage.toml) lists each exception by target: unreached items by LLVM symbol, the others by MIR path. The gate fails on a missing or stale entry.

**No crate is left out without a word**, which is **tested** by `just tv --check-coverage` and [its negative controls](../mir2llvm-tv/src/coverage/complete/test.rs). It finds each crate below `rattle` with an `[rs]`, a `[c]` or a `[js]`, and fails unless the file has it in exactly one place. Of 94 crates:

| | Crates | What the check requires |
|---|---:|---|
| Covered | 62 | A `[c]` runs with its C or JNI contract, and a `[js]` with its web wrappers |
| `excluded` | 0 | An exclusion requires the checker to stop for the recorded reason on every target |
| `shadow-exempt` | 32 | Frozen ports that leave with their repositories, **not validated**. The list can only get shorter, as the check refuses any name that wasn't there on 2026-12-29 |

- **Nine exports of `boundary` have no LLVM**, as `mir2llvm` refuses them: they take a closure from C or use one of Rust's stand-ins. For wasm32 it refuses seven more, which wake a thread, have an `Atomic<u64>` or [a constant past 32 bits](#what-it-refuses-at-32-bits).
- **Ten exports of `kuic_connection` have no LLVM on either target.** They depend on the [Rust stand-in for `kuic_provider`](../rattle/kuic_connection/README.md). The gate checks each export still lacks a translation. It never substitutes the proof model for the provider.
- **`fanout`, `lent` and `wait` have ten exports that take a closure**, which no C function or wrapper can pass. Their glue crates pass callbacks another way, below.
- **More exports have no LLVM on wasm32**, as they wait for or wake a thread, have an `Atomic<u64>`, or use an instruction that it lacks. Both exports of `loudness` need `mul_add`, so that crate has nothing validated there.
- An **unreached** item is never called or named on a path MIR allows, usually because a generic argument rules out a branch. There is no verdict about its body.

`just tv --fast` checks the four files and all covered crates but `moq_model`, `moq_route` and `kuic_connection`, on Linux x64 and wasm32, with the C bindings also on Linux ARM64 and Windows x64. It adds the configurations below that name a crate. `just tv --check-coverage --all-targets` is the other CI task, which also runs the validator's own tests.

- **Native targets.** The reader checks each exact triple and data layout, then uses that target's scalar extensions and C ABI. The quick set has `spike`, `boundary`, `simd_tiles`, `wire_simd`, `h264_transform` and `moq_wire` on Linux ARM64, and `spike` on the other eight native triples. The full one has every covered crate on all ten.
- **C bindings.** Each wrapper runs symbolically, and passes on every byte that its MIR signature says, to and from C. That includes a **callback**, where the glue calls the C function at an address that it got: the call's types, extensions and arguments are held to the MIR declaration, and a tag that C writes through a reference is only read after the call and has to be one that there is. A register of C's may have undefined bytes only where a struct has padding, and a load with a `!range` has to be shown to be in it. It takes C's `_Bool` for 0 or 1. For `boundary_py`, `cpython_cases`, `cpython_models`, `slab_py`, `waits_py`, `kept_node` and `slab_node` this covers the exported functions and imports of `[c]`. The [module and method tables](../mir2llvm/src/python.rs) of CPython and the [entries](../mir2llvm/src/node.rs) of Node-API that `snek c --python` and `--node` add are **tested** alone.
- **SIMD.** `wire_simd`, `h264_transform` and `simd_tiles` run on Linux x64 with `--cpu x86-64-v3` and on wasm32 with `--features +simd128`. [Symbolic swizzles](../mir2llvm-tv/tests/targets.rs) exercise the instructions even when a crate uses only fixed shuffles. The validator reads the IR before `opt`, so it says nothing of [`llc`'s bug with `simd128`](#for-the-web). AArch64 `tbl1` (8 or 16 output lanes) and `llvm.wasm.swizzle` return zero for indices outside the 16-byte table. SSSE3 `pshuf.b.128` (also tested with explicit `+ssse3`) uses the low four bits and zeroes lanes with the top bit set.
- **Four units.** `boundary` and `moq_wire` run through [the splitter](../mir2llvm/src/units.rs) on Linux x64 and ARM64. [The checker](../mir2llvm-tv/src/llvm/units.rs) requires one strong definition per symbol, `hidden` for shared items and `internal` for private ones, except for declared exports. It checks cross-unit declarations and compares `available_externally hidden` copies of functions and vtables byte for byte with their definitions after linkage. The first unit with a vtable owns it. The merged definitions then go through the same MIR walk, table and reachability checks as a single module. [Negative controls](../mir2llvm-tv/tests/units.rs) corrupt the split output.

Pass a path such as `just tv --all-targets rattle/boundary` to restrict it to one subject. The report's target column includes any CPU, features or unit count.

**In another repository**, build [`snek` with the optional `tv` feature](development.md#translation-validation). Run `snek tv CRATE --target linux-x64,wasm32 --report report.tsv` to check a program's `[rs]` exports. The two targets shown are the default. `--target linux-arm64` checks a requested module on demand. Unknown constructs fail closed. Without a crate name the command takes all `[rs]` programs, or all paths in `--coverage FILE` when given. Paths in that file are relative to the repository root and may be under any `crates` pattern. Top-level lists apply to `linux-x64`, and the `wasm32` and `linux-arm64` subtables have independent lists. Without a manifest, unreached items are counted and all refusals fail. No list can excuse a failed goal or a timeout. `--timeout SECS` gives each solver 20 seconds per goal by default.

Coverage `unreached` entries use the complete LLVM symbol from report column four. Generic instantiations can share one MIR path, so each symbol has its own allowlist entry.

`--report FILE` writes tab-separated rows. What isn't validated has a line for each goal that is refuted or that no solver settles in time, and for what stopped the walk, with MIR's function and the number of its statement, LLVM's block and instruction, and the line of Rattle where the crate has a `lines.sha256` and this host its lines. A mismatch that already stops the walk while it learns which `alloca` is whose stands alone, as no goal is known by then. `--dump-smt FOLDER` writes each of those goals to a file, which `z3 FILE` or `bitwuzla --lang smt2 -m FILE` answers again. These messages are **tested** and prove nothing.

**When a pointer may be used.** The validator carries an explicit base on the MIR side (preserving it across offsets and `with_addr`) and tracks LLVM's pointer origin separately from its address, including when spilled to an `alloca`. Integer bytes, `memset` fills, and partial holes never grant pointer provenance; opaque memory slices grant provenance only on pointer-typed loads. At a join the same choice of predecessor determines the pointer, its origin, whether that origin is valid, and any scalar guard, enum discriminant, or initialized aggregate scalar leaf (such as a slice length). A load, store, copy or atomic must have a valid LLVM origin matching the MIR base by identity on every path that reaches it. For example, testing for a nonzero address (or an empty bulk length) suffices after choosing between a valid pointer and null. It fails if the other choice adds one to null, converts an unexposed nonzero integer to a pointer, type-puns an integer through an `alloca`, or substitutes another pointer with the same numeric address. The [controls](../mir2llvm-tv/tests/controls.rs) exercise each case.

**How it goes through a loop.** `mir2llvm` keeps MIR's blocks and loops, so both sides go through one function at once and stop at the top of each loop. There, every local that a round changes, the `alloca` for it, and all shared memory get new unknowns, after a check that both sides have the same on the way in. The validator checks each pointer slot's origin and validity condition on entry and on every way back. For a nullable slot it can require a valid origin whenever the incoming address is nonzero. One round has to end with the same guarantees again. That is an induction over the rounds, for which nobody writes an invariant, and it needs three things to be sound:

- A first pass guesses which `alloca` is for which local and what a round writes. The second pass takes nothing of it on trust: a wrong guess is a goal that fails.
- Shared memory has a version, and both sides have the same one. It changes at each write, call and atomic, which have to match first, so what is read after is the same for both only at the same address.
- It says that whatever comes of a loop is the same, and not that it ends.

**What stays trusted:** [`mirtext`](../rattle/mirtext), how `rattle-ir` reads its packages and resolves generics and tables, our reading of Rattle's rules for [layouts](../mir2llvm-tv/src/layout.rs) and [MIR](../mir2llvm-tv/src/source.rs) and of LLVM's [for its instructions](../mir2llvm-tv/src/target.rs), Z3 and Bitwuzla, and the checker itself. It assumes that an `alloca` is apart from all memory that MIR has, that a float's operator gives the same bits on both sides, also for a NaN, and that the runtime allocates, waits and writes as `mir2llvm` declares it. LLVM's own verifier checks types.

The validation above covers the listed native targets and wasm32. A [separate test](../mir2llvm-tv/tests/bits.rs) checks the SHA-256, carryless product, bit deposit, bit extract and funnel shift functions of [`bits.mir`](../mir2llvm/tests/bits.mir) on x86-64 Linux and ARM64 Linux. Those of the carryless product, deposit and extract take integers of 8 to 128 bits. It checks scalar x86-64 IR and IR with explicit target features for each architecture. With BMI2, a deposit or extract of 128 bits is two of 64 bits. The test asks the solvers whether the IR is that of the two halves. That the halves make the whole is shown [on its own](../mir2llvm-tv/src/bits/test.rs): validated as a whole at 8 and 16 bits and step by step at 128, where the whole is only tested on numbers.

**What is still only tested** includes options such as `--debug`, `--checked` and `--asan`, the post-validation pipeline (`opt`, `llc`, ThinLTO and linkers), the [runtime](../mir2llvm/src/runtime.c), hosted shims, and [what C calls](../rattle/c_abi/README.md#a-library-that-c-calls) by [`crossing.rs`](../mir2llvm/src/crossing.rs).

## How fast it builds

Billions of instructions, and the processor's time over 3 runs, from MIR to an object, without a link. An edit changes nothing for `mir2llvm` or a release build, which start over each time.

`mir2llvm`, with `opt` and `llc`:

| | `-O3` | `-O0` |
|---|---:|---:|
| `spike` | 0.19, 34–36 ms | 0.10, 16–18 ms |
| `varint` | 0.42, 49–50 ms | 0.13, 16–18 ms |
| `wire_simd` | 0.51, 62–63 ms | 0.19, 23–25 ms |
| `h264_transform` | 0.95, 79–81 ms | 0.21, 22–23 ms |
| `moq_wire` | 63.75, 8,283–9,783 ms | 11.89, 1,164–1,232 ms |
| `moq_track` | 12.91, 1,473–1,654 ms | 3.00, 307–319 ms |

`mir2rs` and `rustc`, whose share of the time is 94% to 98% in a release build:

| | Release | Debug, from nothing | Debug, after an edit |
|---|---:|---:|---:|
| `spike` | 0.64, 103–126 ms | 0.75, 114–118 ms | 0.31, 46–47 ms |
| `varint` | 1.10, 143–145 ms | 1.39, 180–205 ms | 0.90, 112–127 ms |
| `wire_simd` | 1.25, 178–180 ms | 1.76, 235–236 ms | 0.46, 62–64 ms |
| `h264_transform` | 2.52, 254–257 ms | 3.00, 334–352 ms | 0.54, 70–73 ms |
| `moq_wire` | 83.73, 16,237–17,052 ms | 84.21, 17,742–20,432 ms | 14.81, 6,981–7,968 ms |
| `moq_track` | 17.77, 2,564–2,866 ms | 22.09, 3,456–4,000 ms | 3.80, 524–536 ms |

Rattle's own compiler, from the source of the benchmark and all crates below it, without proofs:

| | `-O3` |
|---|---:|
| `spike` | 1.51, 182–185 ms |
| `varint` | 1.75, 209–211 ms |
| `wire_simd` | 1.42, 172–173 ms |
| `h264_transform` | 1.43, 167–170 ms |
| `moq_wire` | 28.20, 2,879–2,920 ms |
| `moq_track` | 6.01, 723–740 ms |

- **Optimized, it takes a third of `rustc`'s time on small crates, and a bit more than half on large ones.** There LLVM is what costs: `opt` and `llc` are 96% of `mir2llvm`'s time on `moq_wire`.
- **Not optimized, it is 7 to 15 times faster from nothing.** After an edit `rustc` builds only what changed, and that is 6 times on `moq_wire` and 1.7 times on `moq_track`. Some of it is debug information, which we write [only with `--debug`](#lines-for-a-debugger): that is 40% of the instructions of `rustc`'s debug build of `moq_wire`.
- The instructions leave out the kernel, where `rustc` spends a third of its time or more on `moq_wire`, on 3 million page faults. So the times differ more than the instructions.
- **Rattle's own compiler takes a third to a half of `mir2llvm`'s time on the large crates**, from source and with better code.

## What it builds

One [program](../mir2llvm/bench) for each crate, the same for all compilers. Each cell has the instructions of a round, and the least and most time of 5 runs, 3 on ARM64 Linux. The hosts were busy, so trust the instructions first: a difference of 2% in time says nothing, and macOS was the noisiest. x86-64 is a Core Ultra 7 270K Plus. Code is in bytes, of all exports and what they call.

`mir2llvm`, with all facts, called through C:

| | Code, x86-64 | x86-64 | x86-64-v3 | Code, ARM64 | Linux on ARM64 | macOS on ARM64 |
|---|---:|---:|---:|---:|---:|---:|
| `spike` | 491 | 199,761, 11.9–12.4 µs | 199,761, 11.8–13.2 µs | 952 | 181,699, 9,216–9,406 ns | 181,386, 10.0–13.7 µs |
| `varint` | 1,998 | 108,752, 4,205–4,381 ns | 108,746, 4,242–4,388 ns | 2,016 | 89,639, 6,150–6,300 ns | 90,058, 5,018–5,411 ns |
| `wire_simd` | 1,486 | 14,063, 343–352 ns | 12,888, 347–357 ns | 1,168 | 10,385, 614–623 ns | 10,387, 418–508 ns |
| `h264_transform` | 3,308 | 6,968, 244–245 ns | 5,624, 361–362 ns | 2,360 | 4,920, 349–358 ns | 5,000, 148–153 ns |
| `moq_wire` | 602,519 | 1,240.2 M, 98.8–99.3 ms | 1,204.7 M, 94.4–94.7 ms | 505,972 | 1,036.1 M, 110.8–110.9 ms | 1,353.6 M, 85.7–96.9 ms |
| `moq_track` | 114,312 | 82.9 M, 6.0–6.0 ms | 81.7 M, 6.0–6.0 ms | 95,932 | 76.7 M, 6.9–6.9 ms | 85.5 M, 4.9–5.0 ms |

`mir2rs` through `rustc`, called through the same C functions:

| | Code, x86-64 | x86-64 | x86-64-v3 | Code, ARM64 | Linux on ARM64 | macOS on ARM64 |
|---|---:|---:|---:|---:|---:|---:|
| `spike` | 599 | 197,934, 12.3–13.0 µs | 197,934, 12.2–13.0 µs | 964 | 179,669, 9,896–10,159 ns | 179,518, 7,025–8,900 ns |
| `varint` | 2,323 | 109,103, 4,230–4,319 ns | 109,097, 4,280–4,502 ns | 2,280 | 91,802, 6,554–6,713 ns | 94,183, 5,256–5,656 ns |
| `wire_simd` | 2,363 | 13,198, 340–354 ns | 12,448, 333–360 ns | 1,768 | 10,817, 621–629 ns | 10,837, 420–448 ns |
| `h264_transform` | 4,487 | 7,352, 282–283 ns | 6,232, 388–389 ns | 3,848 | 5,576, 550–550 ns | 5,640, 263–272 ns |
| `moq_wire` | 621,305 | 1,202.5 M, 95.8–96.1 ms | 1,197.5 M, 96.0–96.5 ms | 527,584 | 1,052.4 M, 111.7–111.9 ms | 1,357.3 M, 84.8–86.7 ms |
| `moq_track` | 120,745 | 83.2 M, 6.0–6.1 ms | 82.9 M, 6.0–6.0 ms | 103,248 | 78.8 M, 7.0–7.0 ms | 86.5 M, 4.9–5.1 ms |

`mir2rs` through `rustc`, called from Rust, which can inline it:

| | x86-64 | x86-64-v3 | Linux on ARM64 | macOS on ARM64 |
|---|---:|---:|---:|---:|
| `spike` | 193,468, 11.6–14.1 µs | 193,265, 12.0–12.9 µs | 175,206, 10.2–11.1 µs | 174,544, 6,205–9,475 ns |
| `varint` | 91,833, 3,256–3,377 ns | 91,827, 3,274–3,440 ns | 69,222, 4,532–4,602 ns | 72,672, 4,103–4,442 ns |
| `wire_simd` | 13,155, 333–371 ns | 12,406, 330–351 ns | 10,772, 530–541 ns | 10,790, 373–428 ns |
| `h264_transform` | 5,912, 250–260 ns | 4,808, 319–320 ns | 3,959, 401–406 ns | 3,991, 133–137 ns |
| `moq_wire` | 1,202.2 M, 96.0–96.8 ms | 1,197.1 M, 96.0–96.3 ms | 1,051.2 M, 111.8–112.0 ms | 1,358.6 M, 83.7–91.8 ms |
| `moq_track` | 82.4 M, 6.0–6.1 ms | 82.1 M, 6.0–6.0 ms | 78.3 M, 6.9–6.9 ms | 86.0 M, 4.9–5.1 ms |

Rattle's own compiler at `-O3`, which exists only for x86-64 and always uses AVX2:

| | x86-64-v3 |
|---|---:|
| `spike` | 224,452, 7,338–8,174 ns |
| `varint` | 83,172, 3,452–3,543 ns |
| `wire_simd` | 20,598, 501–526 ns |
| `h264_transform` | 6,134, 237–239 ns |
| `moq_wire` | 857.2 M, 86.8–87.8 ms |
| `moq_track` | 67.7 M, 5.4–5.5 ms |

- **On the two large crates it is a tie with `mir2rs`**, within about 3% on each host. Both are LLVM on the same MIR.
- `h264_transform` takes 7% to 43% fewer cycles than `mir2rs` through C. LLVM's vector types need far less lowering code ([`vector.rs`](../mir2llvm/src/vector.rs)) than `mir2rs`'s per-ISA intrinsics ([`simd.rs`](../mir2rs-rt/src/simd.rs)). From Rust, `mir2rs` wins that back in two of four columns, by inlining.
- **A call through C costs small functions more than any fact gains**: with `mir2rs` on both sides, `varint` takes 28% to 45% longer through C than from Rust, by the least times above.
- **Rattle's own compiler makes faster code than `mir2llvm` for the same processors on five of six**, by 8% to 39% of the cycles, and slower on `wire_simd`. On `moq_wire` it runs 29% fewer instructions. Its allocator is a part of that: `mimalloc` in place of glibc's took 7% off the instructions of `mir2rs`.

### A whole program

The tables above call `mir2llvm` through C, and Rattle's own compiler builds the whole program, so they compare two things at once. `just llvm-bench run` now also gives `mir2llvm` the whole program: the same harness in Rattle, its crate and [`runtime.c`](../mir2llvm/src/runtime.c), optimized as one module. It writes the commit, Rattle's, the versions of LLVM and Rust, the processor, every command, and the SHA-256 of each input to `run.json`.

Instructions of a round at `d5014b75e`, a later commit than that of the tables above:

| | C, x86-64 | Whole, x86-64 | C, x86-64-v3 | Whole, x86-64-v3 | Rattle's, x86-64-v3 | C, ARM64 | Whole, ARM64 |
|---|---:|---:|---:|---:|---:|---:|---:|
| `spike` | 32,743 | 32,267 | 32,743 | 32,267 | 37,024 | 29,799 | 29,270 |
| `varint` | 24,673 | 16,975 | 24,671 | 16,973 | 19,038 | 20,471 | 11,915 |
| `wire_simd` | 8,189 | 7,847 | 7,009 | 6,864 | 7,091 | 6,995 | 6,660 |
| `h264_transform` | 7,064 | 3,302 | 5,384 | 2,118 | 5,974 | 4,872 | 1,686 |
| `moq_wire` | 533.5 M | 523.5 M | 517.4 M | 504.5 M | 367.9 M | 444.1 M | 422.8 M |
| `moq_track` | 184.9 M | 180.0 M | 181.5 M | 177.0 M | 158.5 M | 164.3 M | 162.1 M |

x86-64 is a Ryzen 9 9950X and ARM64 a Neoverse-V3, both on Linux. The Ryzen was too busy for its cycles to say much.

- **On the four small crates the gap was the calls through C.** As a whole program `mir2llvm` runs 3% to 65% fewer instructions than Rattle's own compiler.
- **On the two large ones it is not.** `mir2llvm` still runs 37% more instructions on `moq_wire` and 12% more on `moq_track`.

What each step changed in the whole program:

| | Instructions, `moq_wire` | `moq_track` | Code, `moq_wire` | `moq_track` |
|---|---:|---:|---:|---:|
| The runtime optimized with the program, x86-64 | -0.7% | -0.8% | -1.1% | -1.1% |
| the same, ARM64 | -1.8% | -0.8% | -1.1% | -1.0% |
| For a position-independent executable, x86-64 | 0.0% | 0.0% | +112 bytes | +112 bytes |
| the same, ARM64 | 0.0% | 0.0% | -96 bytes | -96 bytes |

- On ARM64 the cycles stayed within 0.4% for each step on these two. The other four crates ran the same instructions, but for 28 fewer of `spike` on ARM64.
- **An executable's own relocation model gains nothing here**, as no program of these has a thread-local or a global on its hot path. It is right all the same: LLVM reaches a thread's data without a call.
- Building took as long as before, within the noise of the hosts. The web packages of the four crates that have one are the same, byte for byte, as is the wasm32 IR of the other two.

### Why AVX2 slows `h264_transform`

**It is a store that the next load has to wait for, in LLVM's code, and not how we write the IR.** `forward` ends in one 32-byte store. LLVM's x86 backend splits it in two, as its value is two halves put together. `quant` then loads all 32 bytes at once, which the processor can't take from two stores that are still under way. On a Core Ultra 7 270K Plus, 4.8 million calls of both take 384 M cycles with `x86-64-v3` and 265 M without, and `ld_blocks.store_forward` counts one for each. With `quant` on another block it is 134.6 M against 205 M, and with the store kept whole 167 M. A Ryzen 9 9950X shows the same, with 437 M against 396 M.

`mir2rs` has it too, as it is the same LLVM. A whole program doesn't, as LLVM inlines both: there `x86-64-v3` takes about a third fewer cycles. [#628](https://github.com/kixel-ai/snek/issues/628) has the rest.

### What the facts gain

What each kind of fact changes, in instructions and cycles, against no facts. On x86-64:

| | `moq_wire` | `moq_track` | `h264_transform` | `wire_simd` |
|---|---:|---:|---:|---:|
| `nuw`, `nsw` | -0.2%, +0.0% | -0.1%, -0.3% | +0.0%, +0.0% | +3.7%, +16.1% |
| the same on casts, and `nneg` | +0.0%, +0.1% | +0.0%, -0.0% | -0.2%, +0.2% | +0.0%, +0.4% |
| `!range`, `!nonnull`, `llvm.assume` | -0.3%, -0.1% | -1.2%, -0.8% | +0.0%, +0.1% | -8.8%, +9.2% |
| All three | -0.4%, -1.0% | -1.4%, -1.3% | -0.2%, +0.3% | -4.8%, +10.0% |
| All, and an untrue `noalias` | – | -1.5%, -1.9% | – | -4.8%, +10.0% |

On ARM64 Linux:

| | `moq_wire` | `moq_track` | `h264_transform` | `wire_simd` |
|---|---:|---:|---:|---:|
| `nuw`, `nsw` | -0.1%, -0.4% | -0.1%, +0.4% | +0.0%, +0.1% | -2.6%, -6.7% |
| the same on casts, and `nneg` | +0.0%, +0.1% | +0.0%, +0.1% | +0.0%, +0.1% | +0.0%, +0.5% |
| `!range`, `!nonnull`, `llvm.assume` | -0.6%, -0.3% | -0.2%, -0.1% | +0.0%, +0.1% | -6.8%, -4.0% |
| All three | -0.7%, -0.6% | -0.3%, -0.2% | +0.0%, +0.0% | -9.3%, -1.4% |
| All, and an untrue `noalias` | – | -0.2%, +0.4% | – | -9.3%, -1.5% |

ThinLTO hosted builds, pinned LLVM 23.1.6 and Rust 1.100.1, on ARM64 Linux
(Neoverse-V3). Each value is the minimum of three runs, except the wall-time
range, which gives the minimum and maximum. Peak RSS is the measured process
maximum in KiB. System allocator rows are:
The 1-CGU row uses the existing whole-module path. The 4- and 64-CGU rows use
`ld.lld --thinlto-jobs=<jobs>` on ARM64 Linux.

| Crate | CGUs | LLVM text bytes | Binary bytes | Instructions | Cycles | ns | Peak RSS |
|---|---:|---:|---:|---:|---:|---:|---:|
| `moq_wire` | 1 | 511,324 | 587,840 | 423,026,957 | 145,231,825 | 46,294,597–47,327,480 | 3,948 |
| `moq_wire` | 4 | 940,540 | 1,392,504 | 444,439,159 | 151,408,252 | 47,801,960–49,943,841 | 4,572 |
| `moq_wire` | 64 | 1,042,428 | 1,545,128 | 444,218,985 | 152,543,858 | 47,486,914–49,559,868 | 4,448 |
| `moq_track` | 1 | 191,676 | 223,784 | 162,335,836 | 48,306,888 | 15,246,831–16,564,810 | 1,040 |
| `moq_track` | 4 | 479,676 | 700,944 | 163,507,142 | 48,741,222 | 15,361,349–15,374,891 | 1,040 |
| `moq_track` | 64 | 524,092 | 773,560 | 171,624,793 | 51,612,472 | 16,247,356–16,277,619 | 1,040 |

The same three-run harness with the pinned ARM64 mimalloc object produced the
following rows. The object increased RSS and binary size while reducing the
allocation-heavy instruction and cycle counts:

| Crate | CGUs | LLVM text bytes | Binary bytes | Instructions | Cycles | ns | Peak RSS |
|---|---:|---:|---:|---:|---:|---:|---:|
| `moq_wire` | 1 | 692,988 | 856,672 | 368,524,339 | 137,973,496 | 45,543,810–47,001,661 | 13,540 |
| `moq_wire` | 4 | 1,122,172 | 1,661,336 | 389,450,542 | 144,257,034 | 47,218,429–48,045,911 | 14,568 |
| `moq_wire` | 64 | 1,224,092 | 1,814,000 | 389,230,372 | 145,092,103 | 47,737,485–48,022,584 | 14,612 |
| `moq_track` | 1 | 373,340 | 492,648 | 149,751,484 | 46,049,477 | 14,477,310–15,875,197 | 7,448 |
| `moq_track` | 4 | 661,340 | 969,808 | 150,979,475 | 46,429,229 | 14,625,579–14,981,226 | 7,384 |
| `moq_track` | 64 | 705,756 | 1,042,400 | 159,097,122 | 49,620,209 | 15,601,539–15,923,913 | 7,388 |

`just llvm-bench compile --runs 1 --cgus 1,4,64 moq_track` measured hosted
system builds at 3,574, 7,964 and 13,213 ms for 1, 4 and 64 CGUs, with
123,656, 154,324 and 109,616 KiB peak RSS. The corresponding mimalloc builds
took 3,602, 8,048 and 13,550 ms, with 123,660, 154,324 and 113,292 KiB.
These are single-run compile smoke measurements, while the runtime table uses
three runs.

The matched LTO control is now part of `bench.py`. A one-run ARM64 check of
`moq_track` at this head gave the following system rows, with the same source,
allocator and CGU count in each pair:

| CGUs | LTO | Instructions | Cycles | ns | Peak RSS KiB | Binary bytes |
|---:|---|---:|---:|---:|---:|---:|
| 4 | none | 169,594,822 | 50,824,054 | 15,994,447 | 1,040 | 538,160 |
| 4 | thin | 163,507,142 | 48,761,832 | 15,318,352 | 1,040 | 700,944 |
| 64 | none | 179,904,672 | 54,289,161 | 17,032,542 | 1,040 | 565,744 |
| 64 | thin | 171,624,793 | 51,668,201 | 16,248,655 | 1,040 | 773,560 |

The corresponding one-run ARM64 `moq_wire` control gave these rows:

| CGUs | LTO | Instructions | Cycles | ns | Peak RSS KiB | Binary bytes |
|---:|---|---:|---:|---:|---:|---:|
| 1 | none | 423,026,969 | 146,127,657 | 47,323,411 | 3,956 | 587,840 |
| 4 | none | 458,251,339 | 154,767,582 | 50,319,997 | 4,648 | 1,174,576 |
| 4 | thin | 444,439,171 | 151,916,675 | 48,704,652 | 4,580 | 1,392,504 |
| 64 | none | 459,978,588 | 156,326,135 | 49,798,675 | 4,572 | 1,282,144 |
| 64 | thin | 444,218,993 | 152,754,915 | 51,540,284 | 4,456 | 1,545,128 |

The same one-run compile control for `moq_wire` measured 5,470 ms and
162,296 KiB for 4 CGUs without LTO, 7,030 ms and 483,608 KiB with ThinLTO,
1,840 ms and 388,076 KiB for 64 CGUs without LTO, and 2,020 ms and 784,664
KiB with ThinLTO. These compile values are wall time and peak RSS for the
hosted link step.

These are directional smoke measurements rather than a release benchmark.
Rattle proves the pinned MIR. `mir2llvm-tv` validates the covered translation
before LLVM optimization. Linking, allocator behavior, ThinLTO behavior and
all measurements here are tested only.

The pinned x86-64 command was run on Azure with LLVM 23.1.6, Rust 1.100.1 and
the Intel Xeon 6973P-C. `just llvm-bench` uses the mimalloc object exposed as
`MIR2LLVM_TEST_ALLOCATOR` by the pinned `nix develop .#llvm` shell:

```
nix develop .#llvm --command bash -lc \
  'quest gate python3 mir2llvm/bench/bench.py run --runs 3 --cgus 1,4,64 \
   --allocator "mimalloc=$MIR2LLVM_TEST_ALLOCATOR" moq_wire moq_track'
```

The release build and gate started, but `perf` reported
`<not supported>` for both `instructions` and `cycles` before the first row.
The harness aborts before emitting a row in that case, so this run produced no
numeric instructions, cycles, wall-time, peak-RSS or binary-size row. The
counters are needed by this harness's startup subtraction, while wall time,
RSS and binary size do not themselves require PMU counters. The requested
Fedora run was also attempted, but its `perf` workload was not visible inside
the benchmark sandbox. No x86-64 numeric row is claimed from either attempt.

The pinned standard-library bundle has `library/heap` contracts and bodies,
but no linkable allocator object. No `library/heap` rows are claimed, and
mimalloc is not used as a substitute for that allocator. The hosted Rattle
self-compilation benchmark was not run on this checkout. `just hosted` only
regenerates the hosted example fixture and does not build `rattle::main`, so
no self-compilation timing is claimed.

The one-CGU system allocator remains the default until the unavailable PMU,
heap-object and hosted self-compilation lanes provide comparable data.

The direct ThinLTO copy control supports keeping the `available_externally`
cross-unit copies (`SMALL = 64`). With `SMALL = 0`, 64-CGU `moq_track` on the
same ARM64 host used 188,705,079 instructions and 56,385,461
cycles, with a 632,232-byte binary. The matched `SMALL = 64` row used
171,624,793 instructions and 51,668,201 cycles, with a 773,560-byte binary.
These are one-run controls with the benchmark's zero-round startup subtracted.

- **All facts together gain about 1%** on the large crates, and 1% to 4% of the size. `mir2rs` already tells `rustc` what can't overflow.
- On `wire_simd` they help ARM64 and hurt x86-64: fewer instructions, but 10% more cycles.
- The `noalias` is untrue, and only shows what there would be to gain. It covers public functions, as only [the signatures in the package](proving.md#the-package-of-a-crate) name a `&mut`: 47 of 2,098 functions of `moq_track`, 4 of 82 of `wire_simd`, and none of the other two. [Every pointer of `mir2rs`](../rattle/moq_track/README.md#what-each-lever-is-worth) with it, as untrue, gained at most 4%, on tracks.

## What LLVM is told

Each kind is a switch, and all are off by default. The reasons are beside the rules.

- `strict` addition, subtraction and multiplication get `nuw` or `nsw`. A `strict` division only has a divisor that fits, and a `strict` shift only an amount that does, so they get neither these nor `exact`.
- What is loaded gets the `!range` of its tag or `bool`, and `!nonnull`. Divisors that aren't 0 get an `llvm.assume`.
- **`noalias` is left out, as it doesn't follow.** LLVM's rule holds until the function returns. Rattle's borrow can end earlier: a function may give its `&mut` up, and then the same call may use that memory through another pointer. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL_DETAILS.md) says that its MIR has no aliasing rules. `mirtext` would have to print which borrows last for the whole call, and Rattle would have to prove it. Only what the allocator gives has it, as `malloc`'s result does in C. It lacks `malloc`'s `allockind`, with which LLVM drops an allocation that nothing needs and takes it as one that worked, also where no system has that much.
- **The runtime is optimized with the module**, in a library and in a hosted program of one unit, so LLVM inlines the allocator's wrapper. It may not know the `malloc`, `calloc`, `realloc` and `free` below that as C's own either, for the same reason. Each call has `nobuiltin`, the build refuses a runtime with `allockind`, and [tests](../mir2llvm/tests/stops.mir) ask for 2^62 bytes that nothing uses, in a library and in a program. Without the `nobuiltin` both take that as memory that they got. The linked runtime's own functions stand in place of our declarations, so the `noalias` above only counts where the runtime stays apart. Saying it in C too changed no count of the benchmark on ARM64. This is **tested**, and neither proven nor validated: `mir2llvm-tv` sees the IR before LLVM optimizes or links it.
- Address arithmetic isn't `inbounds` either. In MIR a pointer may hold any address, and only an access has to be in its block.

## Every platform

**`just c c_abi_models --target all` makes the library for all ten targets, on any host**, and `--target windows-x64` for one. It needs no SDK and accepts no licence: LLVM's own linkers link against [short lists](../mir2llvm/src/system.rs) of what each system's libraries have, in place of these. A name that is on no list is refused. So a library has nothing of the host in it, not even its version of glibc.

| Target | Shared | Static | Build | What ran it |
|---|---:|---:|---:|---|
| `linux-x64` | 3,152 | 1,900 | 264–277 ms | x86-64 Linux |
| `linux-arm64` | 3,184 | 1,940 | 267–270 ms | ARM64 Linux |
| `mac-arm64` | 17,312 | 1,688 | 204–209 ms | macOS |
| `mac-x64` | 4,712 | 1,760 | 206–208 ms | macOS on ARM64, under Rosetta 2 |
| `ios-simulator-arm64` | 17,312 | 1,688 | 209–220 ms | Xcode's simulator |
| `ios-arm64` | 33,392 | 1,688 | 208–212 ms | iOS 27.2.1 on a physical iPhone 12 (`just platforms ios-arm64@device`) |
| `android-x64` | 3,152 | 1,900 | 264–271 ms | Android's loader and C library, on x86-64 Linux |
| `android-arm64` | 3,184 | 1,940 | 264–271 ms | those on ARM64 Linux, and Android 16 in its emulator |
| `windows-x64` | 3,072 | 2,302 | 276–281 ms | Windows |
| `windows-arm64` | 3,072 | 2,108 | 276–282 ms | **nothing** |

Bytes of `c_abi`'s libraries at `-O3`, and the processor's time over 5 runs on ARM64 macOS. On Windows a program also needs the import library beside the DLL, of 2,806 bytes. Apple's shared ones are mostly padding, as each part starts on a page of 16 KiB.

**What a packager gets:** parts that keep to pages of 16 KiB on Android, as Google Play wants them, `@rpath/libNAME.dylib` as the install name on Apple with room for a longer one, a `soname` on Linux and Android, and a DLL that needs no C runtime of Visual Studio's. `just ci` reads all of that from the file for each target, with what the library needs and exports.

**`just platforms` makes C programs for each target, and runs those that this host can**, by the same lists. `just platforms ios-arm64@device` signs a temporary runner and uses `xcrun devicectl` to run it on the paired physical iPhone. `just platforms windows-x64@HOST:/d/src` sends them to another host. `just android` starts an Android with pages of 16 KiB in the SDK's emulator, and is the one recipe that needs something of that SDK, 5.6 GB. Its shell in the flake accepts the licence. All of them pass wherever the table says that something ran:

- **The runtime:** threads that sleep and are woken, one or all, a timeout, an aligned block that grows and shrinks, a function with a large stack, and output. Every block is counted.
- **The random functions** that go to C and back, one import and one export for each of 400 signatures, and the recorded calls of `c_abi` through the shared and the static library.
- **What the interpreter recorded** for `spike`, `varint`, `boundary`, `moq_wire` and `moq_track`, by those of their functions that take bytes and give a number. The replays of [the other three hosts](#straight-to-llvm) call every export, and `h264_transform` and `wire_simd` run only there.
- **Numbers of 128 bits.** The 64-bit Rattle MIR of [rattle/mir2llvm_wide](../rattle/mir2llvm_wide) proves panic freedom, totality and, for nonzero divisors, Euclidean division of unsigned integers and signed division truncated toward zero with the remainder signed like the dividend. The signed quotient wraps for the minimum value divided by −1. The contracts also cover the low 128 product bits, the signed overflow flag and all three shifts for counts below 128. Translation validation covers the reachable IR before optimization. ABI wrappers, integer-to-float results and rounding are tested. The platform programs check the division identities on 20 million random pairs and compare floating-point bits with reference values. Native targets refuse a product of two `i128` that has to say whether it fits, for which LLVM may call `__muloti4`, and every target refuses a cast from a float to 128 bits, for which it calls `__fixdfti` and the like. Nothing we ship proves those, so they would come from the host's own library. `just llvm gate` compiles all other operators on 128 bits for each target, and looks that the objects call nothing but our helpers.
- **Lines:** each system's own backtrace through a library, and a session of GDB, [as below](#lines-for-a-debugger).

**`just platforms ios-arm64@device`** needs Xcode, a wildcard development profile for `ai.kixel.mir2llvm.test-*` that hasn't expired, a certificate of that profile with its key in the keychain, and one paired iPhone connected by USB with Developer Mode on. It signs a temporary app, runs it with `xcrun devicectl` and uninstalls it.

On iOS 27.2.1 the iPhone passed all 24 programs. The runner checked for 16 KiB pages and ran both the normal runtime and the forced old-iOS semaphore fallback. At `-O0` and `-O3` it tested 400 random C ABI signatures across 800 functions, `c_abi` and `wide` through shared and static libraries, the recorded calls of `spike`, `varint`, `boundary`, `moq_wire` and `moq_track`, and stack backtraces. Rattle's proofs cover only the 64-bit MIR. The translator and generated code are tested.

**Limits:**

- **The Apple targets start at macOS 12.3 and iOS 16**. Before macOS 14.4 and iOS 17.4, [the runtime](../mir2llvm/src/runtime.c) waits on a dispatch semaphore per sleeper. The runtime tests exercise both paths on a recent Mac.
- **Android on Linux** has Android's own loader and C library, from AOSP, but Linux's kernel. The emulator has all of Android on ARM64.
- **A crate with a thread-local** gets a library on Linux, Apple, Android and Windows. Android uses the emulated TLS helper for API 24+, and Windows has a PE TLS directory. Thread locals with `Drop` remain refused in non-hosted libraries because C-created threads do not run `os::thread_local::destroy_all`. A static Android library also needs the bundled emulated-TLS object or compiler-rt's equivalent, and a static Windows library needs the final link to retain its PE TLS support object.
- **A library for Windows can't take a name from its process**, as `host` says it elsewhere. A DLL has to name the file that has it, which `mir2llvm` knows for CPython's: [`python3.dll` or `python3t.dll`](snek-ffi.md#python). An addon for Node is still refused.

## Lines for a debugger

**`just c c_abi_models --debug` also writes what a debugger and a crash report need**, for any target on any host. Without it, a library is the same as before, byte for byte. This is GDB in the callback of a C program, at `-O0`:

```
#1  mir2llvm_call (it=0x7fffffffe808) at ./mir2llvm/src/runtime.c:237
#2  c_abi_raw::extern-call () from libc_abi_models.so
#3  c_abi::nth (values=..., index=1, visit=...) at rattle/c_abi/src/lib.rt:40
#4  c_abi_nth () from libc_abi_models.so
```

At `-O3` LLVM puts the last three into one, and `llvm-symbolizer` shows each with an `(inlined by)`.

**A line is right or isn't there.** What nobody wrote, such as `c_abi_nth`, says that it has none. That goes for 19% to 28% of the instructions of `c_abi`'s library with its runtime.

**Where lines come from.** MIR has none, so `just lines CRATE` finds them by [the marks](proving.md#how-fast-a-crate-is) of `just rs-inspect`. That runs Rattle's compiler, so only x86-64 Linux, ARM64 Linux and ARM64 macOS can. Git has their hash in [`lines.sha256`](../rattle/spike/lines.sha256), below those of the MIR and of the sources that they are of, and other hosts [get them as they do the MIR](proving.md#mir-for-hosts-without-rattle). `--debug` refuses those of another MIR or other sources, also if only a comment changed. For a crate that has them, `just mir` finds them again, and so does `just ci` on those hosts, which fails if they differ. `spike` and `c_abi_models` have them.

| Target | What users get | What stays with you | How the two belong together |
|---|---|---|---|
| Linux, Android | `libNAME.so` | `libNAME.so.debug`, DWARF 5 | a build ID, and `.gnu_debuglink` |
| Apple | `libNAME.dylib` | `libNAME.dylib.dSYM`, DWARF 5 | the UUID |
| Windows | `NAME.dll` | `NAME.pdb`, CodeView | the PDB's GUID and name |

The static library keeps its own debug information, as a program that takes it in gets that. `strip` removes it there.

**The same input gives the same files on each host**, also these. We compared all ten targets, at `-O0` and `-O3`, between ARM64 macOS, x86-64 Linux and ARM64 Linux. No format makes that impossible. Paths start at this repository, or with `library/` in Rattle's own folder, and `just ci` refuses a library that names the folder it was made in. So a debugger needs to know where both are, as by GDB's `set substitute-path rattle /…/rattle`.

**What it costs**, only with `--debug`:

| To build, on ARM64 macOS | `-O0` | with `--debug` | `-O3` | with `--debug` |
|---|---:|---:|---:|---:|
| `moq_track` | 8.31, 422–432 ms | 13.56, 719–720 ms | 39.84, 2.6–2.7 s | 50.53, 3.3 s |
| `moq_wire` | 14.16, 700–701 ms | 21.67, 1,131–1,134 ms | 76.08, 5.0 s | 95.07, 6.1 s |

Billions of instructions, and the processor's time over 1 to 3 runs, of `mir2llvm`, `opt` and `llc`. So it is 53% to 63% more at `-O0` and 25% to 27% at `-O3`. Lines alone were 32% and 9%, and the names and types of parameters are the rest. The object of `moq_wire` grows from 0.6 to 3.7 MB at `-O3`, nearly all of which stays with you.

| What users get is larger by | `moq_track` | `moq_wire` |
|---|---:|---:|
| x86-64 Linux | 9.6% | 7.5% |
| ARM64 Android | 9.5% | 8.3% |
| ARM64 macOS | 10.3% | 8.5% |
| x86-64 macOS | 0.0% | 0.0% |
| x86-64 Windows | 3.9% | 3.0% |

That is a library at `-O3` after stripping, and **all of it is tables for a way up the stack**, which each function gets as `clang` has them. On Windows and macOS the system's own backtrace loses its way without them, or leaves our function out. On Apple's systems each function also sets its frame pointer, as Apple's rules want. The code is otherwise the same, but for 8 and 100 bytes in two of ten builds.

| | How we know |
|---|---|
| The line of each call to C is one that has that call in the source, also where LLVM put the function into another | **Tested** for all ten targets at `-O0` and `-O3`, by `llvm-symbolizer` in `just ci`. It gets only the library, and has to find the rest |
| Every other instruction has a line of its own function, or none | **Tested** there too. In `spike` each statement also has its line at `-O0` |
| A system's own `backtrace`, called from C below ours, goes through the library to `main`, and its addresses have the right lines | **Tested** by `just platforms` on x86-64 and ARM64 Linux, both of Android, x86-64 Windows, ARM64 macOS, the iOS simulator and a physical iOS ARM64 device |
| Parameters have the names of the source | **Tested** for all ten targets, from the file |
| A debugger goes from line to line, and shows the right values | **Tested** with GDB on x86-64 Linux alone. LLDB reads the macOS library, but can't run it where macOS's Developer Mode is off, and no debugger of Windows' has seen a `.pdb` |

**Limits:**

- **A value that no register has any more is `<optimized out>`**, also at `-O0`, as nothing is written to memory for a debugger.
- **A `mut` parameter that something points to has a name and no value**, as `visit` above. MIR doesn't tell it from a `let mut` that it was copied to.
- **Types are as poor as in MIR.** Fields are `_0` and `_1`, a pointer leads nowhere, and an enum is only as large as it is. Local variables aren't there.
- **GDB shows the line before it for an instruction without one** in the middle of a function, as it does with `clang`'s. LLVM's tools and LLDB say that there is none.

## For the web

**This is the backend of `snek js`**, as we recommended and [the maintainer accepted](https://github.com/kixel-ai/snek/pull/558#issuecomment-8133626148). `Target::Wasm32` writes the same MIR for `wasm32-unknown-unknown`, with a linear memory and an allocator of its own, and on MoQ's cores [it is smaller and faster at once](#beside-mir2rs):

- **24% to 56% fewer gzipped bytes** for a package of the same exports, with all of its JavaScript, at `-Oz`.
- **1.6 to 5.1 times as fast** on the recorded cases of MoQ's five larger cores at `-Oz`, and 2.5 to 8.4 at `-O3`, which is as fast as `mir2rs` through `rustc`.
- **It takes what the former WebAssembly GC backend refuses:** `HashMap`, `dyn`, function pointers and all operators on `i128` and `u128` but casts from floats. Nothing has to infer what a pointer leads to, or replace a function of Rattle's library.
- **It refuses a `#[non_exhaustive]` type whose fields or variants it exposes.** An opaque handle can carry the attribute.
- **One translator to keep, for native code and the web.** `mir2llvm-tv` [checks what it writes for both](#what-is-validated-for-wasm32).

**What it costs:** nobody collects a handle that JavaScript forgets. A program has to dispose of each one, or run a request in an [arena](#handles-regions-and-arenas). And tiny modules are larger, by the allocator: `varint` by 579 bytes and [`comb`](https://github.com/kixel-ai/snek/tree/11b69a72d/rattle/comb), a filter that we since deleted, by 1,006, with the same glue counted for both, where `comb` is slower too.

| | How we know |
|---|---|
| The 64-bit MIR of each crate does what its contracts say | **Proven** by Rattle. That says nothing of 32 bits |
| A package gives what Rattle's interpreter recorded, and leaves no block behind | **Tested** in Node, Bun and headless Chromium at `-O3`, and in Node at `-Oz`, on all recordings of `varint`, `fir`, `moq_auth`, `moq_wire`, `moq_route`, `moq_track`, `qmux` and `moq_jitter`, on `moq_model` with its `HashMap` and on `boundary` with a `dyn`, by [`web.rs`](../mir2llvm/tests/web.rs) |
| A strict operator, a division, a shift or a cast traps where its result doesn't fit | **Tested** for each of them and each type of number, against `BigInt` in the same engines |
| It refuses [what it can't do at 32 bits](#what-it-refuses-at-32-bits) | **Tested**, [each by its name](../mir2llvm/tests/web/translate.rs) |
| The [runtime steps](../rattle/mir2llvm_wasm_rt) and [integer helpers](../rattle/mir2llvm_wide) meet their contracts | **Proven** by Rattle for 64-bit MIR. The allocator uses explicit 32-bit sizes and addresses |
| The steps integrate with the [C driver](../mir2llvm/src/wasm32.c) and [libcall wrappers](../mir2llvm/src/libcall.rs) | **Tested** against an allocator model and JavaScript `BigInt`, with a disassembly check for recursive calls |
| The [binding](../mir2llvm/web.mjs) checks moves, loans, UTF-8, arenas the [kind and length of each array](../mir2llvm/tests/web/arrays.mjs) and the [numbers of each list](../mir2llvm/tests/web/lists.mjs), and its declarations type-check | **Tested** in the same engines. The [consumer](../mir2llvm/tests/consumer.mts) runs on it unchanged |
| `clang`, `llvm-link`, `opt`, `llc`, `wasm-ld`, `wasm-opt` and the engines | Trusted |

`just llvm-web` runs all of that, and `just ci` does when one of its files changes. The driver supplies the heap base, reads and grows memory, follows the requested links, copies or clears bytes and traps on abort. The Rattle steps compute the class, padding, allocation or growth request and arena state. The module has no imports and runs one step at a time. The driver can retry a step once after growth because a failed step preserves the heap.

The [linker](../mir2llvm/src/web/package.rs) offers all fifteen wide helpers in a lazy archive. Even a checked 64-bit product can introduce a call to `__multi3` during lowering. The helper uses 32-bit partial products, and runtime modules carry `"no-builtins"` so LLVM cannot replace the byte comparison with a recursive `memcmp`. The linker drops unreferenced sections.

To make a package:

```sh
just js moq_auth moq_wire --size --out .tmp/web   # or `just js FOLDER` for a library.toml folder
```

`snek js` joins the crates into one module (at `-O3` without `--size`). For single-export or custom-feature experiments (`--export PATH`, `--features +simd128`), use `nix develop .#llvm --command cargo run --release -p mir2llvm --example web -- ...`; `+simd128` takes 2 to 3% off `moq_auth` and `moq_wire` where an engine has SIMD.

**`+simd128` is refused for now.** LLVM 23's `llc` [shifts lanes of 8 and 16 bits to the right wrongly](https://github.com/kixel-ai/snek/issues/873) with it, and LLVM can make such a shift of scalar code too. So a build that asks for `simd128` first has [`llc` compile five such shifts](../mir2llvm/src/web/simd128.rs), once for each `llc` in a process, and fails if one is wrong or `llc` can't say. An `llc` with all five fixed passes with no change here. Builds without the feature ask nothing. This is a test for one bug, and proves nothing of the rest of `llc`.

### Handles, regions and arenas

[`snek-ts`](../snek-ts/src/lib.rs) writes the declarations, so the generated names and arguments match the calls: `api.moq_auth.Claims.make`, `split`, `validate`. What differs is who frees memory.

```js
import { load } from "./index.mjs";

const api = await load();

// One value at a time.
const text = api.types.String.make("demo");
text[Symbol.dispose]();

// Or all that a request made, at once. Nothing in it can be used after.
const isValid = api.arena(() => {
    const claims = api.moq_auth.Claims.make({ root: api.types.String.make("demo"), publish, subscribe });
    return api.types.Result_unit_moq_auth_decide_Refused.split(api.moq_auth.Claims.validate(claims)).tag === "Ok";
});
```

- **A handle is a block of the module's memory.** A call that takes it by value consumes it, and so does `split`. Any other stays until its `[Symbol.dispose]`, or `using`.
- **`arena(run)`** puts the allocator back to where it was, so it frees whatever `run` made in one step, without a call for each. `run` can't wait, and handles from outside can't go in. A package has none if one of its statics could keep what an arena frees, and says so.
- **Bytes go in without a copy:** `reserve(length)` gives a region of the module's memory. Use `region.write(bytes)` for a checked copy, `region.readBytes()` for a fresh copy, or `region.fill(callback)` for a synchronous zero-copy fill. Pass the region to lend it. `release` frees it, and what still borrows from it is refused after. `RegionPool` keeps revocable leases for frames in flight.
- **Numbers come out without a copy where no write can break them:** `withView(handle, callback)` gives the matching TypedArray only for the callback, for a `Vec<T>` or `&mut [T]` of fixed-width integers or `MaybeNan` floats. JavaScript has no read-only TypedArray, so it refuses each shared `&[T]`, plain `f32` and `f64`, which are never NaN, and a list that another handle still borrows. Use `copyOut` for those. It also refuses `String`, `&str`, `usize`, `isize`, 128 bits, re-entrant calls and thenables. `copyOut`, `copyBytes` and `copyText` are copies, by name.
- **A list of fixed-width numbers is the matching typed array:** `Vec_u64.split`, like `copyOut` of a `Vec<u64>` or a `&[u64]`, gives a `BigUint64Array`, by one copy of its memory. `f32` and `MaybeNan<f32>` have a `Float32Array`. `make` and `copyIn` take that kind, copied at once, or whatever else gives numbers, each of which is checked. A NaN is refused in a list of `f32` or `f64`, and not of `MaybeNan`. A list of `bool`, `u128`, `i128`, `usize` or `isize` stays an array, whose words are `bigint`s. The `map` of a typed array gives another one, so use `Array.from(list, String)` for anything but numbers of its kind.
- **A `[T; N]` of fixed-width numbers is a typed array, always a copy:** `[u8; 32]` is a `Uint8Array` of 32, `[u64; 2]` a `BigUint64Array` of 2, by value, in a public field, an `Option` or a `Vec`. JavaScript has to pass that kind with exactly `N` elements. Another kind is a `TypeError`, another length a `RangeError`, and either leaves each handle as it was. No declaration says the length, as TypeScript has no such type.
- **A type with a private field is opaque, whatever that field is.** The package has its size, its alignment and how to drop it, and nothing of its fields.
- **A trap ends the instance**, as with WasmGC, since memory may be halfway through a change.

An arena isn't faster for small requests: [neither below](#beside-mir2rs) gains from one, as `split` and `validate` consume all handles anyway. It is what makes a forgotten handle harmless.

### At 32 bits

Rattle proves its library for 64 bits, and [can't for 32 yet](https://github.com/kixel-ai/snek/blob/70d23f4322736171a484aa692c43f1f4241a4123/rattle/stdlib32/README.md). So nothing that a proof said goes to LLVM on this target, as with `mir2rs`:

- **Each `.strict` operator, division, shift and cast is tested, and traps** in place of an overflow. The text has no `nsw`, `nuw`, `nneg`, `inbounds`, `!range` or `llvm.assume`, and `Wasm32Options` has no facts to turn on. Traps of the checks that the 64-bit proof covers never happen.
- **Sizes and offsets are [`rattle-lower`'s](../rattle-lower) for 32 bits**, for types, statics, and constants that `size_of` gives. A lent `usize` or `isize` slice therefore has a four-byte stride, and JavaScript must fill it with `Uint32Array` or `Int32Array`-width values.

#### What it refuses at 32 bits

By the name of the construct, and of the function that has it:

- A constant or a static of an `usize` or `isize` past 32 bits, and whatever else [needs 64](https://github.com/kixel-ai/snek/blob/70d23f4322736171a484aa692c43f1f4241a4123/rattle/stdlib32/README.md#what-needs-64-bits). That includes each negative constant of an `isize`, as MIR has those as large numbers.
- A static with an address inside of another static, but for its start. Rattle counts how far in it is by the layouts of 64 bits.
- `Atomic<u64>` and `Atomic<i64>`, and `to_le_bytes` and its like of an `usize` or `isize`, which have 8 bytes.
- **`usize::BITS`, which Rattle's `core` has as 64.** MIR has only the number, so `mirtext` [records](proving.md#the-package-of-a-crate) in `needs_64bit` each `BITS` that isn't of a type with a fixed size, and a package with any is refused. In the library only `{:p}` reads it, which is refused where a program can reach it.
- Threads, `Wait`, `Wake`, `spin_loop`, `asm fn`, pages of memory and other calls of a system. A `Mutex` wakes others when it unlocks, so one is refused too.
- A float's remainder, `mul_add`, and casts from floats to 128 bits, for which the runtime has no code.
- An array of anything but numbers of 8 to 64 bits, by value or in a public field: `bool`, `usize`, `isize`, `u128`, `i128`, structs and other arrays. A reference to any array is refused too, as only Rust has a rule for one.
- What JavaScript could break: an export with a `requires`, a returned reference, a `&mut` to a number, and a callback. A slice of `usize` or `isize` is accepted with four bytes per element in wasm32 linear memory, as `moq_jitter`'s `expect` takes. These are 32-bit words even though their MIR integer type is 64 bits.

#### What no error shows on wasm32

- **A wrapping operator on an `usize` wraps at 32 bits, and `as usize` from a `u64` cuts there,** if MIR has them as `wrapping` or `truncating`. `mir2rs` does the same. Rattle's own `as` never cuts, and traps here.
- **A program may ask for more than there is:** 4 GiB at most, and 2 GiB for a block. The allocator then fails as Rattle lets it, and `web.mjs` throws a `RangeError` before it takes any handle.
- **A block never goes back to the engine.** Freed ones are used again for the same size, so memory stays at its peak.

### Beside `mir2rs`

`just web-bench` measures all of this, and stops if an answer isn't Rattle's interpreter's. The package sizes are of x86-64 Linux with LLVM 23.1.6, Binaryen 133 and gzip 1.15, on 2027-01-01. The sizes of the modules below them are the pinned ARM64 Linux measurements for `mir2llvm` (with the Rattle runtime steps) and `mir2rs`. The timing tables and the former backend's sizes come from an earlier x86-64 Linux run with a load of 39 to 67 on 64 threads, when `mir2llvm` used the C runtime. On that shared host differences below a quarter say little.

**Whole packages of the exports that `snek js` gives by default**, `gzip -9` of the Wasm, and of all three files that a page loads. The former WebAssembly GC backend has one kind, which `wasm-opt -O3` made. Its packages had a fourth file, whose JSON is now only in the Wasm:

| | Exports | the former WebAssembly GC backend | `mir2llvm -Oz` | `mir2llvm -O3` | Smaller at `-Oz` |
|---|---:|---:|---:|---:|---:|
| `moq_auth` | 41 | 55,153 / 65,466 | 39,848 / 49,852 | 50,933 / 60,937 | 24% |
| `moq_wire` | 24, and 10 for the former | 129,748 / 145,483 | 93,300 / 103,304 | 121,954 / 131,958 | 29%, with 14 more exports |
| `moq_wire`, read only | 1 | 55,354 / 67,693 | 38,971 / 48,975 | 49,749 / 59,753 | 28% |
| `moq_wire`, read and write only | 2 | 75,490 / 88,009 | 48,846 / 58,850 | 66,227 / 76,231 | 33% |
| `moq_wire`, per-message read and write | 14 | — | 29,754 / 39,758 | 36,694 / 46,698 | — |
| `moq_route` | 55 | 627,815 / 639,271 | 272,170 / 282,174 | 571,886 / 581,890 | 56% |
| `moq_track` | 73 | 165,355 / 176,014 | 102,741 / 112,745 | 150,325 / 160,329 | 36% |
| `qmux` | 52 | 149,936 / 160,473 | 86,266 / 96,270 | 118,705 / 128,709 | 40% |

The `moq_wire` package with only its generic `read` and `write` exports is 48,846 bytes of Wasm and 58,850 bytes with the three files that a page loads, gzipped for wasm32 at `-Oz`. That is above [#173](https://github.com/kixel-ai/snek/issues/173)'s 40 kB (40,960 bytes) lite-07 target. The package therefore also exports additive `read_*` and `write_*` entrypoints for GROUP, DATAGRAM, SETUP, ANNOUNCE, SUBSCRIBE, TRACKS and GOAWAY. Those fourteen per-message exports measure 29,754 bytes of Wasm, 8,298 of `index.mjs` and 1,706 of `shared.mjs`, 39,758 bytes in all. The generic exports remain for compatibility.

**`just ci` fails if those fourteen exceed the target.** [`messages_fit_their_budget`](../mir2llvm/tests/web.rs) builds that package, prints the size of each file, checks that a budget one byte below the measured total is refused, and refuses any file that it doesn't know. The JavaScript ships [without its indentation and the comments on lines of their own](../snek-ts/src/lib.rs), which needs no other tool. Names and line breaks stay, so an error's stack is readable, and a test has Bun's parser compare it with its source.

**Modules of only the recorded cases**, `-Oz` / `-O3`, with the JavaScript that lends a slice. That is 820 bytes, but the former backend's column was measured with an earlier 415. This is the only comparison with `mir2rs`, which has no JavaScript for objects:

| | `mir2rs` | the former WebAssembly GC backend | `mir2llvm` |
|---|---:|---:|---:|
| `varint` | 14,155 / 13,969 | 1,416 / 1,357 | 2,519 / 2,500 |
| [`comb`](https://github.com/kixel-ai/snek/tree/11b69a72d/rattle/comb), since deleted | 14,435 / 14,140 | 1,610 / 1,613 | 3,135 / 2,906 |
| [`fir`](../rattle/fir/README.md), which replaced it | 13,112 / 1,086 | — | 2,004 / 1,869 |
| `moq_auth` | 46,393 / 56,333 | 55,364 / 51,658 | 36,730 / 46,498 |
| `moq_wire` | 169,800 / 231,776 | 257,580 / 251,348 | 154,575 / 215,513 |
| `moq_route` | 243,482 / 534,540 | 622,439 / 611,211 | 265,105 / 562,785 |
| `moq_track` | 104,825 / 150,108 | 156,096 / 153,631 | 91,304 / 135,037 |
| `qmux` | 100,438 / 142,359 | 163,659 / 160,207 | 90,423 / 124,110 |
| `moq_mux_core` | 33,310 / 38,923 | 27,016 / 25,991 | 20,828 / 26,173 |
| `slab` | 24,665 / 25,491 | 15,522 / 14,977 | 11,761 / 13,764 |
| `moq_json` | 20,882 / 22,472 | 11,652 / 11,121 | 9,918 / 12,281 |
| `moq_msf` | 34,051 / 39,236 | 34,359 / 30,677 | 22,529 / 28,169 |

`mir2rs -Oz` stays smaller on `moq_route` alone, by 8%. In the earlier timing run it took 0.7 to 1.5 times as long as ours at `-Oz` on MoQ's cores.

**The recorded cases**, every fifth, in ms, in Node / Bun / Chromium. The last column is the time of the former WebAssembly GC backend beside ours at `-Oz`, as the geometric mean over the functions:

| | `mir2rs -O3` | `mir2rs -Oz` | `WasmGC -O3` | `mir2llvm -Oz` | `mir2llvm -O3` | WasmGC beside `-Oz` |
|---|---:|---:|---:|---:|---:|---:|
| `moq_auth` | 1.01 / 0.881 / 0.945 | 2.02 / 1.75 / 1.96 | 2.33 / 3.07 / 1.91 | 1.35 / 1.24 / 1.29 | 0.904 / 0.851 / 0.878 | 2.1 / 2.7 / 1.7 |
| `moq_wire` | 1.58 / 1.48 / 1.45 | 3.08 / 2.63 / 2.66 | 6.71 / 8.57 / 5.83 | 2.35 / 2.19 / 2.34 | 1.46 / 1.42 / 1.34 | 2.6 / 3.3 / 2.3 |
| `moq_route` | 17.1 / 15.3 / 18.9 | 47.5 / 31.3 / 50.4 | 128 / 161 / 136 | 28 / 20.6 / 33.4 | 14.7 / 13.2 / 16.2 | 3.6 / 4.7 / 3.0 |
| `moq_track` | 24.4 / 24.9 / 24.6 | 29.1 / 27.8 / 28.8 | 178 / 125 / 130 | 31 / 26.4 / 26.4 | 27.4 / 24.2 / 23.8 | 3.7 / 5.1 / 3.0 |
| `qmux` | 0.647 / 1.05 / 1.05 | 1.18 / 1.22 / 1.57 | 2.98 / 3.75 / 3.58 | 1.67 / 1.32 / 2.15 | 0.679 / 1.03 / 0.918 | 1.7 / 2.7 / 1.6 |
| `moq_mux_core` | 0.0312 / 0.0338 / 0.0332 | 0.05 / 0.0519 / 0.0546 | 0.0811 / 0.108 / 0.0752 | 0.0505 / 0.0521 / 0.0536 | 0.0338 / 0.0361 / 0.0355 | 1.5 / 2.0 / 1.4 |
| `slab` | 0.0754 / 0.0962 / 0.109 | 0.132 / 0.147 / 0.195 | 0.213 / 0.25 / 0.289 | 0.0856 / 0.0894 / 0.131 | 0.0558 / 0.0622 / 0.0758 | 2.3 / 2.6 / 2.0 |
| `moq_json` | 0.0159 / 0.0194 / 0.0155 | 0.0426 / 0.0456 / 0.0411 | 0.0594 / 0.0638 / 0.0482 | 0.0375 / 0.0323 / 0.0343 | 0.0153 / 0.0149 / 0.0152 | 1.4 / 1.8 / 1.4 |
| `moq_msf` | 0.0476 / 0.0531 / 0.0463 | 0.114 / 0.108 / 0.112 | 0.128 / 0.171 / 0.115 | 0.097 / 0.0984 / 0.0937 | 0.0489 / 0.0556 / 0.0454 | 1.3 / 1.8 / 1.3 |
| `comb`, 960 samples, µs | 2.33 / 2.87 / 2.56 | 3.97 / 5.37 / 4.13 | 1.74 / 2.57 / 1.77 | 2.95 / 4.98 / 3.2 | 1.98 / 2.94 / 2.14 | 0.6 / 0.5 / 0.6 |
| `varint::value` from a `Uint8Array`, ns | 83.6 / 198 / 97.3 | 75.9 / 204 / 106 | 89.4 / 194 / 99.8 | 99 / 197 / 92.1 | 74.9 / 196 / 91.5 | 0.9 / 1.0 / 1.1 |
| `BTreeMap<u64, u64>`, ns for a key |  |  | 84.6 / 142 / 72.8 | 74.6 / 104 / 71.5 | 33.8 / 49.8 / 32.7 | 1.1 / 1.4 / 1.0 |

- **`comb` is where WasmGC wins**, by 13% to 21% of its time at `-O3`. At `-Oz` it takes about twice as long. SIMD changes nothing. The likely cause is its additions of `usize`, each of which is tested here at 32 bits, but we didn't measure that alone.
- **A `BTreeMap` gains little at `-Oz`**, and takes less than half of the time at `-O3`.

**Requests through the whole package**, in µs, with everything that JavaScript does for them:

| | the former WebAssembly GC backend | `mir2llvm -Oz` | in an arena | `mir2llvm -O3` | in an arena |
|---|---:|---:|---:|---:|---:|
| Make and check the claims of a token | 17.4 / 31.2 / 22.1 | 17.8 / 14.6 / 17.9 | 18.9 / 18.8 / 18.9 | 15.5 / 17.4 / 16.7 | 16.6 / 14.6 / 17.5 |
| Read a GROUP, and its fields | 4.92 / 16.1 / 6.55 | 4.84 / 6 / 4.4 | 6.85 / 6.65 / 4.72 | 6.78 / 5.77 / 4.17 | 6.23 / 6.06 / 5.65 |

Here the binding is nearly all of the time, and both have much the same one.

**MoQ's loops through real streams, and WebCodecs in Chromium**, in µs for a frame. [How they work](#for-the-web) is the same for all: each has the payload in its module's memory, or for `whole` a copy of it. `mir2rs` runs the same functions here:

| | the former WebAssembly GC backend | `mir2llvm -O3` | `mir2rs -O3` |
|---|---:|---:|---:|
| Receive audio, 200 B | 1.16 / 0.434 / 1.23 | 1.51 / 0.382 / 1.15 | 1.39 / 0.379 / 1.07 |
| Receive a P-frame, 8 kB | 4.55 / 3.62 / 11.9 | 4.76 / 3.61 / 11.9 | 4.49 / 3.55 / 11.7 |
| Receive a P-frame, 64 kB | 27.5 / 22 / 79.7 | 27.7 / 22 / 80.3 | 27.8 / 22 / 79.7 |
| Receive a keyframe, 256 kB | 117 / 94.5 / 358 | 115 / 91.9 / 362 | 111 / 93.9 / 354 |
| Publish audio, 200 B | 0.678 / 0.751 / 3.03 | 0.613 / 0.646 / 2.93 | 0.62 / 0.612 / 2.87 |
| Publish a P-frame, 8 kB | 1.06 / 1.13 / 4.02 | 0.987 / 1.01 / 3.77 | 0.974 / 1.01 / 3.57 |
| Publish a P-frame, 64 kB | 6.6 / 7.44 / 9.67 | 6.22 / 7.14 / 9.67 | 6.58 / 7.18 / 9.67 |
| Publish a keyframe, 256 kB | 23.6 / 26.3 / 41.3 | 23.9 / 26.4 / 41.9 | 24.3 / 26.4 / 40.6 |
| Receive a datagram, 1.2 kB | 1.93 / 1.66 / 4.57 | 1.84 / 1.35 / 4.57 | 1.69 / 1.35 / 4.38 |
| Publish a datagram, 1.2 kB | 1 / 0.862 / 3.2 | 0.902 / 0.747 / 3.52 | 0.88 / 0.753 / 3.2 |
| Control, 16 B, alone | 1.85 / 2.92 / 5.08 | 1.51 / 1.37 / 4.45 | 1.48 / 1.3 / 4.38 |
| Control, 16 B, 8 in a chunk | 1.35 / 1.91 / 1.56 | 0.702 / 0.626 / 1.09 | 0.697 / 0.628 / 1.13 |
| Scan 64 kB | 225 / 354 / 170 | 56.1 / 54.8 / 52.5 | 46.2 / 45.2 / 37.5 |
| Scan 256 kB | 1,004 / 1,406 / 718 | 240 / 226 / 218 | 209 / 185 / 160 |
| Publish a P-frame, 64 kB, whole | 115 / 119 / 124 | 24.8 / 25.7 / 52.7 | 24.6 / 25.5 / 53.3 |
| Publish a keyframe, 256 kB, whole | 564 / 476 / 557 | 111 / 116 / 255 | 114 / 115 / 261 |

- **Moving frames is a tie**, as the browser is most of it.
- **What reads every byte isn't:** a scan is 3.0 to 6.5 times as fast, and to publish a payload that the module writes itself is 1.7 to 5.1 times as fast.

### What is validated for wasm32

Three kinds of claim, which never add up to one:

| | What it is about |
|---|---|
| **Proven** by Rattle | Only the MIR with 64 bits. At 32 bits neither a crate nor `core`, `alloc` and `std` are proven, which [waits for Rattle](https://github.com/kixel-ai/rattle/issues/11) |
| **Validated** by [`mir2llvm-tv`](#each-function-against-its-mir), with Z3 and Bitwuzla | From that MIR to LLVM's text for wasm32 before `opt`, with addresses, layouts and `usize` of 32 bits. Covered web wrappers and `Description` layouts are checked independently, including tags, offsets and strides. Where each `strict` operator has a result, both sides do the same. Where one has none, LLVM gets to `llvm.trap`, with nothing undefined before it |
| **Tested** alone | [`libcall.rs`](../mir2llvm/src/libcall.rs), [`wasm32.c`](../mir2llvm/src/wasm32.c), `clang`, `llvm-link`, `opt`, `llc`, `wasm-ld`, `wasm-opt`, [`web.mjs`](../mir2llvm/web.mjs), what a package has for JavaScript and TypeScript, and the runs in Node, Bun and Chromium |

**`just ci` validates 41 crates and four files for wasm32**, which is every covered crate but the C bindings and `loudness`, whose exports have no LLVM there. The checker also validates unsigned `repr.valid` intervals at construction, transmute, store, and static-initializer sites. Remaining 32-bit assumptions about `NonNull`, `bool`, memory and indices stay conditional. The gate also checks the web export wrappers and their metadata of `boundary`, `collections`, `moq_auth` and `moq_wire`, while `qmux` remains tested only. JavaScript engines and generated runtimes remain tested only.

**How it goes past a test.** LLVM has a branch to the function's one `llvm.trap` for each operator that may have no result: a sum, a shift, a division, a cast or a negation, and one for all lanes of a vector. At each, the checker has two goals. Where MIR has a result, the condition holds, so a trap never replaces an answer. And where the condition holds, MIR has a result, so nothing goes on with a wrong one. What LLVM does before the branch may not count on the operator, so a `udiv` or a `load` that comes too early is refuted. MIR's own `abort` is another call, and neither stands for the other.

**It sees a mistake**, which is **tested** on [small modules](../mir2llvm-tv/tests/wasm32.rs) with one thing wrong each: a test that is missing, inverted, off by one or of the other sign, one that traps where there is an answer, a division, a shift, a cast or a `load` before its test, a write on the wrong side of one, `or` for `and` over the lanes, `abort` for a trap and the reverse, and an offset by the layout for 64 bits.

**What it takes for granted at 32 bits:**

- **MIR faults at no index, access of memory or value.** Rattle proves that for 64 bits alone. Where MIR has `unreachable` or a `transmute` between two sizes, LLVM has to trap or abort.
- **`report` does nothing and gives 0**, as `mir2llvm` leaves out the message of a panic there.
- **A function pointer comes from the module.** Rattle takes `usize` for `u64`, so a pointer to a function with one could be called with the other, which traps in WebAssembly. The checker refuses a module in which a call by a pointer and a function whose address is taken differ in that alone. It sees none that comes from outside.

It refuses by name a direct call whose types are only the same with 64 bits, and an `usize` or `isize` constant past 32 bits. There are no facts to validate, as the text for wasm32 has none.

## What it lacks for a binding

- **A rule for closures**, and for what a module of Rust stands in for. It refuses both.
- **[Debug information](#lines-for-a-debugger) of local variables**, of enums and of what a pointer leads to.
- **An iOS hardware run separate from the default `just ci` gate.** The dedicated `just platforms ios-arm64@device` run on mini's physical iPhone 12 with iOS 27.2.1 covers the runtime and its old-iOS fallback, 400 random C ABI signatures across 800 functions, `c_abi` and `wide` replay, `moq_wire` and `moq_track` replay, and backtraces.
- **Runs on ARM64 Windows.** It is [only compiled](#every-platform) until ARM64 Windows hardware is available.
- **Runtime boundaries.** Tests cover the C driver, ABI wrappers, integer-to-float conversions and `roundeven`. The proofs of [integer arithmetic](../rattle/mir2llvm_wide) and [allocator steps](../rattle/mir2llvm_wasm_rt) end at MIR.
