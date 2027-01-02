# What is tested

**Recorded calls** let any language replay an export without Rattle. A script, such as [`boundary`'s](../rattle/boundary/src/calls.rt), runs in Rattle's interpreter, and [`calls.txt`](../rattle/boundary/mir/calls.txt) has each call on a line, with what it took and gave:

```json
{"call":"Journal::push","args":[{"object":"journal"},65],"result":null}
{"call":"reverse","args":["010203"],"result":null,"after":["030201"]}
```

[`calls.rt`](../rattle/record/src/calls.rt) says how each value is written. The tests of the Rust [compile the same script](../generated/boundary/tests/calls.rs) and compare line by line, so a failure names the call. Set `calls` under `[rs]`, `[c]` or `[js]` in a crate's `snek.toml` to name its script. Each export in `[rs]` or `[c]` needs a line in the call log or its own entry in `interpreted`. Without a call log, `no-interp-reason` can explain why the remaining exports cannot run directly, as with an API driven through a byte-input script or foreign bindings. This documents an exception to direct coverage. It makes no claim that a script reaches every export.

| | `sum`, `tally` | `boundary`, with and without owned types | Wire codecs | Rattle's first programs |
|---|---|---|---|---|
| In debug, where `rustc` checks for undefined behavior | [All cases](#recorded-cases) | All | All | 26 |
| In release | All | All | All | 26 |
| AddressSanitizer, also for leaks | All* | All* | All* | 26 |
| Miri, also for leaks | [Some](#which-cases-miri-runs) | Some | Some | |
| wasm32 | Refused, as it is pinned to x86-64 | All, in wasmtime | All, in wasmtime | 26, only compiled |
| armv7, with debug checks | Refused, as above | All, natively on `pi` (`public-aarch32`) | All, natively on `pi` (`public-aarch32`) | |
| aarch64 Linux, by hand, in debug | | All | | |

`just ci` runs diff-scoped gate checks. Use `just ci --all` for every gate check. The merge queue runs on ARM64, while the scheduled [`x86-64 nightly`](../.github/workflows/x86-nightly.yml) runs [native checks](development.md#core-and-proving) and the AVX2, no-AVX2 and no-FMA targets on `public-async`. The separate `just miri` uses pinned nightly Rust, and also runs `mir2rs-rt` for `aarch64-unknown-linux-gnu` so its NEON paths stay covered. Native NEON runs on an ARM64 host (`just on azure-arm test --target neon`), and native armv7 runs on `pi` through `.github/workflows/armv7.yml`. [A Mac](#on-a-mac) runs most of it too. On x86-64 Linux, ARM64 Linux and ARM64 macOS it also has Rattle prove what changed. Git has only [the hash of each crate's MIR](../rattle/boundary/mir/rpkg.sha256), and [each crate's build](../generated/build.rs) translates the MIR with that hash, which other hosts [fetch](proving.md#mir-for-hosts-without-rattle).

`*` On ARM64 macOS, `fanout/wakes` and `lock_free/swaps` are loom model subprocesses that AddressSanitizer cannot observe reliably because loom switches stacks. `snek test` names these skips, and all surrounding crate tests still run.

## Validation tiers

| Where | What runs |
|---|---|
| ARM64 queue and `just ci` | Affected gate checks, including 64-bit MIR proofs, the full Linux proof stress suite, deterministic MIR fuzzing, validator tests and negative controls, coverage completeness and fast native and wasm32 SMT validation. FFI unit tests, language and driver checks, live fuzzing and seven-language host package replay also block merges. |
| [x86-64 nightly](../.github/workflows/x86-nightly.yml) | Alongside the x86-64 checks above, all-target pre-optimization SMT validation (including `moq_model`, `moq_route` and `kuic_connection`), byte comparisons of all eight languages' packages from two fresh checkouts, host package replay, drivers and live FFI fuzzing. |
| [ARM64 nightly](../.github/workflows/arm64-nightly.yml) | Dispatch only for runner verification. The queue retains all three host suites until the runner group admits the workflow and it passes. |
| `just ci-release` | Every gate and nightly test for this host via `quest test --tier release-gate --all`. The architecture-specific workflow steps, such as instruction counts, run separately. |
| [Release](../.github/workflows/release.yml) on main | Build and package tests, the Homebrew formula check and a green x86-64 nightly for the exact release SHA before publishing. |

For a quick Linux check after `just toolchain`, run `quest gate rattle/test.sh --smoke`. It exercises true and false contracts, cross-checkout reuse, MIR hashes, uploads and fetches, corrupt packages and `--affected`. The default `--stress` also exercises concurrent sandboxes, unreliable interpreter I/O, cache pruning, external lookups and multi-crate FFI proofs.

## Test targets

`snek test` runs these targets. **It doesn't try again what passed before on the same host with the same Rust, tests, tools and flags.** So an edit of one crate tests that crate and those that use it, and one of `mir2rs` those whose Rust it changes. An edit of [the code that decides what passes](../snek/src/tester/passes.rs) tests all again.

- **What shows that a key lacks nothing**: for each pass, no list that rustc leaves of the files that it read may have one of ours that the key lacks, and the Rust that the build wrote has to be, byte for byte, what the key is of.
- **What else fails**: a target that no `snek.toml` has, a crate of which no test ran, `spike` if it builds for 32 bits or big-endian, and a target that you name and this host can't run. A crate that no `snek.toml` names is tested on every target but those for threads and vector registers, and only built for 32 bits.
- **To run less**: on `pi`, `just test slab --target asan,armv7` tests one crate on two targets, and `SNEK_NO_CACHE=1` takes no earlier pass. `rattle/snek.sh test --target asan -- test -p slab` runs Cargo with your own arguments as that target does.
- **While you edit**: `just check-changed`, `just prove-changed`, `just clippy` and `just fmt-check` take only what isn't as on `origin/main`, and not what uses it. `just test-fast`, `just emit`, `just tv`, `just web-test`, `just snek-ffi-c`, `just snek-ffi-libraries` and `just ffi-test` take names. None of them stands in for `just ci`.
- **`--target interp`** has Rattle's interpreter give again the answers that these tests compare with, as `snek prove --check` does in `just ci`.

The standalone `rattle/interpret` helper accepts a positional seed for compatibility, `--seed N` for explicit replay, and `--unreliable` to inject short IO, `EINTR`, mapping and spawn failures. `rattle/interpret.sh` and `snek prove --write` keep seed `1` with reliable system calls, so recorded `cases.txt` answers remain deterministic. Fault-injection runs are an explicit diagnostic mode outside the deterministic recorded-case suite. Rattle's proof covers the MIR that the interpreter executes.

**`just miri` skips what passed before in the same way**, for each crate by its Rust, its tests and what they read, the crates below it, Miri's version and the flags. The full suite uses x86-64 on every host. It also runs `mir2rs-rt` for `aarch64-unknown-linux-gnu`, where unsupported NEON shifts, `pack_u8` and `avg_u8` use the existing scalar loops under Miri while supported loads, stores and operations stay interpreted. Two targets have native vector registers: `neon`, and `debug` on an ARM64 host. A test that would take Miri hours has fewer cases there, as its `cfg!(miri)` or [the marks of its cases](#which-cases-miri-runs) say.

**One budget bounds Miri's interpreters**, both those that list tests and those that run them. Miri's targets run one at a time. `SNEK_MIRI_JOBS` sets how many interpreters run at once, or else `--jobs` and `SNEK_JOBS` do. Without any, `snek` takes as many as have both a core and their memory, which a cgroup's `memory.max` may lower, and at most 32. `just miri` has `quest gate` reserve that many cores and that memory, and `snek test --miri-budget` prints both, as a count and MiB. The budget is in no key, so a run with a small one takes the passes of a run with a large one. Each interpreter takes one of its slots first, so a `--test-threads` of your own can only lower how many run. For that, `snek` adds a wrapper script to the workspace's `.config/nextest.toml` or to your `--config-file`, and refuses one that has a wrapper script already.

Cargo's `[package.metadata.snek]` accepts `role = "tool"`, `inputs` and `targets`. Name individual targets such as `debug` and `release` there. The group `host` belongs in `snek.toml` or on the command line. An explicit `[rs]` target list must be nonempty. Use `targets = "external"` only for a program with no Cargo package in this workspace.

`snek test --strict-targets` requires the tools for the host's default targets, including `linux32` to probe AArch32 on ARM64 Linux. The default still reports targets that need other hardware. Explicitly selecting a group with this flag requires every member of the group. Summaries count tested and build-only packages including cached passes, with refusal checks separate.

## Which tests run on 32 bits

With no filters, `just miri` first builds [temporary Rust programs](../mir2rs/tests/runs.rs) and runs them under `-Zmiri-strict-provenance` on both pointer widths. These include deliberately overflowing `NonZero` inputs that must stop on i686 before Rust reads an invalid value.

`just miri` also runs the following cached checks. Run just these with `just test --target miri-i686,miri-s390x,miri-i586,miri-aarch64`. They stay out of the default `just ci` run and require no cross-target hardware or QEMU.

The separate `just test --target simd128` uses wasmtime when the [rustc probe](../mir2rs-rt/src/wasm.rs) passes. Otherwise it reports the compiler version and checks only the refusal below. It runs no random SIMD inputs in that case. In external workspaces without the refusal fixture, default runs including bare `--strict-targets` report the skip. Explicit `--target simd128` or `--target host` fails with [#887](https://github.com/kixel-ai/snek/issues/887). Plain `--target wasm32` remains available.

| Target | Tests | Required compile errors |
|---|---|---|
| `wasm32-wasip1 +simd128` when the probe fails | Compilation only | `wire_simd` must refuse vectorized narrow right shifts (#887) |
| `i686-unknown-linux-gnu` (32-bit little-endian, four-byte `u64` alignment) | `mir2rs-rt`, `mir2rs_portability`, `moq_wire`, `slab`, `views` | `boundary` needs aligned 64-bit atomics and `spike` needs 64-bit little-endian |
| `s390x-unknown-linux-gnu` (64-bit big-endian) | The same crates plus `boundary` | `spike` needs 64-bit little-endian |
| `i586-unknown-linux-gnu` | Compilation only | `mir2rs_portability` needs SSE2 |
| `aarch64-unknown-linux-gnu` | `mir2rs-rt` | NEON operations unsupported by Miri use scalar loops |

The [portability fixture](../rattle/mir2rs_portability/README.md) compares with Rattle's interpreter and checks vector allocation addresses, native struct strides, enum payloads, niches and scalar and SIMD byte conversions against Rust. These are tests of [the translation](mir2rs.md#target-layouts). Rattle's proof covers the 64-bit MIR.

On wasm32, in wasmtime, and on armv7, natively on `pi` (`public-aarch32`), `just ci` **runs the tests of 12 crates**: `bit_loops`, `boundary`, `h264_transform`, `kuic_base`, `mir2rs_portability`, `moq_auth`, `moq_mux_core`, `moq_mux_fmp4`, `moq_wire`, `slab`, `views` and `wire_simd`. They reach what `mir2rs` writes differently there, or ship there. The list comes from `test-32bit = true` in `[rs]` and may be empty. **All others only have to build there**, which shows that their layouts and constants fit, and not what they answer. On `pi`, `just test qmux --target wasm32,armv7` still runs the tests of any crate that you name. Other hosts compile-check `armv7-gnu` and its 32-bit refusal. The only emulator is `qemu-x86_64`, used for the `no-avx2` and `no-fma` fallback targets on x86-64 Linux.

**In another repository**, `snek test` runs the same crate tests. Each program's `snek.toml` has to be under one of the root's `crates` patterns, and its Cargo package has to have the folder's name, or the one that `package` in its `[rs]` gives. Its build script calls `mir2rs::build()`. `snek test` refuses any other layout by name, and `test-32bit = true` with no such package too. The runtime's own tests and the crates that a target refuses are only here.

**Debug, wasm32 and armv7 take few random inputs**, as `snek test` sets `SNEK_SMOKE` when it compiles these tests. They still take every recorded one. Release, AddressSanitizer and each enabled set of vector registers have all random inputs, and the last two the debug checks too. So has `cargo test` by itself.

## Recorded cases

Each program that Rattle's interpreter runs has one file of cases, such as [`moq_wire`'s](../rattle/moq_wire/mir/cases.txt), with a line for each: the function, its input as hexadecimal, and what it answers. The tests of the Rust, TypeScript, WebAssembly, C, C++, Go and Python all read it.

```
lite_cases 010700 31 oracle miri
```

- **`oracle`** says that the answer is the original's, such as moq-net's. `just record moq_wire` writes it, and nothing else may. `just mir` has the interpreter answer the same input, and fails if it says anything else. `just ci` does so too on x86-64 Linux, ARM64 Linux and ARM64 macOS.
- **Without it**, the answer is the interpreter's own, which `just mir` writes and `just ci` checks. Hosts without Rattle replay both kinds.
- **A name that no function of the interpreter has**, such as `stream` in [`kodecs_h264`](../rattle/kodecs_h264/mir/cases.txt), is of cases that only the original answered, for [a test by hand](../generated/kodecs_h264/tests/kodecs.rs). What would take the interpreter hours has a name that ends in `_long`.

To start a new program without cases, use `snek prove --write --bootstrap-cases CRATE` to keep its first MIR locally. This cannot upload. Run `snek record CRATE` in this checkout on x86-64 Linux, or add `FUNCTION HEX miri` lines to `mir/cases.txt` by hand. Then run `snek prove --write CRATE`. Both writing and checking require at least one Miri input per interpreted function. The interpreter and replay checks are tests. Rattle's proof covers its 64-bit MIR.

**`just record` picks the cases** by [`choose.py`](../record/choose.py), for each function its own, from all inputs that a harness or a crate's `cases.py` has for any function. They reach each region and each side of each branch that all of those reach, in debug, once for each function that rustc makes of a generic one, in both a build with vector registers and one with `--cfg mir2rs_scalar`. It fails if they don't. It adds the shortest and the longest input, those marked `keep`, such as moq-net's fuzz regressions, and then some that run code another number of times, for up to 48 cases if the first need no more.

- **That the picked cases reach as much is measured, and not proven.** Two inputs through the same code can still differ in what they show. So a mistake can be one that only an input which was left out would show. `just parity` still compares millions of random inputs, which nothing picks.
- **What picking cost, measured once**: we planted 2,513 mistakes in the translated Rust of nine crates, such as `<=` for `<` or another constant. The 36,808 cases from before saw 955 of them, and the 1,268 picked ones 929, or 97%. Nearly all of the 26 others move a limit by one, which only an input right at the limit shows. Where this file counts the planted mistakes that recorded answers saw, that was with the cases from before.
- **What nothing checks** is that the cases still reach all code after an edit that adds some. Run `just record` for the crate then.
- **How it counts**: LLVM's counters, which it reads from the test program itself. For one input of each crate it compares them with `llvm-cov`, and fails if that counts anything otherwise.

## Which cases Miri runs

Miri runs those with `miri` at the end of their line, and **all other targets run every case**. `just record` marks them: those that reach the most code for their cost, until a function has cost about 90 seconds. Most functions reach all that their cases do in less. Some reach only a part, and `just record` prints how much.

- **"The same code" isn't all that Miri could see.** Two inputs through the same regions can differ to it in how a pointer is aligned, or in an offset at the end of a buffer. Code only for Miri, such as the condition variables in place of futexes, isn't counted either.
- **Tests of threads and of random schedules** have no such marks.

## On a Mac

`just ci` also passes on an ARM Mac. It names what it skips:

- **armv7** runs natively on `pi` (`public-aarch32`) through [`.github/workflows/armv7.yml`](../.github/workflows/armv7.yml), every 6 hours on `main` and not before a merge; a Mac skips it and compile-checks `armv7-gnu`. **NEON** runs natively on ARM64 macOS (`mini`) and ARM64 Linux (`azure-arm`).
- **AVX2**, as on any ARM host, and so also the emulated CPUs [that lack it](simd.md#avx2-and-fma-in-a-build-for-any-x86-64).
- **Three contracts of [`native_udp`](../rattle/native_udp/src/foreign.rt)**: the [C behind them](../native/src/udp.c) needs Linux's `UDP_SEGMENT` and `UDP_GRO`.
- **AddressSanitizer in [Go](snek-ffi.md#go)**, which has none there. Go's tests run without it. The Go of [a library of several crates](snek-ffi.md#a-library-of-several-crates) isn't tested there.
- **A run that is killed as it unpacks a proof**: the test locks a FIFO, which macOS can't.
- **How many threads a futex wakes**: only Linux's own say it. The tests there run on the condition variables that [stand in for them](../mir2rs-rt/src/rt.rs).
- **The tasks of `snek ffi` with ThreadSanitizer**: [`snek-ffi/async.sh`](../snek-ffi/async.sh) needs Linux. `snek-ffi/test.sh` runs the same programs with AddressSanitizer there, but for Go's, and [Swift's](../snek-ffi/swift/tasks.swift) with ThreadSanitizer too, which only Apple's can. Only Linux also runs [`snek-ffi/python/tsan.sh`](../snek-ffi/python/tsan.sh), which also builds a CPython with ThreadSanitizer the first time, and [our Node-API host](../snek-ffi/javascript/host.c), which also has LeakSanitizer. Node, Bun and Deno run the same functions there.
- **Two loom AddressSanitizer model subprocesses**: `fanout/wakes` and `lock_free/swaps` switch stacks, and ARM64 macOS AddressSanitizer reports a stack-buffer-overflow before their expected deadlock checks. `snek test` names these skips. Their surrounding crate tests still run, and the models run on the other targets.

## Rattle's own tests

`just first-programs` and `just mir2rs-corpus` run on x86-64 and ARM64 Linux. On x86-64, Rattle builds the helpers. On ARM64, [staging](../rattle/corpus/stage.sh) checks source hashes and ELF architecture. It gets `mirtext` and `interpret` from the same plan as `snek prove`. Toolchain setup rebuilds stale helpers with LLVM. The random generator also needs LLVM. The sandbox prints its MIR from the pinned Rattle checkout, the host builds it with `mir2llvm` in the LLVM dev shell, and the sandbox runs it. These helpers and the harness are **tested only**. Rattle's proofs end at MIR.

`just mir2rs-corpus` runs Rattle's `language`, `library` and `programs` tests through `mir2rs`, and random programs from its generator, 15 for each of 21 topics. `rustc` compiles each with debug assertions. Its status and all it writes have to be what [Rattle's interpreter](../rattle/corpus/answers.py) gives with three seeds. This is **tested**, and proves nothing: the programs are compiled without their proofs.

| | Programs | The same | Refused by name | Skipped | Wrong |
|---|---|---|---|---|---|
| `language` | 157 | 133 | 24 | | 0 |
| `library` | 353 | 276 | 77 | | 0 |
| `programs` | 128 | 71 | 55 | 2 | 0 |
| Random | 315 | 254 | 56 | 5 | 0 |
| All | 953 | 734 | 212 | 7 | 0 |

- **The same**: for 6 of them the interpreter lacks a system call or takes too many steps. Those are compared with the status and output that Rattle's own test expects.
- **Refused**: 81 for spawning a thread, 58 for a system call, 38 for a coroutine and 35 for the rest. [`corpus.py`](../rattle/corpus.py) lists every reason it allows, and fails on any other.
- **Skipped**: Rattle refuses five random programs, and two link C.
- **Files**: these are 714 of the 821 sources. The others are never run: they have to fail to compile, or are libraries that are only proven.

It found four bugs in `mir2rs`, all fixed, each with a [test](../mir2rs/tests/runs.rs) or a [refusal](../mir2rs/tests/refuse.rs):

- **Wrong answers**: a program's own `#[global_allocator]` was ignored, and Rust's used instead.
- **Endless work**: a type's name could double with each level, and a function could need a copy for each of endlessly many types. The first now has a bound, and the second is refused.
- **Refused for nothing**: a `dyn` whose code is written for each table that could be behind it, also calls what only some of them have. The others are now left out.

## Random programs through all that runs MIR

`just fuzz-mir` writes random programs, and compares what each way to run them answers for the same inputs. This is **tested**, and proves nothing: Rattle's proof ends at MIR, and a mistake that no seed reaches stays unseen.

| | What it writes | Where | What has to agree |
|---|---|---|---|
| `--tier1` | MIR, as text | Any host | `mir2llvm` at `-O0` with its checks and AddressSanitizer, and at `-O3` with every fact, for the least processor of the target and for the features that this host has; `mir2rs` in debug and release; `mir2llvm` for wasm32 at `-O0`, at `-O3`, and at `-O3` with `simd128`, for what it takes there |
| `--tier2` | Rattle, compiled with no proof | x86-64 and ARM64 Linux | The same, and Rattle's interpreter |

- **The validator** gets the functions too: [`mir2llvm-tv`](mir2llvm.md#each-function-against-its-mir) says whether the IR before `opt` means what the MIR does, for this host's target and for wasm32. A verdict of "wrong" or a refusal fails the run. One that no solver reaches in a second is **open**: the run counts those and goes on.
- **Not all functions go to it.** It has no invariants for loops and guesses which of LLVM's memory is for which local, so it calls some right code wrong, such as an enum that is written in a branch. The generator marks those, and only runs them.
- **`--validated`** has only functions that the validator can take, and fails unless it validates each one, for each target that it runs on. Those are all of these, on any host, as the validator only reads text: x86-64 Linux as it is, as `x86-64-v3`, and with `ssse3`, `bmi2`, `pclmul` and `sha`; ARM64 Linux as it is, and with `aes` and `sha2`; this host in three codegen units; and wasm32 with and without `simd128`. An open verdict fails too, and some multiplications always stay open, so not every seed passes.
- **What Tier 1 writes**: integers of every width, strict and wrapping operators, casts, also strict ones to a smaller type, `transmute`, types with a `repr.valid`, floats, SIMD, SHA-256, memory, pointers from addresses and from other pointers, statics, atomics and fences of one thread, calls, branches and loops. On wasm32, an operator or a strict cast that overflows only at 32 bits has to trap, and so has a number that its type doesn't have only there.
- **What Tier 2 writes**: structs, enums with niches, generics, `dyn`, closures, arrays, slices, `Vec`, integers up to 128 bits and words, floats, also NaNs, infinities, both zeros and subnormal numbers, `Simd`, and atomics of one thread. Every operator gets operands that it is defined for, because nothing proves that.
- **What it never compares**: padding, and the bits of a NaN, which no two of these promise to be the same. A function gives a hash of its own variables.
- **When they differ**, it takes parts out for as long as it still fails, and writes what is left to `.tmp/fuzz`, with the command that does it again. Fix the bug, and add that program to the tests of the crate that had it.
- **`--extremes`** has no random program, and needs the same hosts as Tier 2. It gives all 256 pairs of 16 edges, among them both zeros, infinities, and quiet and signaling NaNs, to Rattle's `min` and `max` of floats and to MIR's `min`, `max`, `minimum` and `maximum`, as scalars and in 2, 4 and 8 lanes. Rattle's methods are a comparison and a selection, and no source gives those four operators, so [a program of ours](../rattle/corpus/operators/src/main.rt) has Rattle's interpreter run each itself. Every backend has to give its bits, the operators' also on wasm32, and `mir2llvm-tv` has to validate each function. It also has [shifts](../mir2llvm-fuzz/src/shifts.rs) of `Simd` lanes of 8 and 16 bits by varying amounts, of constants and variables. `just ci` runs it too.
- **How long**: `--seeds N` for so many programs, `--minutes M` for so much time, `--start SEED` for the first seed, and `--functions N` for how many functions each has. `just ci` runs two small programs of each tier, with fixed seeds: one with `--validated`, and one that also has functions which only run.

It found no wrong answer that `mir2llvm` or `mir2rs` is to blame for so far. One of LLVM's is open:

- **LLVM 23 shifts lanes of 8 and 16 bits to the right wrongly for wasm32 with `simd128`**, if the amounts differ and it knows the unsigned lanes as scalars ([#873](https://github.com/kixel-ai/snek/issues/873)). `mir2llvm-tv` can't see it, as it happens after `opt`. `mir2llvm` asks `llc` for it, and [refuses `simd128`](mir2llvm.md#for-the-web) where it has it. Each run then says `NOT RUN` and why for "`mir2llvm -O3 for wasm32 with simd128`", and the validator still checks its IR. Where `llc` has it at `-O3`, `--extremes` also runs that backend's shifts anyway, and fails if they are right, so the refusal can't outlast the bug. With a fixed `llc` the backend runs again by itself.

What else it found is fixed, each with a test:

- **LLVM 23 aborts without optimizations** on a signed saturating sum of 128 bits in a block that a branch on `x <= x` leaves out. Both `mir2llvm` and a debug build of `mir2rs` hit it, and now write such sums another way.
- **`mir2llvm-tv` called right code wrong**, or never got done with it: a loop on wasm32 that would trap with its first number, a swizzle by a known index or of one number, a byte at an index that LLVM and MIR have in two forms, also where that index was read at such an index itself, and an element of a `with_storage` at the very end of the address space, where Rattle never places one.

## Random APIs through every language

`just fuzz-ffi` writes random crates of Rattle with a script of calls, and has each language that `snek ffi` and `snek js` write bindings for make those calls. This is **tested**, and proves nothing: nothing proves the generated crates, and a mistake that no seed reaches stays unseen. It needs x86-64 or ARM64 Linux, where Rattle's compiler is staged.

- **What a crate has**: plain structs and enums, also within each other, handles that are `Send + Sync` or only `Send`, values that borrow a handle, `Option`, `Result`, tuples, lists, text, and functions that take several of these by value or by reference.
- **What has to agree**: each answer and each changed argument with what Rattle's interpreter gives. C, C++, Go, Swift, Node and both ABIs of Python run with AddressSanitizer in the library, C and C++ also with UBSan in the caller. Kotlin runs with `-Xcheck:jni`, and the web has no sanitizer.
- **What has to be refused**, by the right error and with no effect: a use after a move or a free, a second free, a change of what is borrowed, a borrow that its lender outdates, no handle, a tag that no variant has, and no place for the answer. A language only makes the mistakes that its own compiler or types let it make. Swift's leave only the two about borrows.
- **The validator** gets the crates that C and the web call: [`mir2llvm-tv`](mir2llvm.md#each-function-against-its-mir) compares their IR before `opt` with their MIR. A "wrong" fails the run, and a verdict that is **open**, or a function that it can't take, is only counted.
- **What each language leaves out** is in [a table](../snek-ffi-fuzz/src/language.rs), as `snek ffi` refuses some types by name. A refusal of anything else is a failure. No seed has a callback, an async function or [a type without a size behind a reference](https://github.com/kixel-ai/snek/issues/755).
- **When something fails**, it takes out calls, functions and types for as long as the same thing still fails with the same words, and writes what is left to `.tmp/fuzz/ffi-<seed>`, with the command that does it again. `--whole` leaves the case as it was. [Its own tests](../snek-ffi-fuzz/src/test.rs) put a bug into a binding of C and one of the web, which it has to find and make small.
- **How long**: `--seeds N`, `--minutes M`, `--start SEED`, and `--lang c,web` for only some languages. `just ci` runs those tests and two fixed seeds in all languages. A scheduled workflow can run `just fuzz-ffi --start "$GITHUB_RUN_ID" --minutes 20` on a Linux runner with Nix, and keep `.tmp/fuzz/ffi-*` when that fails.

What it found so far is fixed: `snek ffi` hashed a value whose type is `Eq` but not `Hash`, which Rattle refuses, panicked on a tuple within a tuple in Python, and wrote glue for Node that Rattle refuses for a `MaybeNan`.

## Programs that others wrote

The third-party benchmark requires x86-64 Linux because Rattle's native backend builds `/verdicts/bench.run` for x86-64.

`just mir2rs-third-party` does the same with Rattle programs that neither we nor Anthropic wrote: [`rattle-http1`](https://github.com/mikekelly/rattle-http1), [`rattle-cat`](https://github.com/mikekelly/rattle-cat) and the ten repositories that it uses, each at [a pinned commit](../rattle/corpus/third_party.tsv). They are MIT. None of their code is here, only some of [what their tests send](../rattle/corpus/requests).

| | Programs | The same | Refused by name | Skipped | Wrong |
|---|---|---|---|---|---|
| As they are | 17 | 0 | 17 | 0 | 0 |
| With their input in constants | 14 | 14 | 0 | 0 | 0 |

- **As they are**, `mir2rs` runs none, because it translates only one system call, `write`. It stops 13 times at `read`, twice at the program's arguments, and once each at `close` and `getrandom`.
- **With their input in constants**, all 14 that read stdin give the interpreter's answers, with three seeds. [`patch.py`](../rattle/corpus/patch.py) puts a module of ours in the place of `io::stdin()`, and changes nothing else but one use of `OsEntropy`. Their own code still parses each request and answers it. So `mir2rs` gets these right: HTTP/1.1, a TLS 1.3 handshake of both sides with data, X.509, JOSE, an ACME server, ML-DSA, ML-KEM, X25519, AES-GCM, SHA-2 and SHA-3.
- **The requests** are what the repositories' own tests sent. [`requests.py`](../rattle/corpus/requests.py) takes a short and a middling one for each command and kind of answer, or one whole run of a program that keeps state. It leaves out the few that repeat an operation until the interpreter runs out of its 2 billion steps.
- **The other three** take arguments or the network, so they have no such copy.

It found no bug in `mir2rs`. It sees one that we plant: with `rotate_right` for `rotate_left`, SHA-3 and JOSE come out wrong. What the authors proved is about their MIR, and doesn't carry over to our Rust.

We don't trust these programs, or their `BUILD.bazel` files, which run as Python. So they are compiled, translated and run only in [the sandbox](../rattle/sandbox.sh), with no network, home directory or credentials, and can't write to our proofs. This corpus path keeps networkless `bwrap` because it executes third-party programs. Trusted local proof and image-linking steps use `snek`'s staged directory instead. Outside the corpus sandbox, `git` fetches them and `patch.py` copies them, and neither runs any of their code. A verdict on them does trust their `BUILD.bazel` files, which run in the same process as [what writes it](../rattle/corpus/prove.py).
