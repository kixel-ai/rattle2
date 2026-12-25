# What is tested

**Each export has recorded calls**, which any language can replay without Rattle. A script, such as [`boundary`'s](../rattle/boundary/src/calls.rt), calls them in Rattle's interpreter, and [`calls.txt`](../rattle/boundary/mir/calls.txt) has each call on a line, with what it took and gave:

```json
{"call":"Journal::push","args":[{"object":"journal"},65],"result":null}
{"call":"reverse","args":["010203"],"result":null,"after":["030201"]}
```

[`calls.rt`](../rattle/record/src/calls.rt) says how each value is written. The tests of the Rust [compile the same script](../generated/boundary/tests/calls.rs) and compare line by line, so a failure names the call. `calls` in a crate's `snek.toml` turns this on, for twelve crates so far, and then `just mir` and `just ci` refuse an export that neither a line nor an `interpreted` script calls. Most have only a call or a few, for which they answer the same: the whole scripts below cover far more inputs.

| | `sum`, `tally` | `boundary`, with and without owned types | `kongest` | Wire codecs | Rattle's first programs |
|---|---|---|---|---|---|
| In debug, where `rustc` checks for undefined behavior | 203 inputs | 203 inputs | 180 simulated paths | 2,486 inputs | 26 |
| In release | 203 inputs | 203 inputs | 180 | 2,486 | 26 |
| AddressSanitizer, also for leaks | 203 inputs | 203 inputs | 180 | 2,486 | 26 |
| Miri, also for leaks | 203 inputs | those of up to 12 bytes, and 7 for the vectors | [13](#which-cases-miri-runs) | [9 to 41](#which-cases-miri-runs) | |
| wasm32 | Refused, as it is pinned to x86-64 | 203 inputs, in wasmtime | 180, in wasmtime | 2,486, in wasmtime | 26, only compiled |
| armv7, with debug checks | Refused, as above | 203 inputs, in QEMU | 180, in QEMU | 2,486, in QEMU | |
| aarch64 Linux, by hand, in debug | | 203 inputs | 180 | | |

`just ci` runs all columns but the last, except for Miri, which needs a nightly Rust, and aarch64, which needs such a host (`just on azure-arm ci`). [A Mac](#on-a-mac) runs most of it too. On x86-64 Linux it also has Rattle prove what changed. Git has only [the hash of each crate's MIR](../rattle/boundary/mir/rpkg.sha256), and [each crate's build](../generated/build.rs) translates the MIR with that hash, which other hosts [fetch](proving.md#mir-for-hosts-without-rattle).

`snek test` runs these targets. **It doesn't try again what passed before on the same host with the same Rust, tests, tools and flags.** So an edit of one crate tests that crate and those that use it, and one of `mir2rs` those whose Rust it changes. An edit of [the code that decides what passes](../snek/src/tester/passes.rs) tests all again.

- **What shows that a key lacks nothing**: for each pass, no list that rustc leaves of the files that it read may have one of ours that the key lacks, and the Rust that the build wrote has to be, byte for byte, what the key is of.
- **What else fails**: a target that no `snek.toml` has, a crate of which no test ran, `spike` if it builds for 32 bits, and a target that you name and this host can't run. A crate that no `snek.toml` names is tested on every target but those for threads and vector registers, and only built for 32 bits.
- **To run less**: `just test slab --target asan,armv7` tests one crate on two targets, and `RATTLE2_NO_CACHE=1` takes no earlier pass. `rattle/snek.sh test --target asan -- test -p slab` runs Cargo with your own arguments as that target does.
- **`--target interp`** has Rattle's interpreter give again the answers that these tests compare with, as `snek prove --check` does in `just ci`.

**`just miri` skips what passed before in the same way**, for each crate by its Rust, its tests and what they read, the crates below it, Miri's version and the flags. Miri interprets x86-64 on every host, as it lacks NEON's shifts, so it never sees the code for NEON. Two targets have that instead: `neon`, and `debug` on an ARM64 host. A test that would take Miri hours has fewer cases there, as its `cfg!(miri)` or [its list](#which-cases-miri-runs) says.

## Which tests run on 32 bits

On wasm32, in wasmtime, and on armv7, in QEMU, `just ci` **runs the tests of 11 crates**: `boundary`, `h264_transform`, `kongest`, `kuic_base`, `moq_auth`, `moq_mux_core`, `moq_mux_fmp4`, `moq_wire`, `rbsp`, `slab` and `wire_simd`. They reach what `mir2rs` writes differently there, or ship there. **All others only have to build there**, which shows that their layouts and constants fit, and not what they answer. `just test qmux --target wasm32,armv7` still runs the tests of any crate that you name.

**Debug, wasm32 and armv7 take few random inputs**, as `snek test` sets `SNEK_SMOKE` when it compiles these tests. They still take every recorded one. Release, AddressSanitizer and each set of vector registers have all random inputs, and the last two the debug checks too. So has `cargo test` by itself.

## Which cases Miri runs

The slowest tests with one thread have a list of the recorded cases that Miri runs, such as [`kongest`'s](../generated/kongest/tests/miri/kongest_cases.txt). [`choose.py`](../record/chosen/choose.py) picks the cheapest it finds that reach the same code as the cases before, and [`chosen`](../record/chosen/src/lib.rs) gives them to the test. **All other targets still run every case.** This is only **tested**.

- **A list that is stale fails natively.** It has the hash of the recorded cases and answers that it was made from. If one changed, the test fails on every other target and names the command that chooses again: `just miri-cases kongest kongest_cases`. That finds the cases of the old list by their input, and stops if one is no longer recorded.
- **"The same code"** is each region that `rustc -Cinstrument-coverage` counts, in debug, once for each function that rustc makes of a generic one. It is the union of two builds, with SSE2's registers and with `--cfg mir2rs_scalar`, as Miri has both targets. Code only for Miri, such as the condition variables in place of futexes, isn't in it, nor is the standard library's own.
- **Two inputs through the same regions can still differ to Miri**: in how a pointer is aligned, in an offset at the end of a buffer, or in the order of the regions. So of each kind of input that the list is for, the smallest and the largest are always in. The rest is a risk that we take, and the reason why tests of threads and of random schedules have no list.
- **What nothing checks** is that a list still reaches as much after an edit of the code that changes no answer. `just miri-cases` says how much all cases reach, and `--all` picks some that reach all of it. That often costs several times more, and Miri didn't do it before.

| Test | Cases before | Now | CPU seconds in Miri before | Now |
|---|---|---|---|---|
| `real_h265_agrees` | 14 | 14 | 750 | 189 |
| `moq_jitter`'s `moq_mux_agrees` | 51 | 25 | 267 | 106 |
| `jitter_cases` | 38 | 19 | 226 | 100 |
| `kongest_cases` | 57 | 13 | 151 | 22 |
| `real_crates_agree` | 111 | 65 | 140 | 90 |
| `real_h264_agrees` | 4 | 4 | 94 | 21 |
| `the_largest_coefficients_match_kodecs` | 1,664 | 2 | 66 | 1 |
| `comb_cases` | 186 | 15 | 58 | 4 |
| `av1_sequence`'s `moq_mux_agrees` | 34 | 11 | 51 | 4 |
| The 16 of `moq_wire::interpreter` | 47 each | 9 to 41 | 585 | 80 |
| The 10 of `moq_archive::interpreter` | 96 each | 5 to 22 | 337 | 13 |
| The 6 of `moq_relay::interpreter` | 117 each | 9 to 17 | 286 | 18 |
| The 11 of `moq_mux_fmp4::interpreter` | 25 each | 5 to 28 | about 1,100 | 185 |

No test lost a region. `sets_cases` of `moq_mux_fmp4` has a list from `--all`. About 1 second of each is Miri's own start. Part of the gain isn't from fewer cases: Miri took 13 seconds a test to go through a file of 270 KB, so a list says where each case starts, and the two H.26x tests sort the text that they compare [in fewer steps](../generated/sorted.rs).

## On a Mac

`just ci` also passes on an ARM Mac. It names what it skips:

- **armv7, and NEON on Linux**: QEMU runs Linux programs only on Linux. The debug tests use the Mac's own NEON, and the crates are still built for armv7.
- **AVX2**, as on any ARM host, and so also the emulated CPUs [that lack it](simd.md#avx2-and-fma-in-a-build-for-any-x86-64).
- **Three contracts of [`native_udp`](../rattle/native_udp/src/foreign.rt)**: the [C behind them](../native/src/udp.c) needs Linux's `UDP_SEGMENT` and `UDP_GRO`.
- **AddressSanitizer in [Go](snek-ffi.md#go)**, which has none there. Go's tests run without it. The Go of [a library of several crates](snek-ffi.md#a-library-of-several-crates) isn't tested there.
- **A run that is killed as it unpacks a proof**: the test locks a FIFO, which macOS can't.
- **How many threads a futex wakes**: only Linux's own say it. The tests there run on the condition variables that [stand in for them](../mir2rs/src/rt.rs).

## Rattle's own tests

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

## Programs that others wrote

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

We don't trust these programs, or their `BUILD.bazel` files, which run as Python. So they are compiled, translated and run only in [the sandbox](../rattle/sandbox.sh), with no network, home directory or credentials, and can't write to our proofs. Outside it, `git` fetches them and `patch.py` copies them, and neither runs any of their code. A verdict on them does trust their `BUILD.bazel` files, which run in the same process as [what writes it](../rattle/corpus/prove.py).
