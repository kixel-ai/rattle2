# Straight to LLVM

<!-- proven -->
| Claim | How we know |
|---|---|
| [`mir2llvm`](#straight-to-llvm) writes LLVM's IR without `rustc`, and its objects compute what the MIR says | **Tested**, [in detail](#straight-to-llvm) |
| That IR, before LLVM optimizes it, means what the MIR does, for each function of nine crates | **Validated** by [`mir2llvm-tv`](#each-function-against-its-mir) with Z3 and Bitwuzla. That is no proof of Rattle's, and trusts more, [in detail](#each-function-against-its-mir) |
| With `--debug`, debuggers and crash reports show the lines of the `.rt` source in it, and the names of parameters | **Tested**, [in detail](#lines-for-a-debugger). No proof covers a line |
<!-- /proven -->

[`mir2llvm`](../mir2llvm) writes LLVM's IR, as text, from the same MIR as `mir2rs`, without `rustc`. **It will be the backend of every native binding of [`snek ffi`](snek-ffi.md#other-languages-without-rust2)**, with no Rust in between. `mir2rs` stays for callers in Rust, which can then move to Rattle crate by crate. **Nothing ships it yet**: [what it lacks](#what-it-lacks-for-a-binding) is below.

**The reasons are build time and correctness, not the speed of the code.**

- **An unoptimized build from nothing takes a 7th to a 15th of the time** of `mir2rs` and `rustc`: 1.2 s of the processor's time for `moq_wire`, in place of 18 to 20 s. After an edit it is 1.7 to 7 times faster.
- **An optimized build takes a third of the time on small crates, and a bit more than half on large ones**: 8 to 10 s for `moq_wire`, in place of 16 to 17 s. LLVM is nearly all of that.
- **Rust is a poor step on the way from Rattle to C.** Its rules for `unsafe` code, such as those for aliasing, come on top of what the MIR says, and `mir2rs` has to keep them all. Without it there is no `rustc` to trust, and whoever builds a binding needs no Rust toolchain.
- **The code is as fast as that of `mir2rs`, and slower than that of Rattle's own compiler**, which [is faster by 8% to 39% of the cycles](#what-it-builds) on five of six crates. What Rattle proved gains about 1%.

`just ci` tests it when it, [`rattle-ir`](../rattle-ir), `mir2rs` or the MIR of one of these crates changes. That takes 50 to 70 seconds of the processor's time, of which `moq_wire` at `-O3` is 11, `moq_track` 9 and [all calls of C and CPython](../rattle/c_abi/README.md#a-library-that-c-calls) 8 on x86-64. On ARM64 Linux and on a Mac it runs the same, and skips nothing. It makes a library for [each other target](#every-platform) too and looks at the file, but only `just platforms` runs those. Each crate runs once at `-O0`, with AddressSanitizer and a test of each fact, and all but `moq_track` once at `-O3`, where LLVM is told the facts. `just llvm` also runs each kind of fact alone and compiles all crates for each target, in 7 minutes of the processor's time. `just llvm-bench run` and `just llvm-bench compile` measure it.

| | How we know |
|---|---|
| The objects of `spike`, `boundary`, `varint`, `h264_transform`, `wire_simd`, `moq_wire` and `moq_track` compute what the MIR says | **Tested.** Every export gives what Rattle's interpreter recorded, at `-O0` and `-O3`, with no facts, with each kind alone and with all, on x86-64 Linux, ARM64 Linux and ARM64 macOS. |
| They stay inside their memory and leak none, and each fact holds | **Tested** on the same calls, with AddressSanitizer, which also looks for leaks, and in a build that checks each fact where it is used. The [runtime](../mir2llvm/src/runtime.c), 238 lines of C for allocation, `abort`, a wait on an address, output and [a call by address](../rattle/c_abi/README.md#a-library-that-c-calls), also runs with UndefinedBehaviorSanitizer |
| They work on x86-64 macOS under Rosetta, the iOS simulator, Android on both processors and x86-64 Windows | **Tested**, on [fewer calls](#every-platform) |
| They work on an iPhone and on ARM64 Windows | **Not tested.** They are only compiled, and `clang` has the same data layout for each |
| It refuses what it has no rule for | **Tested**, by [name](../mir2llvm/tests/translate.rs). That includes what `boundary` takes from Rust: its stand-ins, and four exports that call a closure |
| `mirtext`, `rattle-ir`, `opt`, `llc` and `clang` | Trusted |

**`noalias` on two equal pointers** goes unseen in every translated crate, as no recorded call passes one address twice. Only [a function that we wrote for it](../mir2llvm/tests/small.mir) has two such pointers.

## Each function against its MIR

[`mir2llvm-tv`](../mir2llvm-tv) reads the MIR and the IR that `mir2llvm` wrote for it, with all facts on and before `opt`, and shows for each function that whatever MIR defines, LLVM does the same: for all inputs and any number of rounds of a loop, and not only for the calls that a test makes. `just ci` runs it when `mir2llvm`, `rattle-ir` or the MIR of one of these crates changes, in 5 seconds after its build.

| | How we know |
|---|---|
| Each function returns the same, writes the same to memory, and calls, waits and does atomics with the same arguments in the same order | **Validated**: Z3 or Bitwuzla decides what isn't the same term already |
| It reads and writes only memory that MIR does there, divides and shifts by what LLVM defines, and computes with no byte that nobody set | **Validated**, the same way |
| Each `nuw`, `nsw`, `nneg`, `exact`, `!range`, `!nonnull`, `llvm.assume`, `unreachable`, alignment and `noalias` holds | **Validated**, from what MIR's `strict` operators and valid values say. A `noalias` parameter of a function with a loop is refused, and `mir2llvm` writes none |
| Statics have the right bytes, a `dyn` has a case for each type that can be there, and a function that C calls passes on its arguments | **Validated** |
| It sees a mistake | **Tested** on [18 small modules](../mir2llvm-tv/tests/controls.rs) with one thing wrong each: `<=` for `<`, an element past the end, another field, a swapped lane, `nsw` where it wraps, `exact` where there is a rest, a `!range` without the last tag, `noalias` on equal pointers, a loop that starts or steps wrong, a lost store, a lost `align 1`, a tag that is aligned to less than its size, a `memcpy` between places that may overlap, a table without its padding, a call of another function for a copy, and `noalias` on what a `memcmp` reads. The solvers have to give numbers for which it goes wrong |
| Its own terms and layouts are right | **Tested**, on [random terms](../mir2llvm-tv/tests/terms.rs) by both solvers, and on [random types](../mir2llvm-tv/tests/layouts.rs) beside `rattle-ir`'s layouts, which share no code with these |

**It validates all 19,895 functions, statics and tables that anything reaches** in `spike`, `varint`, `h264_transform`, `wire_simd`, `boundary`, `kuic_wire`, `moq_auth`, `moq_track`, `moq_wire` and three [files of MIR](../mir2llvm/tests), with none refused and none that a solver gives up on. [`coverage.toml`](../mir2llvm-tv/coverage.toml) lists the rest, and the gate fails on whatever is missing there or no longer true:

- **Nine exports of `boundary` have no LLVM**, as `mir2llvm` refuses them: they take a closure from C or use one of Rust's stand-ins.
- **141 functions and statics are never reached.** Nothing that was validated calls or names them where MIR lets it get to, mostly in a branch that a generic's arguments rule out. So nothing is said of what is in them.

In the dev shell, `nix develop .#tv --command cargo run -p mir2llvm-tv -- --report FILE rattle/spike` writes a line for each function. Without a crate it takes all.

**How it goes through a loop.** `mir2llvm` keeps MIR's blocks and loops, so both sides go through one function at once and stop at the top of each loop. There, every local that a round changes, the `alloca` for it, and all shared memory get new unknowns, after a check that both sides have the same on the way in. One round has to end with the same again. That is an induction over the rounds, for which nobody writes an invariant, and it needs three things to be sound:

- A first pass guesses which `alloca` is for which local and what a round writes. The second pass takes nothing of it on trust: a wrong guess is a goal that fails.
- Shared memory has a version, and both sides have the same one. It changes at each write, call and atomic, which have to match first, so what is read after is the same for both only at the same address.
- It says that whatever comes of a loop is the same, and not that it ends.

**What stays trusted:** [`mirtext`](../rattle/mirtext), how `rattle-ir` reads its packages and resolves generics and tables, our reading of Rattle's rules for [layouts](../mir2llvm-tv/src/layout.rs) and [MIR](../mir2llvm-tv/src/source.rs) and of LLVM's [for its instructions](../mir2llvm-tv/src/target.rs), Z3 and Bitwuzla, and the checker itself. It assumes that an `alloca` is apart from all memory that MIR has, that a float's operator gives the same bits on both sides, also for a NaN, and that the runtime allocates, waits and writes as `mir2llvm` declares it. LLVM's own verifier checks types.

**What is still only tested** is everything after that text: `opt`, `llc`, the [runtime](../mir2llvm/src/runtime.c), [what C calls](../rattle/c_abi/README.md#a-library-that-c-calls) by [`crossing.rs`](../mir2llvm/src/crossing.rs), other targets than x86-64 Linux, and the options `--debug`, `--checked` and `--asan`.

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
- `h264_transform` takes 7% to 43% fewer cycles than `mir2rs` through C. LLVM's vector types took 290 lines in place of the 1,306 of [`simd.rs`](../mir2rs/src/simd.rs). From Rust, `mir2rs` wins that back in two of four columns, by inlining.
- **A call through C costs small functions more than any fact gains**: with `mir2rs` on both sides, `varint` takes 28% to 45% longer through C than from Rust, by the least times above.
- **Rattle's own compiler makes faster code than `mir2llvm` for the same processors on five of six**, by 8% to 39% of the cycles, and slower on `wire_simd`. On `moq_wire` it runs 29% fewer instructions. Its allocator is a part of that: `mimalloc` in place of glibc's took 7% off the instructions of `mir2rs`.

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

- **All facts together gain about 1%** on the large crates, and 1% to 4% of the size. `mir2rs` already tells `rustc` what can't overflow.
- On `wire_simd` they help ARM64 and hurt x86-64: fewer instructions, but 10% more cycles.
- The `noalias` is untrue, and only shows what there would be to gain. It covers public functions, as only [the signatures in the package](proving.md#the-package-of-a-crate) name a `&mut`: 47 of 2,098 functions of `moq_track`, 4 of 82 of `wire_simd`, and none of the other two. [Every pointer of `mir2rs`](../rattle/moq_track/README.md#what-each-lever-is-worth) with it, as untrue, gained at most 4%, on tracks.

## What LLVM is told

Each kind is a switch, and all are off by default. The reasons are beside the rules.

- `strict` addition, subtraction and multiplication get `nuw` or `nsw`. A `strict` division only has a divisor that fits, and a `strict` shift only an amount that does, so they get neither these nor `exact`.
- What is loaded gets the `!range` of its tag or `bool`, and `!nonnull`. Divisors that aren't 0 get an `llvm.assume`.
- **`noalias` is left out, as it doesn't follow.** LLVM's rule holds until the function returns. Rattle's borrow can end earlier: a function may give its `&mut` up, and then the same call may use that memory through another pointer. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL_DETAILS.md) says that its MIR has no aliasing rules. `mirtext` would have to print which borrows last for the whole call, and Rattle would have to prove it. Only what the allocator gives has it, as `malloc`'s result does in C.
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
| `ios-arm64` | 33,392 | 1,688 | 208–212 ms | **nothing** |
| `android-x64` | 3,152 | 1,900 | 264–271 ms | Android's loader and C library, on x86-64 Linux |
| `android-arm64` | 3,184 | 1,940 | 264–271 ms | those on ARM64 Linux, and Android 16 in its emulator |
| `windows-x64` | 3,072 | 2,302 | 276–281 ms | Windows |
| `windows-arm64` | 3,072 | 2,108 | 276–282 ms | **nothing** |

Bytes of `c_abi`'s libraries at `-O3`, and the processor's time over 5 runs on ARM64 macOS. On Windows a program also needs the import library beside the DLL, of 2,806 bytes. Apple's shared ones are mostly padding, as each part starts on a page of 16 KiB.

**What a packager gets:** parts that keep to pages of 16 KiB on Android, as Google Play wants them, `@rpath/libNAME.dylib` as the install name on Apple with room for a longer one, a `soname` on Linux and Android, and a DLL that needs no C runtime of Visual Studio's. `just ci` reads all of that from the file for each target, with what the library needs and exports.

**`just platforms` makes 30 C programs for each target, and runs those that this host can**, by the same lists. `just platforms windows-x64@HOST:/d/src` sends them to another host. `just android` starts an Android with pages of 16 KiB in the SDK's emulator, and is the one recipe that needs something of that SDK, 5.6 GB. Its shell in the flake accepts the licence. All of them pass wherever the table says that something ran:

- **The runtime:** threads that sleep and are woken, one or all, a timeout, an aligned block that grows and shrinks, a function with a large stack, and output. Every block is counted.
- **The random functions** that go to C and back, 800 of them, and the recorded calls of `c_abi` through the shared and the static library.
- **What the interpreter recorded** for `spike`, `varint`, `boundary`, `moq_wire` and `moq_track`, by those of their functions that take bytes and give a number. The replays of [the other three hosts](#straight-to-llvm) call every export, and `h264_transform` and `wire_simd` run only there.
- **Numbers of 128 bits.** LLVM calls a function for a division and for a float of one, which most systems leave to each compiler, so [104 lines of C](../mir2llvm/src/wide.c) come with a library that has one. 25 rows of Python's answers check them, and 20 million random divisions once gave what the compiler's own do. A float to such a number is refused by name.
- **Lines:** each system's own backtrace through a library, and a session of GDB, [as below](#lines-for-a-debugger).

**Limits:**

- **The oldest Apple systems are macOS 14.4 and iOS 17.4**, the first with a public wait on an address. moq's Swift package goes back to macOS 12.3 and iOS 16.
- **Android on Linux** has Android's own loader and C library, from AOSP, but Linux's kernel. The emulator has all of Android on ARM64.
- **A crate with a thread-local** gets a library for Linux and Apple only. On Windows and Android it is refused by the name that LLVM calls.
- **A library for Windows can't take a name from its process**, as `host` says it for CPython. A DLL has to name the file that has it.

## Lines for a debugger

**`just c c_abi_models --debug` also writes what a debugger and a crash report need**, for any target on any host. Without it, a library is the same as before, byte for byte. This is GDB in the callback of a C program, at `-O0`:

```
#1  mir2llvm_call (it=0x7fffffffe808) at ./mir2llvm/src/runtime.c:227
#2  c_abi_raw::extern-call () from libc_abi_models.so
#3  c_abi::nth (values=..., index=1, visit=...) at rattle/c_abi/src/lib.rt:40
#4  c_abi_nth () from libc_abi_models.so
```

At `-O3` LLVM puts the last three into one, and `llvm-symbolizer` shows each with an `(inlined by)`.

**A line is right or isn't there.** What nobody wrote, such as `c_abi_nth`, says that it has none. That goes for 19% to 28% of the instructions of `c_abi`'s library with its runtime.

**Where lines come from.** MIR has none, so `just lines CRATE` finds them by [the marks](proving.md#how-fast-a-crate-is) of `just rs-inspect`. That runs Rattle's compiler, so only x86-64 Linux can. Git has their hash in [`lines.sha256`](../rattle/spike/lines.sha256), below those of the MIR and of the sources that they are of, and other hosts [get them as they do the MIR](proving.md#mir-for-hosts-without-rattle). `--debug` refuses those of another MIR or other sources, also if only a comment changed. For a crate that has them, `just mir` finds them again, and so does `just ci` on x86-64 Linux, which fails if they differ. `spike` and `c_abi_models` have them.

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
| A system's own `backtrace`, called from C below ours, goes through the library to `main`, and its addresses have the right lines | **Tested** by `just platforms` on x86-64 and ARM64 Linux, both of Android, x86-64 Windows, ARM64 macOS and the iOS simulator |
| Parameters have the names of the source | **Tested** for all ten targets, from the file |
| A debugger goes from line to line, and shows the right values | **Tested** with GDB on x86-64 Linux alone. LLDB reads the macOS library, but can't run it where macOS's Developer Mode is off, and no debugger of Windows' has seen a `.pdb` |

**Limits:**

- **A value that no register has any more is `<optimized out>`**, also at `-O0`, as nothing is written to memory for a debugger.
- **A `mut` parameter that something points to has a name and no value**, as `visit` above. MIR doesn't tell it from a `let mut` that it was copied to.
- **Types are as poor as in MIR.** Fields are `_0` and `_1`, a pointer leads nowhere, and an enum is only as large as it is. Local variables aren't there.
- **GDB shows the line before it for an instruction without one** in the middle of a function, as it does with `clang`'s. LLVM's tools and LLDB say that there is none.

## What it lacks for a binding

- **Strings, lists and objects of ours.** C calls functions whose types it has too. [The C functions of `snek ffi`](../quest/m13/ffi-glue-c.md) have to be written over those.
- **A rule for closures**, and for what a module of Rust stands in for. It refuses both.
- **[Debug information](#lines-for-a-debugger) of local variables**, of enums and of what a pointer leads to.
- **Runs on an iPhone and on ARM64 Windows.** It is [only compiled](#every-platform) for them.
- **Apple's systems before macOS 14.4 and iOS 17.4**, which need another wait on an address.
- **Less C.** Its runtime is 238 lines that only tests cover, and the numbers of 128 bits are 104 more. The goal is Rattle there too.
