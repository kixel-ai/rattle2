# Proving a crate

<!-- proven -->
| Claim | How we know |
|---|---|
| `snek` alone proves a crate in [another repository](#in-another-repository), where none of our scripts are, and an edit of a script that is bundled in it reaches the keys of the proof | **Tested** on x86-64 Linux. The crate there is **proven** by Rattle, about its MIR |
| [A package for crates.io](#a-proven-crate-on-cratesio) that `snek rs materialize` fills answers as Rattle's interpreter does, and builds without `snek` | **Tested**, [in detail](#a-proven-crate-on-cratesio). No proof covers the Rust in it |
<!-- /proven -->

[`snek`](../snek) checks and proves crates. Each command has a short answer that starts with what failed, and `--json`:

```bash
just check moq_ietf --only object,hop # try the functions whose names start with `object` or `hop`, in seconds, which proves nothing
just lookup length append          # lemmas, specs and contracts of Rattle's libraries with these words in their names, and how to import each
just prove moq_wire                # prove a crate and all below it, by its name or its folder in rattle/
just prove --write moq_wire        # and keep its MIR, and rewrite the MIR's hash and the answers, as `just mir` does
just prove path/to/lib path/to/bin # other folders, first to last. src/, specs/ and proofs/, with no Bazel and no sudo
just prove --tests path/to/lib     # prove its #[test] functions with it, and run them
just prove --o3 path/to/bin        # prove it, and compile it as fast as Rattle can, to .tmp/proofs/NAME
just prove --unproved path/to/bin  # only compile it, to .tmp/proofs/NAME-unproved
just bench moq_wire --base main     # count its instructions in Rattle's own binary, beside another commit's
just bench --compare-rs            # count all of them beside the same programs from `snek rs` and rustc
just rs-bench                      # count each port's Rust through LLVM, beside what it was ported from
just rs-bench moq_wire --base main # beside another commit's port, and --wall takes CPU time
just rs-inspect slab --bench 160   # where that Rust spends its instructions, by the line of Rattle
just status                        # report crate status after toolchain setup, which may prove the runner
just explain moq_wire              # why each step ran the last time, and which input had changed
just prune --dry-run               # say what is old in the cache of proofs, or delete it without --dry-run
just migrate path/to/rust path/to/new --off feature=lab --dep path/to/lib # each --dep is a crate of native Rattle that it uses
just migrate path/to/rust path/to/new --rust # keep it in Rattle's dialect of Rust, and prove only that it is memory-safe
```

A failed `just check` prints each open goal. The first few have what is known there and the lines that would answer them, cut short for a whole crate and in full with `--only`, and the log that it names has the rest. A prefix that no function has gets those that someone may have meant, from the crate's compiled bodies.

`just lookup` reads the libraries that proofs get, without AnTT. It prints an import only for what a proof can name, so through modules that are all `pub`, and names the sections whose parameters a lemma takes first. `just test-prove` has AnTT take each import that it can print.

A program's proven MIR goes to `.tmp/proofs/NAME.mir`. `proven` is only ever Rattle's verdict on its own MIR: a trial says `trial`, Rattle's own binary passing its tests says `tested`, and what an edit made old says `stale`. What rests on contracts of [foreign code](../rattle/native_ffi/README.md#foreign-calls), or of functions that [a library only declares](../rattle/snek_standing/README.md#the-standing-in-rattle), says `conditional`, with the names of a program's axioms or of the crates that declare a library's, and never `proven`.

**A step runs once for all checkouts.** The cache in `~/.cache/snek` keys results by the compiler, standard library, worker, command and declared inputs. Rattle checks the files named in earlier contracts, theorems and typings again. Even a comment in one of those files can therefore rerun a dependent step. Each run checks the files it uses against their hashes. Steps can start as soon as the contracts below them are ready. A proof requires all the proofs below it.

**Run only trusted projects.** Each step starts with a cleared environment in a fresh directory containing read-only copies of its declared files, fixed links to the read-only toolchain and writable scratch space. This keeps writes to inputs away from the shared store and catches missing relative dependencies. There is no mount namespace. A program can still open absolute host paths and use the network. [Third-party corpora](testing.md#programs-that-others-wrote) use networkless `bwrap` separately.

**Runs share what they unpack.** The first run that needs a compressed file unpacks it to `~/.cache/snek/unpacked`, read-only, and each run links that copy into a folder of its own and then checks the linked file's hash. MIR that a run would write again byte for byte to `.tmp/proofs` stays the same file. Medians of three runs on a busy host, of `snek` as it was and as it is:

| | Bytes written | CPU time |
|---|---|---|
| `snek prove --check` of 52 programs, nothing changed | 1,265 MB to 25 MB | 12.5 s to 11.6 s |
| The same in two checkouts at once, together | 2,531 MB to 51 MB | 19.2 s to 17.5 s |
| `just prove slab` after an edit of it | 39 MB to 14 MB | no gain: 30 s, nearly all of it Rattle's |

What is left are the sources that a run reads, and its notes for `just status`. The very first run also writes the copies.

- **Ruled out, and tested**: a copy with another byte, or one that was cut off, by a crash for example, is never used. It is made again, or its step runs again if the compressed file is damaged too. A copy that someone deletes or replaces after a run's check changes nothing for that run, whose link is to the file that it checked.
- **Trusted**: that nobody writes into that file itself after the check. Steps get read-only copies. The owner of the shared file and other processes running as that user can still change it.

**`snek prove --check` of everything takes the last pass of the same files.** It keeps what a run said that passed in `~/.cache/snek/checked`, for a day, by the hash of all that decides it: the running `snek`, the toolchain and the sandbox, each file in `rattle/`, and what foreign code is built from. It reads all of those again each time, and never takes another host's pass. `--recheck` or `RATTLE2_NO_CACHE=1` checks each file in the cache again, as any edit does. A pass that is taken leaves `.tmp/proofs` as it was. The key includes the runner executable. Even on a hit, the native runner hashes the compiler and checks the sandbox before `snek` prints the old result. Wall time, as the median of three runs in turn on a busy host with 32 threads, before and after:


| | Before | After |
|---|---|---|
| `snek prove --check`, nothing changed | 6.5 s | 0.31 s |
| The same with `--recheck` | 6.5 s | 2.4 s |
| `snek prove --check` after an edit of `thiserror`, whose proof takes 0.9 s of it | 7.2 s | 2.1 s |
| `snek fetch` with nothing to get | 0.45 s | 0.08 s |

**`snek status` checks file stamps.** After [runner setup](../rattle/snek_runner/README.md), it runs no proof steps. It can reuse a previous hash if the file's device, inode, size, `mtime`, `ctime` and mode are as they were then. `~/.cache/snek/seen` has those of the objects in the cache, and `.tmp/snek/seen` those of the compiler and of a checkout's files. `just fetch` does the same with the MIR in `~/.cache/snek/mir`, whose bytes each use of it still checks.

- **Ruled out, and tested**: any write to a file, a chmod, or another file in its place has it read again, also if its size and `mtime` stay the same.
- **Trusted, by `status` alone**: that a file whose times didn't change has the bytes that it had. A disk that loses a bit shows only when a run reads that file, or in `rattle/snek.sh cache verify`, which reads all that the cache has. No proof goes by times: `just prove` and all that writes MIR check the hash.

| `snek status`, nothing changed, medians on a 32-core desktop, busy with other work | Before | Now |
|---|---|---|
| This repository, 215 crates | 52.2 s | 0.16 s |
| [500 crates](../snek/scale.py) that a script makes up, 8,430 steps | 359 s, one run | 0.33 s |

**Light steps don't wait for heavy ones.** As many steps run at once as fit into the memory and the cores of five of the largest theorems, by [weights](../snek/src/drive.rs) that we measured. With nothing proven yet, `moq_session` and `moq_mux_core` took 75 s before and 58 s with that, in two runs of each.

**The cache stays small.** A run that added to it deletes, at its end, what no run used for 30 days, and then, while more than 20 GB are left, first unpacked copies and then steps, from what was used longest ago. `SNEK_CACHE_DAYS` and `SNEK_CACHE_GB` change that, or `--cache-days` and `--cache-gb`. A day of heavy work adds about 1 GB, and copies of what later runs use of that, which are about 5 times as large. All that our tree needs today is 0.6 GB of copies, beside 3.7 GB of compressed files from some days of work. A run pins what it looks up or makes until it ends, however it does, so another run never deletes that, and the cache can be larger until then. What was deleted is only a miss: its step runs again. We **tested** this with runs and deletions side by side, and with a run that is killed.

| `moq_wire` and the 6 crates below it, on NixOS with 64 cores, busy with other work | |
|---|---|
| Our first driver, with nothing proven yet | 67 s |
| `snek`, with nothing proven yet | 28 s |
| Nothing changed, here or in a second checkout | 0.5 to 0.8 s |
| A trial of `moq_ietf`, the first and the second time | 17 s, 5 s |

These are single runs. The MIR had the same bytes each time.

`just toolchain` also [builds the runner](../rattle/snek_runner/README.md#the-runner-in-rattle) on x86-64 Linux.

**What you trust.** Besides what Rattle trusts, a verdict from `just prove` trusts our scripts, in place of Bazel, and the machine that proved the standard library. That is [pinned by its hash](../snek.toml), and `just stdlib` builds it again from source: Ubuntu and NixOS gave the same bytes. AnTT has accepted false statements from a stale cache, so every step of a proof starts without one. Only a trial keeps it, where no proof looks. You also trust whoever can write to your `~/.cache/snek`: a hash finds damage, not a lie. The native runner uses [the ledger in Rattle](../rattle/snek_ledger/README.md#the-ledger-in-rattle), [a check of its plans](../rattle/snek_plan/README.md#the-plan-in-rattle), [what it says of a crate](../rattle/snek_standing/README.md#the-standing-in-rattle) and [its schedule](../rattle/snek_schedule/README.md#the-schedule-in-rattle). The [Rust bootstrap](../snek/src/lib.rs) is **tested**. Its [tests](../snek/src/session/test.rs) let steps finish in any order, fail or lose their entry, and compare it with the plain rule. [Others](../rattle/test.sh) run Rattle, and check that a false contract, a failed theorem below a finished crate and a damaged cache each leave nothing proven.

## How fast a crate is

`just bench` runs each function that a crate's `snek.toml` has as `interpreted`, over the inputs that Git has for the interpreter, in Rattle's own x86-64 binary at `-O3`. It fails unless each gives the interpreter's answers. The cost is what the whole process runs for one pass over them, without what it runs for none. `--json` has the same numbers.

- **It counts instructions**, in Valgrind's Callgrind, as `swole sim` does. So a busy host gives the same numbers, and only what changed is counted again. `--wall` takes the CPU time of all threads on this host instead, for user and system together, the least of ten. The time by the clock is only beside it, since more threads shorten that and save nothing.
- **`--base COMMIT`** builds that commit's sources the same way, with the Rattle that it pins, and shows each change.
- **`--compare-rs`** also builds the same programs with `snek rs` and rustc, at `-O3` with fat LTO. It prints a table for each compiler, and one line with the geometric mean of what native costs over what LLVM costs. Without it, no Rust is made or compiled.

With `--compare-rs`, Rattle's compiler runs 0.77 times the instructions of LLVM, over 131 functions of 33 crates. **That isn't 0.77 times the CPU time.** By `--wall`, the six of `varint` and `slab` take the same CPU time, where they run 0.81 times the instructions. All of this was counted before [`mir2rs` told LLVM](https://github.com/kixel-ai/rattle2/pull/192) that a pointer in a field isn't null, and not again since. The functions are those that test a port, so some of their work is to read a script and hash what came of it, and no user waits for that. A speed is measured, and never proven.

Rattle's binary finds the end of its stack with a system call that Valgrind doesn't know how to answer. So what is counted is a copy that first [writes to its stack](../snek/src/bench.rs), which the run with no pass also does.

**`just rs-bench`** asks something else: what a port's Rust costs through LLVM, beside what it was ported from. `swole` counts both on the same recorded scripts, and `[[rs.benches]]` in the crate's `snek.toml` names the benchmarks. With `--base COMMIT`, the other side is the port of that commit, by its own benchmarks. What it counted of a commit, it never builds again. `--wall` takes CPU time, also of those that run threads. `RUSTFLAGS` reaches both sides, so `RUSTFLAGS=--cfg=mir2rs_scalar` leaves out the vectors. What is fast here needn't be in Rattle's own binary, nor the other way round.

**`just rs-inspect`** says where those instructions go. It is `swole inspect`, with the line of Rattle beside each line of generated Rust, as in `slab/mir.rs:2940 ← rattle/slab_store/src/store.rt:285`. With `--base COMMIT` it shows what changed since then. That works for benchmarks of ours alone, since `swole` can't build an original into its own checkout of the base. Nothing is guessed. `mir2rs` writes `mir.map` beside `mir.rs`, which says which statement of MIR each line is from. Rattle keeps no lines in its MIR, so [`rattle/lines`](../rattle/lines/make.py) compiles the program again, with a compiler that writes a mark before each statement. A function has lines only if its MIR without the marks is exactly what was proven. That was so for all functions of all 32 programs. The rest says `no line of Rattle`, and names its function: the head and the end of a function, or what was made for a `#[derive]`. The marked program is only ever read, and nothing here is proven.

## What a count of instructions misses

Valgrind counts one instruction for each byte that `rep stosb` or `rep movsb` writes, where a processor counts one for all. glibc clears more than about 2 KiB that way, but copies up to about 8 KiB with plain vectors. So clearing 4 KiB counts as about 4,100 instructions, and copying it as about 400. When [`slab`](../rattle/slab/README.md#slabs) stopped filling its new slabs by copies and took zeroed memory from the allocator, `datagrams` of [`moq_track`](../rattle/moq_track/README.md#tracks) counted 15% more, and took 3% to 8% less CPU time in two runs. `write_send_ack` of [`kuic_buffer`](../rattle/kuic_buffer/README.md#quic-buffers) counted 37% to 51% more, and took 6% to 7% less in one. Measured alone on one core of a Core Ultra 7 270K Plus, once, by its own counters:

| A reused slab of | Filled by copies | Zeroed by the allocator |
|---|---:|---:|
| 256 B | 239 instructions, 8 ns | 142, 6 ns |
| 4 KiB | 939, 37 ns | 321, 38 ns |
| 64 KiB | 1,433, 880 ns | 391, 765 ns |
| 256 KiB | 2,795, 4.6 µs | 480, 3.5 µs |

If a count rises and `memset` or `memcpy` is why, look at `--wall` too.

## A crate's `snek.toml`

List the crates a library uses in `deps`. A crate with `src/main.rt` can also set `program-deps = ["record"]` for dependencies used only by its program. The program sees both lists. Its library tests and other crates using the library follow only `deps` at every level. Each dependency belongs in just one list.

`snek` finds the crates by these files, so a new one edits no shared list. A port also pins its commit in the [root's](../snek.toml), unless it is there already. The file has what the crate uses, and `[rs]` if Rust is made of its MIR: [what Rust can call, what Rattle's interpreter runs, and where that Rust is tested](../rattle/worker/snek.toml), and whether it [picks AVX2 as it runs](simd.md#avx2-and-fma-in-a-build-for-any-x86-64). An unknown key is an error, and so are proofs without the file. The root's pins Rattle, its standard library and each commit that we ported from. A crate sees only what it names and what those use in turn, so an edit to any other makes no proof of it stale. Of one that is a program too, it sees only the library: a file that `lib.rt` doesn't reach is that program's own. `snek` doesn't complain if a crate uses one that it only has through another.

**`[c]` is for a program of which `just c` makes [a library that C calls](../rattle/c_abi/README.md#a-library-that-c-calls)**, [such as `c_abi_models`](../rattle/c_abi_models/snek.toml). It has the functions that C can call, what a crate below declares, each with its name in C, the C files that are part of the library, the names that [only its host has](../rattle/cpython_bytes/README.md#cpythons-rules-as-types), and the types that only C knows what is in. A program has only one of `[c]`, `[rs]` and `[foreign]`. Its MIR is kept, uploaded and fetched like that of `[rs]`.

**`[js]` is for a crate that is only a test of [`mir2wasmgc`](mir2wasmgc.md#straight-to-webassembly-gc)**, and [`collections`](../rattle/collections/snek.toml) is the one there is. It has no `[rs]`, `[c]` or `[foreign]` beside it. Its `exports` have a function each, with its name in JavaScript, and `calls` names the function that prints a line for each call in `mir/calls.txt`. The exports of any other crate are those of its `[rs]`.

**`[foreign]` is for a program that calls [foreign code](../rattle/native_ffi/README.md#foreign-calls)**, [such as `native_ffi`](../rattle/native_ffi/snek.toml). It names the script that links that code with what Rattle writes, all files that this comes from, the committed list of axioms, and the stack that the code gets. `just prove` stages the declared inputs in a private temporary directory and runs the linker offline there, then proves the program with the image and fails if the verdict took other axioms than the list has. Both are steps like any other, so they run only after an edit, and one of the code, the script, the list or a declaration makes the proof `stale`. The trusted link scripts also need the host toolchain on `PATH`. `snek_runner` uses a C compiler. `native_ffi` vendors dependencies from the local Cargo cache and builds offline in a private Cargo home. For a program without a `snek.toml`, there are `--foreign`, `--image` and `--axiom`.

**`[oracle]` says what a crate is a port of.** `files` has each file of the original that we ported, with the hash of its contents, under the commit that it is from. `just drift` asks GitHub for `main`, and fails if one of them changed or is gone, or if GitHub doesn't answer. [`harness`](../rattle/moq_wire/snek.toml) is the folder in `parity/` that calls both. `checkout` names the commit that it builds, and `ported` instead gets only the files that crates of ours port from those commits. `just parity` gets them into `.tmp`, checks the hash of each ported file, and runs the harness's `patch.sh`, for what no manifest can say, such as a module that makes something private public. Then both sides take `count` random inputs of each kind. `just record` has the original answer random inputs and those that we keep, and [picks the cases](testing.md#recorded-cases) from them. `answers` says which file has them, and stays as it was until all are there. What agrees is **tested**, and never proven.

**`[external.NAME]` in the root's `snek.toml` is for a crate of another repository**, so that a shared library has one owner and no copies. `deps` then takes its name like that of any crate:

```toml
[external.rbsp]
git = "https://github.com/moq-dev/kodecs"
rev = "17f1035e79815a7bc54e1acd9493c00362af6ce7" # All 40 digits: no branch, tag or shorter hash.
path = "rattle/rbsp"
```

- **It brings what it uses**: the crates beside it in that commit, and those that the `[external]` of that commit's root pins. Two crates of one name are refused, unless both are the same folder of the same commit.
- **`~/.cache/snek/git/COMMIT` has all files of a commit**, read-only. Only what proves or asks what is proven (`just prove`, `just mir`, `just status`) gets it. `just fetch` and a build of the Rust don't: they need the hash in `mir/rpkg.sha256`, and `just fetch` only checks that the MIR is of the pinned commits.
- **Each file is checked against the hash that the commit has for it whenever it is read**, and an edited one is refused. Rattle's sandbox has them as it has ours, by their contents, which are in the key of each step. `sources.sha256` lists them as `COMMIT:PATH`, which `git show` takes, with each `snek.toml` that decided what they use.
- **Proven or tested**: with the [pinned Rattle](../snek.toml) of this repository, each of these crates is proven here again, for 64 bits, and no verdict of its owner counts. What reads the pins and gets the commits is Rust, which is only **tested**, [without Rattle](../snek/src/external/test.rs) and [with it](../rattle/test_external.sh) by `just test-external`.

**`snek rs` is the Rust/LLVM backend for bootstrapping**, beside Rattle's own compiler, whose binaries `just prove --executable` makes. `snek rs emit` writes the Rust that a build makes, which only tests check. Both call the [`mir2rs`](../mir2rs/src/lib.rs) library, and nothing that proves does. So an edit to the translator makes tests run again, and never a proof. Another translator starts from [`rattle-ir`](../rattle-ir/src/lib.rs), the library that reads [a crate's package](#the-package-of-a-crate) for `mir2rs`: it gives the syntax, the types with nothing generic left, their layouts, and the types in each signature. It writes no code.

**[`rattle_lower::mono`](../rattle-lower/src/mono.rs) lowers a whole program once, and `mir2llvm` writes what it has.** It fills in every generic argument, finds which functions each table of a `dyn` leads to, and says where each function comes from: its MIR, the target's heap, the backend's runtime, C or a stand-in. Beside that are [what each function may do](../rattle-lower/src/mono/effects.rs), such as wait, allocate or loop, and [what the crate exports](../rattle-lower/src/export.rs). `snek ffi` and `snek inspect wide` read the first of those. Only a backend whose callers prove nothing asks which exports are safe for them, and `mir2llvm` does not. `mir2rs` still has all of this on its own. Rattle proves only the MIR that this starts from, and the lowering is **tested**.

## The package of a crate

What Rattle proved of a crate leaves the sandbox as one file of JSON, `<hash>.rpkg.zst`, with:

- `program`: its MIR, with each function and type in the order that `mirtext` reached them.
- `interface`: what each public item asks of a caller, with every type as the compiler resolved it, so nothing has to find what a name in the source stands for.
- `targets`: the `#![targets]` of each crate that is in it.
- `schema_version`: [`rattle-ir`](../rattle-ir/src/pkg.rs) reads one version, and refuses any other, a field that it doesn't know and one that isn't there.
- `metadata`, which may be left out: only for diagnostics. It is the one place whose keys a reader doesn't have to know, so nothing that a proof or a safe caller relies on may be there. `mirtext` doesn't write it yet.

The same crate always gives the same bytes. The hash is of the JSON and not of the compressed file, so another zstd changes nothing. `snek inspect mir spike` prints the MIR as text, which [`mir2wasm`](../rattle/mir2wasm/README.md#straight-to-webassembly) reads and [`shown.mir`](../rattle/spike/mir/shown.mir) has some of. Rattle's own MIR is what is **proven**. `mirtext`, the package, its reader and that text are only **tested**: all that we translate from it answers as Rattle's interpreter does on the crate's inputs.

## A proven crate on crates.io

A crate of Rattle can be a package of Rust in the same folder: a `Cargo.toml` beside its `snek.toml`. Copy [`snek/tests/consumer`](../snek/tests/consumer), whose [`build.rs`](../snek/tests/consumer/build.rs) uses only `std` and needs no `[build-dependencies]`, and set the name. Have Git ignore `target/` and the Rust, with `**/src/generated/`, as `src/generated/` in the root's `.gitignore` would match only there.

| Where | What `build.rs` does | What it needs |
|---|---|---|
| A Git checkout | runs `snek rs emit`, with `--size` at `opt-level` `s` or `z` | `snek` on `PATH`, and the MIR from `snek fetch` |
| A published package | takes `src/generated`, which it has, and fails if that isn't of the `mir/rpkg.sha256` and `snek.toml` beside it | nothing: no `snek`, no `mir2rs` and no network |
| A checkout with `src/generated` | the same, and fails if the `snek` on `PATH` has another translator | a `snek` only for that last check |

**Rattle proved the MIR, for a 64-bit `core` and `alloc`.** `mir2rs`, `rustc` and the package are only **tested**, which the crate's docs and what is generated say too.

`snek rs emit` keeps the Rust in `~/.cache/snek/rs`, by the hash of the MIR, the crate's `snek.toml`, the translator, `--size` and each `--export`. So the same again needs no MIR, also after an edit of the rest of `snek`. `snek rs translator-digest` prints the hash of that translator, which is of the sources of `mir2rs` and `rattle-ir`. That may have a tenth of `--cache-gb`, and `snek cache prune` tidies it too. Cargo runs `build.rs` again once the `snek` that it found on `PATH` changes. With a `build.rs` from before it did that, or another `PATH`, run `cargo clean -p CRATE`.

A release takes three steps:

```bash
snek rs materialize CRATE     # writes src/generated
snek rs verify-package CRATE  # packs it, then checks and tests that offline, with no snek on PATH and an empty cache
cargo publish --allow-dirty   # or `release-plz release`, with `publish_allow_dirty = true`
```

- **Delete `src/generated` after a local try.** While it is there, a build takes it. It fails once `mir/rpkg.sha256`, `snek.toml` or the translator of the `snek` on `PATH` is another one, but an edit of a `.rt` alone changes none of these.
- **A published package never asks the `snek` on `PATH`**, as whoever builds it can't write its Rust again. Its `build.rs` knows it by the `Cargo.toml.orig` that Cargo adds, so `cargo publish` doesn't check the translator either: `verify-package` does.
- **The materialized-package test runs Clippy with warnings denied and checks the generated crate with `--cfg mir2rs_scalar` outside the workspace.** This catches generated-code lint, configuration and scalar-build regressions.
- **`verify-package` refuses** Rust that isn't of the committed MIR, a package that lacks the Rust or what was proven (`.rt`, `specs/`, `proofs/`, `mir/rpkg.sha256`), any other file of `mir/`, and more than the 10 MiB that crates.io takes. `--offline` binds only Cargo: nothing stops a build script from using the network.
- **The published Rust is always the one for speed**, as a package can't have both. `opt-level = "s"` still works there, and gives a larger program than in a checkout.
- **release-plz** needs `materialize` only before `release-plz release`. `release-plz update` and `release-pr` copy the repository without what Git ignores, so to them each package differs from the published one. They then take only the commits since the release's tag, so keep `git_tag_enable` on. We read that in [its source](https://github.com/release-plz/release-plz/blob/d83d34eb6021baaffb11851f20b1a1ad244f39b6/crates/release_plz_core/src/command/update/updater.rs#L734), and didn't run it.
- **A new version makes no MIR stale.** `sources.sha256` has no `Cargo.toml`, `Cargo.lock` or `.rs` of a crate. It has all else that Git knows there, such as data in `tests/`.

[A test](../snek/tests/consumer.rs) does all but publish, with a package of each of these. In the checkout and in the package, it gives the answers of Rattle's interpreter on all recorded inputs:

| Package | `.crate` |
|---|---:|
| `kodecs_h265` | 321 KiB |
| `moq_auth` | 294 KiB |

## MIR for hosts without Rattle

Git has the SHA-256 hash of [each crate's package](#the-package-of-a-crate), and `~/.cache/snek/mir` has the package itself. [Beside it](../rattle/spike/mir/rpkg.sha256) are the hashes of the answers and the sources that came with that MIR, so files of two proofs, which a merge can leave side by side, are refused on every host and by every build. On x86-64 Linux, `just ci` proves what changed and fails if a hash or an answer differs from what Git has. `just mir` writes these files, for a named crate also those of each program that uses it and has the MIR of other sources, and `just upload` or `just mir --upload` uploads the package to `https://mir.moq.dev` (`SNEK_R2_ENDPOINT`, `SNEK_R2_BUCKET`, `SNEK_R2_ACCESS_KEY_ID`, and `SNEK_R2_SECRET_ACCESS_KEY`), where nothing is ever replaced. That is a normal part of a push, and as public as the branch: only a maintainer can delete it. `just ci` there also fails if the store lacks it. [The lines of a crate for a debugger](mir2llvm.md#lines-for-a-debugger) go the same way.

Any other host gets the MIR with `just fetch`, which `just ci` runs, and refuses bytes with another hash and sources that changed since. It can then test the Rust, but nothing is `proven` there. A plain `cargo build` never uses the network: without the MIR, it fails and names these commands. Comparing against a pre-cutover commit (`--base`) reuses the current checkout's `mir_url`, so packages older than the backfilled set must be cached locally.

**It is quick enough to run before every push.** What `snek prove --check` of 30 programs costs, in seconds of CPU time, once each on an x86-64 host with other work:

| What changed | CPU time | Steps that ran, of 669 |
|---|---:|---:|
| nothing | 9 s | 0 |
| a comment in `kio` | 17 s | 12 |
| a comment at the top of two files of `moq_wire` | 54 s | 5 |
| one line of `moq_wire` | 198 s | 3 |

With an empty cache, all 415 steps of 27 programs once took 4 min 21 s on `azure-x64`, with 64 cores and a load of 100 to 160 from other work.

The interpreter costs the most, so each function that it runs is a step of its own, which sees only [the MIR that the function reaches](../snek/src/sandbox/interpret.rs). It answers again only when that, its inputs or the interpreter changes.

`just migrate` does the mechanical part of turning Rust into native Rattle. It resolves each `cfg`, drops tests, lints, debug assertions and `?Sized`, derives `Drop`, and then follows Rattle's errors to add `Drop` bounds and to write out what a lossy `as` does. A bound goes to a type parameter, its associated type or an `impl Trait`, and only where one place can be meant. The rest it leaves to you, and names, with each file that only tests used. Those tests still check the original Rust, not what it writes. For a stack of crates, migrate the lowest first, and pass those that a crate uses with `--dep`, in that order. [Its test](../rattle/test_migrate.sh) does so with two small ones. Nothing it writes is proven until `just prove` passes. We compare its integer casts with Rust's, but not those from or to floats.

**With `--rust`, it only strips the crate, and keeps the rest in Rattle's dialect of Rust.** That is [the way to start a port](../rattle/GUIDE.md#port-in-the-dialect-of-rust-first): most files are proven memory-safe as they are, and may still panic. [moq-net's priority queue](../rattle/moq_priority/README.md#priority-queue) started that way, and now never panics. [`thiserror`](../rattle/thiserror/src/lib.rt) takes the attributes of the crate of that name, and [its tests](../rattle/thiserror/src/test.rt) are what that shows.

`just migrate` is adapted from [ts-rattle](https://github.com/pingdotgg/ts-rattle) ([MIT](../migrate/LICENSE)).

## In another repository

`snek` is one executable with all of our scripts and programs in it, so a repository needs only crates and a `snek.toml` at its root:

```toml
repository = "moq-dev/kodecs"
mir_url = "https://mir.moq.dev" # public MIR, line maps and stdlib
# crates_dir = "rattle"         # the folder with the crates, each with a snek.toml of its own
# skipped = ["old"]             # folders in that with proofs that `snek` leaves alone, without which it refuses proofs with no snek.toml
```

- **Public downloads** use `curl` over HTTPS from `mir_url`. `snek fetch`, `snek toolchain` and `snek upload --check` need no GitHub login. Each MIR and line map is named by its SHA-256 before compression. The stdlib pin hashes the compressed archive.
- **Publishing** checks public availability at `mir_url` with HEAD and creates missing keys in Cloudflare R2 using curl's `--aws-sigv4`. Set `SNEK_R2_ENDPOINT` to the HTTPS S3 endpoint, `SNEK_R2_BUCKET` to the bucket behind the public URL, and supply `SNEK_R2_ACCESS_KEY_ID` and `SNEK_R2_SECRET_ACCESS_KEY` only for writing.
- **The pinned Rattle** is the one of this `snek`, as `mirtext` compiles with no other. `snek toolchain` gets `stdlib-<sha256>.tar.zst` from `mir_url` and checks each hash. A `[rattle]` in that file takes its place. Either way it is in each `sources.sha256`, so with a `snek` of another pin the MIR that Git has is of other sources, and `prove --check` and `fetch` say so.
- **`record`** comes with `snek`, for each crate that has it in its `deps`. So do `ffi_runtime` and the `ffi_free`, `ffi_parked` and `history` around it for `snek ffi`, with `cpython`, `cpython_glue`, `cpython_raw` and `cpython_values` for Python, `jni_raw` for Kotlin, and `napi_raw` and `napi_values` for Node and React Native, which go to `.tmp/snek/runtime`. A repository's own goes first, and so does an `[external.record]`. A crate that you pin by `[external]` and whose repository has no `record` shares yours, or else the one of `snek`. If its repository has one, and yours use that of `snek`, `snek` says what to pin. Those of `snek` for `snek ffi` refuse one of the others that isn't.
- **`snek ffi CRATE --lang c`** writes the C functions as Rattle to `rattle/CRATE_c`, as here. `snek prove --write CRATE_c` proves them, with the runtime, and `snek c CRATE_c` makes the library. That needs LLVM's `clang`, `opt` and their like on `PATH`, which no `snek` brings: `nix develop github:kixel-ai/rattle2#llvm` has them.
- **`snek ffi CRATE --lang python`** writes the extension as Rattle to `rattle/CRATE_py` and `rattle/CRATE_pyraw`, and the package to `.tmp/ffi/CRATE/python`. `snek prove --write CRATE_py` proves it, and `snek c CRATE_py --python abi3` makes the extension.
- **`snek ffi CRATE --lang kotlin`** writes the JNI crate to `rattle/CRATE_kt` and the wrappers to `.tmp/ffi/CRATE/kotlin`. Run `snek prove --write CRATE_kt` and `snek c CRATE_kt` to build the [direct JNI library](snek-ffi.md#kotlinjvm-and-android).
- **`mir/cases.txt`** has the inputs that the interpreter runs, with a line `FUNCTION INPUT` for each. `snek record` picks them only in this repository, so write them by hand: `snek prove --write` adds the answers.
- **Git should ignore `.tmp/`**, where `snek` writes.
- **`rattle/** -text` in `.gitattributes`** keeps Git for Windows from changing line endings, as `snek` hashes the files as they are. Without it, `fetch` there takes all MIR for that of other sources.

| Where | How to get it | What it does |
| --- | --- | --- |
| x86-64 Linux | The flake or [release archive](https://github.com/kixel-ai/rattle2/releases), with a C compiler for runner setup | Proofs run directly without `bwrap` or Nix `rattle-root` |
| Other hosts | The flake on Unix, or a [release](https://github.com/kixel-ai/rattle2/releases) archive for ARM64 Linux, ARM64 macOS or x86-64 Windows | `fetch`, `rs`, `ffi`, `drift` and `status`. It refuses `prove` and `check` |

What it bundles is an input of each step that sees it, so another `snek` proves a crate again only if that changed. [`standalone.sh`](../snek/tests/standalone.sh) tests all this in a new repository, and `just ci` runs it. [`release.yml`](../.github/workflows/release.yml) runs it with each archive on its own platform before it publishes any.

## Why we don't fork Rattle

We tried a [fork](https://github.com/kixel-ai/rattle/compare/main...perf) with the performance fixes of 13 pull requests that Anthropic hasn't merged. It proved the same crates and gave the same MIR, but took 1 to 9% more CPU time, on a host busy with other work, so some of that may be noise:

| CPU time | Anthropic's | Fork |
|---|---|---|
| `spike` | 11.6 s | 12.6 s |
| `wait` and `wait_race` | 40.1 s | 40.5 s |
| `paths` | 9.7 s | 10.1 s |
| `kongest` | 76.2 s | 77.1 s |
| The standard library | 2139 s | 2187 s |

These are medians of 5 rounds with nothing proven yet, but one run for the standard library. After an edit of the last crate, it took 3 to 5% more. Most of the time goes to AnTT, which none of the 13 changes. So we dropped it, and trust one compiler instead of two. A faster `just prove` has to come from AnTT, or from giving it less to check.
