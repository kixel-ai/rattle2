# Proving a crate

<!-- proven: collections -->
| Claim | How we know |
|---|---|
| `snek` alone proves a crate in [another repository](#in-another-repository), where none of our scripts are, and an edit of a script that is bundled in it reaches the keys of the proof | **Tested** on x86-64 Linux, ARM64 Linux and ARM64 macOS. The crate there is **proven** by Rattle, about its MIR |
| [A package for crates.io](#a-proven-crate-on-cratesio) that `snek rs materialize` fills answers as Rattle's interpreter does, and builds without `snek` | **Tested**, [in detail](#a-proven-crate-on-cratesio). No proof covers the Rust in it |
| [`collections`](../rattle/collections), scripts on `BTreeMap` and `Arc`, never panics | **Proven** by Rattle, about its MIR |
<!-- /proven -->

**Contents:** [ARM64 bundle](#the-arm64-bundle) · [Benchmarks](#how-fast-a-crate-is) · [`snek.toml`](#a-crates-snektoml) · [Packages (`.rpkg`)](#the-package-of-a-crate) · [crates.io](#a-proven-crate-on-cratesio) · [MIR distribution](#mir-for-hosts-without-rattle) · [External repos](#in-another-repository) · [Rattle compiler](#the-rattle-compiler) · [Cargo releases](#releases-of-cargo-crates) · [32-bit stdlib](#the-standard-library-at-32-bits)

Rattle's proof covers the MIR produced by its pinned compiler. The translator, generated Rust, CLI freshness checks and package
materialization are tested, and never extend that proof.

[`snek`](../snek) checks and proves crates. Each command has a short answer that starts with what failed, and `--json`:

```bash
just check moq_ietf --only object,hop # try the functions whose names start with `object` or `hop`, in seconds, which proves nothing
just lookup --rulesets             # import lines and full ruleset bodies. Append words to filter by name, module or body
just lookup length append          # lemmas, specs and contracts of Rattle's libraries with these words in their names, and how to import each
just fmt-rattle --check            # what would change if `snek fmt` formatted the .rt and .antt files that this branch changed
just prove moq_wire                # prove a crate and all below it, by its name or its folder in rattle/
just prove --write moq_wire        # and keep its MIR, and rewrite the MIR's hash and the answers, as `just mir` does
just prove --write --stale         # the same for just the programs whose mir/ is stale, missing or in conflict, as `just mir` without a crate does
just prove path/to/lib path/to/bin # other folders, first to last. src/, specs/ and proofs/, with no Bazel and no sudo
just prove --tests path/to/lib     # prove its #[test] functions with it, and run them
just prove --o3 path/to/bin        # prove it, and compile it as fast as Rattle can, to .tmp/proofs/NAME
just prove --o3 --notes path/to/bin # print functions that Rattle's O3 optimizer declines
just prove --o3 --no-fallback path/to/bin # fail instead of retrying O3 with a fallback
just prove --unproved path/to/bin  # only compile it, to .tmp/proofs/NAME-unproved
just bench moq_wire --base main     # count its instructions in Rattle's own binary, beside another commit's
just bench --notes                  # print O3 optimizer notes while building benchmarks
just bench --compare-rs            # count all of them beside the same programs from `snek rs` and rustc
just rs-bench                      # count each port's Rust through LLVM, beside what it was ported from
just rs-bench moq_wire --base main # include another commit's port, and --wall takes CPU time
just rs-bench --permanent --base main --max-regression 0
just rs-inspect slab --bench 160   # where that Rust spends its instructions, by the line of Rattle
just status                        # report crate status after toolchain setup, which may prove the runner
just explain moq_wire              # why each step ran the last time, and which input had changed
just prune --dry-run               # say what is old in the cache of proofs, or delete it without --dry-run
just migrate path/to/rust path/to/new --off feature=lab --dep path/to/lib # each --dep is a crate of native Rattle that it uses
just migrate path/to/rust path/to/new --rust # keep it in Rattle's dialect of Rust, and prove only that it is memory-safe
```

`--notes` and `--no-fallback` apply to Rattle's native x86-64 `-O3` backend. `snek prove --o3` and `snek bench` refuse these flags on hosted ARM64 backends, where `mir2llvm` builds the executable.

A failed `just check` prints each open goal. The first few have what is known there and the lines that would answer them, cut short for a whole crate and in full with `--only`, and the log that it names has the rest. A prefix that no function has gets those that someone may have meant, from the crate's compiled bodies.

`just lookup --rulesets` lists every matching public ruleset unless you supply `--limit COUNT`. With `--json`, each entry in `lemmas` has the declaration in `signature`.

`just lookup` reads the libraries that proofs get, without AnTT. It prints an import only for what a proof can name, so through modules that are all `pub`, and names the sections whose parameters a lemma takes first. `just test-prove` has AnTT take each import that it can print of these libraries. It matches words, never goals: search by goal is for AnTT to offer ([rattle#231](https://github.com/kixel-ai/rattle/issues/231)).

`snek lookup --crate CRATE WORD...` also searches a crate and all that it uses, and `--workspace` all crates of the repository and all that those use: their specs, their lemmas as `specs.Lemmas`, and their contracts. Each match names its crate. Neither fetches anything: a commit of `[external]` that isn't on this host is an error, which `snek fetch --sources` mends. A `generated` crate is written again first, and if that fails, `--crate` refuses it and `--workspace` names what it leaves out. `just test-prove` has AnTT take the imports of `--crate` for one small crate and the one that it uses of another repository. For any other crate, and for `--workspace`, nothing checks them, and a crate can only import from those that it uses.

A program's proven MIR goes to `.tmp/proofs/NAME.mir`. A fresh `prove --check` invalidates old outputs and compares the MIR from the cache. Use `--check --out DIR` to also export a copy. `proven` is only ever Rattle's verdict on its own MIR: a trial says `trial`, Rattle's own binary passing its tests says `tested`, and what an edit made old says `stale`. What rests on contracts of [foreign code](../rattle/native_ffi/README.md#foreign-calls), or of functions that [a library only declares](../rattle/snek_standing/README.md#the-standing-in-rattle), says `conditional`, with the names of a program's axioms or of the crates that declare a library's, and never `proven`.

**A step runs once for all checkouts.** The cache in `~/.cache/snek` keys each step by the compiler, standard library, staging implementation, command and declared inputs. Worker steps add the worker binary, and image steps add the host compiler versions. Rattle checks the files named in earlier contracts, theorems and typings again. Even a comment in one of those files can therefore rerun a dependent step. Each run checks the files it uses against their hashes. Steps can start as soon as the contracts below them are ready. A proof requires all the proofs below it.

**Run only trusted projects.** Each step starts with a cleared environment in a fresh directory containing read-only hard links to immutable cache files, fixed links to the read-only toolchain and writable scratch space. Hard links avoid copying the bytes. Staging falls back to a read-only copy across filesystems. This keeps writes to inputs away from the shared store and catches missing relative dependencies. There is no mount namespace. A program can still open absolute host paths and use the network. [Third-party corpora](testing.md#programs-that-others-wrote) use networkless `bwrap` separately.

**Runs share what they unpack.** The first run that needs a compressed file unpacks it to `~/.cache/snek/unpacked`, read-only, and each run hard-links that file into a folder of its own and then checks the linked file's hash. MIR that a run would write again byte for byte to `.tmp/proofs` stays the same file. Medians of three runs on a busy host, of `snek` as it was and as it is:

| | Bytes written | CPU time |
|---|---|---|
| `snek prove --check` of 52 programs, nothing changed | 1,265 MB to 25 MB | 12.5 s to 11.6 s |
| The same in two checkouts at once, together | 2,531 MB to 51 MB | 19.2 s to 17.5 s |
| `just prove slab` after an edit of it | 39 MB to 14 MB | no gain: 30 s, nearly all of it Rattle's |

What is left are the sources that a run reads, and its notes for `just status`. The very first run also writes the copies.

- **Ruled out, and tested**: an object with another byte, or one that was cut off, by a crash for example, is never used. It is made again, or its step runs again if the compressed file is damaged too. A cache object that someone deletes or replaces after a run's check changes nothing for that run, whose hard link is to the inode that it checked.
- **Trusted**: that nobody writes into that file itself after the check. Steps get read-only hard links. The owner of the shared file and other processes running as that user can still change it.
- Direct runner staging thaws directory permissions only. It leaves the modes of hard-linked regular files unchanged, so a shared `0444` or `0555` cache inode remains immutable after the step.

**`snek prove --check` of everything takes the last pass of the same files.** It keeps what a run said that passed in `~/.cache/snek/checked`, for a day, by the hash of all that decides it: the running `snek`, the toolchain and the sandbox, each file in `rattle/`, and what foreign code is built from. It reads those inputs again each time and never takes another host's pass. Each pass lists just the step keys and object hashes it used. Up to 16 workers check the sealed receipts, check that the packed objects are present and read any object whose file stamp changed. A missing or damaged dependency, or an older marker without a list, forces a normal check. Evicting an unrelated step leaves the pass intact. `--recheck` or `SNEK_NO_CACHE=1` bypasses the pass, as any edit does. A pass that is taken leaves `.tmp/proofs` as it was. The key includes the runner executable. Even on a hit, the native runner hashes the compiler and checks the sandbox before `snek` prints the old result, and the library goes by its [file stamps](#how-fast-a-crate-is). Wall time, as the median of three runs in turn on a busy host with 32 threads, before and after:


| | Before | After |
|---|---|---|
| `snek prove --check`, nothing changed | 6.5 s | 0.31 s |
| The same with `--recheck` | 6.5 s | 2.4 s |
| `snek prove --check` after an edit of `thiserror`, whose proof takes 0.9 s of it | 7.2 s | 2.1 s |
| `snek fetch` with nothing to get | 0.45 s | 0.08 s |

**`snek status` checks file stamps.** After [runner setup](../rattle/snek_runner/README.md), it runs no proof steps. It can reuse a previous hash if the file's device, inode, size, `mtime`, `ctime` and mode are as they were then. `~/.cache/snek/seen` has those of the objects in the cache, and `.tmp/snek/seen` those of the compiler, the standard library and a checkout's files. `just fetch` does the same with the MIR in `~/.cache/snek/mir`, whose bytes each use of it still checks.

- **Ruled out, and tested**: any write to a file, a chmod, or another file in its place has it read again, also if its size and `mtime` stay the same.
- **File stamps** let `status` and the whole-tree shortcut reuse a hash for an unchanged file. A disk that loses a bit shows only when a run reads that file, or in `rattle/snek.sh cache verify`, which reads all that the cache has. No step that a proof can use runs on stamps alone: the bytes of the library are read first, and so are those of each input, and all that writes MIR checks the hash.

| `snek status`, nothing changed, medians on a 32-core desktop, busy with other work | Before | Now |
|---|---|---|
| This repository, 215 crates | 52.2 s | 0.16 s |
| [500 crates](../snek/scale.py) that a script makes up, 8,430 steps | 359 s, one run | 0.33 s |

**Light steps don't wait for heavy ones.** As many steps run at once as fit into the memory and the cores of five of the largest theorems, by [weights](../snek/src/drive.rs) that we measured. With nothing proven yet, `moq_session` and `moq_mux_core` took 75 s before and 58 s with that, in two runs of each.

**Heavy steps share the host.** Each also takes one of the slots that all `snek` processes on the host share, one per [9 GiB and 7 cores](../snek/src/heavy.rs), or as many as `SNEK_HEAVY_SLOTS` says. One that waits for a slot keeps its weight in its own run, so on a full host that run's light steps can wait too.

**Cache limits.** By default, cleanup removes steps unused for 30 days. Above 20 GB it removes unpacked copies first, then steps in order of last use. Change those limits with `SNEK_CACHE_DAYS` and `SNEK_CACHE_GB` or `--cache-days` and `--cache-gb`. On a shared host with room for many agents' working sets, set `SNEK_CACHE_GB=100` to keep more results across checkouts.

Runs that add to the cache share an hourly cleanup interval. A tighter limit takes effect on the next write. The Rust cache has its own interval. Run `snek cache prune --dry-run` to preview cleanup or `snek cache prune` to run it immediately. Scans leave the cache open to readers and writers. Live runs pin their steps and objects, so usage can temporarily exceed the limit. If receipts change during the scan, object deletion can wait for the next pass. A deleted step runs again when needed.

Toolchains and remote staging directories expire by age, outside the size limit. Cleanup spares the current checkout's compiler, live pins, borrowed toolchain trees and locked remote directories. A toolchain installed before `snek` recorded last use gets a full age interval from its first cleanup. These rules are **tested** in the Rust host, including concurrent use, interrupted runs and damaged receipts.

| `moq_wire` and the 6 crates below it, on NixOS with 64 cores, busy with other work | |
|---|---|
| Our first driver, with nothing proven yet | 67 s |
| `snek`, with nothing proven yet | 28 s |
| Nothing changed, here or in a second checkout | 0.5 to 0.8 s |
| A trial of `moq_ietf`, the first and the second time | 17 s, 5 s |

These are single runs. The MIR had the same bytes each time.

`just toolchain` also [builds the runner](../rattle/snek_runner/README.md#the-runner-in-rattle) on all three proving hosts. ARM64 setup needs [LLVM’s tools](#llvm-and-binaryen) and the host C toolchain.

**What you trust.** Besides what Rattle trusts, a verdict from `just prove` trusts our scripts, in place of Bazel, and the machine that proved the standard library. That is [pinned by its hash](../snek.toml) for each host, and `just stdlib` builds it again from source: Ubuntu and NixOS gave the same bytes on x86-64. On ARM64 Linux or ARM64 macOS you also trust [another compiler and prebuilt tools](#the-arm64-bundle). AnTT has accepted false statements from a stale cache, so every step of a proof starts without one. Only a trial keeps it, where no proof looks. You also trust whoever can write to your `~/.cache/snek`: a hash finds damage, not a lie. Before the first step whose result a proof can reuse, also under `snek check`, a run reads the unpacked library, every byte of it, and compares it with the `manifest` in [`snek.toml`](../snek.toml). The installed runner does this on all three hosts. With `--no-cache`, `--write` or `--upload` it does so before anything else, and `snek toolchain` and `snek cache verify` always do. What leaves nothing new for a proof goes by [file stamps](#how-fast-a-crate-is), and reads only files whose stamp changed: `snek status`, a `snek prove` that finds every step in the cache, and a `snek check` that only runs trials. A stamp shows a write, but not a disk that loses a bit. These rules are **tested**. The native runner uses [the ledger in Rattle](../rattle/snek_ledger/README.md#the-ledger-in-rattle), [a check of its plans](../rattle/snek_plan/README.md#the-plan-in-rattle), [what it says of a crate](../rattle/snek_standing/README.md#the-standing-in-rattle) and [its schedule](../rattle/snek_schedule/README.md#the-schedule-in-rattle). The [Rust bootstrap](../snek/src/lib.rs) is **tested**. Its [tests](../snek/src/session/test.rs) let steps finish in any order, fail or lose their entry, and compare it with the plain rule. [Others](../rattle/test.sh) run Rattle, and check that a false contract, a failed theorem below a finished crate and a damaged cache each leave nothing proven.

### Formatting

`snek fmt [--check] [PATH...]` formats `.rt` files with Rattle's own [`rattle_format`](https://github.com/kixel-ai/rattle/tree/02de178b9799f273b1f11f84d6f565fd8d326263/rattle/tools/format) and `.antt` files with `antt fmt`, both from the pinned bundle. It needs no Nix, so other repositories can run it too. **All of it is tested only.** Rattle has a spec of `rattle_format`, but we compile that `--unproved`, and nothing here checks the spec again.

- **It is opt-in.** A PATH is a file, a folder or a crate's name. Without one, it takes the files that differ from where the branch left `origin/main`, or `--base COMMIT`, committed or not. No gate runs it, so crates that nobody edits stay as they are.
- **`--check`** writes nothing, prints a diff and exits with 1 if anything would change. `--json` lists the files as `changed`, `skipped` and `refused`.
- **All or nothing.** If a formatter refuses a file, `snek fmt` names it with the reason, writes no file and exits with 1. `rattle_format` refuses what doesn't parse, a byte order mark, a `#!` line, and a file whose tokens or syntax it would change. It leaves an item with `#[rattlefmt::skip]` as it is.
- **`antt fmt` also rewrites a little:** it drops brackets and binders that a text doesn't need, and gives lists and `use` lines one form. Unlike `rattle_format` it doesn't compare the result with the original, so prove a crate again after formatting its proofs.
- **It skips, by name,** what `snek ffi` wrote, crates with `generated` in their `snek.toml`, and in this repository the three files that [rustfmt formats](../nix/fmt.nix).
- **Operators.** AnTT breaks lines by how operators bind, and reads that off the modules that a file imports. So `snek fmt` gives it a copy of the crate, of all crates below it, of Rattle's standard library and of the logic, under the names that proofs import. A file that imports an operator from anywhere else is refused. That is so for an `.antt` file outside the `specs/`, `lemmas/` and `proofs/` of a crate.
- **It makes MIR stale.** An edit of a crate's files is one, even of its spaces. After formatting a translated crate, run `just mir --upload CRATE`.

### The ARM64 bundle

ARM64 Linux and ARM64 macOS prove as x86-64 does: `snek toolchain` gets one bundle and builds the runner with LLVM 23 and a C toolchain. Once installed, ordinary proofs need no Nix, `bwrap` or LLVM. AnTT checks the same obligations about the same MIR there, for Rattle's [one model of a host](https://github.com/kixel-ai/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/logic/linux/host/src/Host.antt), x86-64 Linux. What runs that check differs, and **no proof covers it**:

- **The compiler** uses MIR from the pinned source, but [`mir2llvm`](mir2llvm.md) compiled that MIR, as Rattle has no backend for ARM64. Rust's compiler made AnTT, as on x86-64. [`bootstrap-arm64.sh`](../rattle/bootstrap-arm64.sh) links both into one executable. For the [pinned Rattle source](../snek.toml), the bootstrap takes AnTT and its build scripts from fork commit [`3956803f`](https://github.com/kixel-ai/rattle/commit/3956803f0f04276b4a9d2f5acd49ad5a40f0605e). The compiler MIR and standard library come from the pinned source. Linux links a static musl executable and mimalloc. macOS links a native Mach-O executable against `/usr/lib/libSystem.B.dylib`, with fixed path remapping and an `LC_UUID`. [`darwin.sh`](../rattle/darwin.sh) derives that UUID from the stripped executable without the linker's signature, which has the name of the output file, and then signs it as `rattle-darwin`. The pinned Darwin compiler is older than this.
- **Our tools** `mirtext`, `interpret` and `lines` are in that bundle too, compiled the same way, with `helpers.sha256`, which has the hash of each one's sources. After an edit of those sources, `snek` compiles them again with `nix develop .#llvm`; the downloaded helpers make ordinary proving independent of LLVM.
- **The formatters** `rattle_format` and `antt`, for [`snek fmt`](#formatting), are in the bundles of all three hosts, and prove nothing. Rattle's compiler made the x86-64 `rattle_format`, and `mir2llvm` the ARM64 ones. Rust's compiler made each `antt`. On Linux both are static.
- **The standard library** was proven again on ARM64 Linux and ARM64 macOS, by the corresponding compiler. Linux stages it with `bwrap`. macOS stages each step in a private temporary directory with a cleared environment, which provides no mount namespace. That Darwin isolation and the byte-parity checks are tested, not proven.

**Tested** on each proving host, `just ci` compares the MIR, answers, sources and lines of each program with Git. [`snek.toml`](../snek.toml) pins the compiler and the bundle of each host. Each `sources.sha256` attests the commit and [what defines the standard library](#what-makes-mir-stale), and no host's bundle, so all three write the same bytes. What a host has proven is kept under the hashes of its own compiler and bundle alone, and never counts on another.

**A program with a `[foreign]`** in its `snek.toml` has its theorem and types proved on ARM64 too, but not the verdict about its executable, which is x86-64 code. So only x86-64 Linux checks the axioms that Git has for that image, and runs it. On ARM64, `just prove` says so of each that it proves, warns in its summary and has `foreign_image_unchecked: true` in its `--json`. [The runner](../rattle/snek_runner/README.md#the-runner-in-rattle) checks the proof steps and `status --json` marks these MIR rows with the same flag. After an edit of one, also run `just ci` on x86-64 Linux. A program with an [`asm fn`](../.agents/skills/rattle/references/features.md) and no `[foreign]` gets no such note: Rattle can't write its MIR to a file, so `just prove` [fails on it](../rattle/loudness/README.md) on either host.

To build a bundle with the pinned compiler, run `just stdlib`. An ARM64 host first needs `.tmp/packages`, which `just packages` writes on any of the three from the same commit. `just stdlib-arm64` also compiles a new compiler from those, for a new pin.

**To test that the compiler can be built again**, run `just self-host` on ARM64 Linux, copy its `.tmp/self-host/packages.sha256` to ARM64 macOS, and run `just self-host FILE` there, from the same commit. [It](../rattle/self_host.sh) fails unless both hosts write the same packages, and unless each host builds the same compiler twice, in different folders and once without a build cache. The two hosts' compilers are different programs, so nothing compares those. This is **tested** only: it says that a build is repeatable, not that the compiler is right, and `snek prove --check` says nothing of it. The compilers that `snek.toml` pins are older than this test, so a build doesn't give their bytes. For macOS it gives the same code: only AnTT's stamp of its own build, the UUID, the signature and the version that the SDK gives `libSystem` differ.

### Executable backends

On x86-64 Linux, `snek` uses Rattle's native executable by default. A native link failure stops the build. To opt in to hosted LLVM, use `snek prove --hosted --executable CRATE`, `--o3`, `--unproved`, or `--tests`, or run `snek bench --hosted CRATE`. Set `hosted = true` at the top of a crate's `snek.toml` to select it for that crate's programs, tests and benchmarks. ARM64 retains its hosted default. Building hosted executables needs [LLVM's tools](#llvm-and-binaryen).

**MIR checks.** On x86-64 Linux, `just mir` and `just ci` normally build and run the translated program's native `main` and fail if it fails. A hosted crate, or `snek prove --hosted --check` or `--write`, skips that native link and run. The pinned compiler still proves the MIR and the interpreter checks still run. [The native runner](../rattle/snek_runner/README.md#the-runner-in-rattle) decides all of these. Native crates and all x86-64 `[foreign]` image and axiom checks stay with the native runner by default. A crate with `[foreign]` can set `hosted = true` or request a hosted executable on x86-64 when it declares `[foreign.hosted]` inputs.

**Tested only.** `--hosted --tests` proves and runs its harness with the Rust alone, so its result is only `tested (mir2llvm)`. For a proved executable build, the installed runner proves the program first, and the Rust that drives the build stops if it would have to prove anything itself. For programs without foreign imports, `snek` then checks that the joined MIR of `main` matches the verdict's MIR before lowering. Rattle's proof ends at MIR. The lowering, LLVM code and [hosted runtime](../mir2llvm/tests/hosted/README.md) are tested only. Unsupported calls such as the lockdown of `native_relay` fail the build. Benchmarks use an unproved driver and compare against recorded interpreter answers.

## How fast a crate is

`just bench` runs each function that a crate's `snek.toml` has as `interpreted`, over the inputs that Git has for the interpreter, in Rattle's own x86-64 binary at `-O3`, or for a [hosted](#executable-backends) crate or `--hosted` in `mir2llvm`'s, which has a table of its own. It fails unless each gives the interpreter's answers. The cost is what the whole process runs for one pass over them, without what it runs for none. `--json` has the same numbers.

- **It counts instructions**, in Valgrind's Callgrind, as `swole sim` does. So a busy host gives the same numbers, and only what changed is counted again. `--wall` takes the CPU time of all threads on this host instead, for user and system together, the least of ten. The time by the clock is only beside it, since more threads shorten that and save nothing.
- **`--base COMMIT`** builds that commit's sources the same way, with the Rattle that it pins, and shows each change.
- **`--compare-rs`** needs native programs, so it refuses a hosted one. It also builds the same programs with `snek rs` and rustc, at `-O3` with fat LTO. It prints a table for each compiler, and one line with the geometric mean of what native costs over what LLVM costs. Without it, no Rust is made or compiled.

With `--compare-rs`, Rattle's compiler runs 0.77 times the instructions of LLVM, over 131 functions of 33 crates. **That isn't 0.77 times the CPU time.** By `--wall`, the six of `varint` and `slab` take the same CPU time, where they run 0.81 times the instructions. All of this was counted before [`mir2rs` told LLVM](https://github.com/kixel-ai/snek/pull/192) that a pointer in a field isn't null, and not again since. The functions are those that test a port, so some of their work is to read a script and hash what came of it, and no user waits for that. A speed is measured, and never proven.

Rattle's binary finds the end of its stack with a system call that Valgrind doesn't know how to answer. So what is counted is a copy that first [writes to its stack](../snek/src/bench.rs), which the run with no pass also does.

**`just rs-bench`** measures the Rust that `mir2rs` generates. Each crate's `[[rs.benches]]` pairs a translated benchmark with a Rust baseline. With `--base COMMIT` the report also includes the port measured with that commit's benchmarks. Both ratios appear in the table and in JSON as `port_over_original` and `port_over_base`. The `text_bytes` totals sum the generated library's compiled `.text` sections in the Cargo bench profile, excluding the driver, baseline, wrappers and code inlined only into callers. All of these measurements are **tested only**.

`just rs-bench --permanent --base main --max-regression 0` fails if any port runs more instructions than on main. It uses the self-contained bit loops, loudness, slab, wait and wire SIMD benchmarks. Once Cargo dependencies and the two commits' MIR are cached, this runs offline. Five uncached runs on x86-64 Linux with Valgrind 3.27.1 gave identical counts for all 25 ports, so the [nightly](../.github/workflows/x86-nightly.yml) allows no increase. The comparison with hand-written Rust and the sizes are informational. Use `--allow-new NAME` for each missing base benchmark or `--allow-regression NAME=PCT` for an intentional trade-off. Both accept `CRATE::BENCH` or an exact port name unique to the selection. The command requires Linux for `size -A`. Record the reason alongside any exception in the workflow.

`--wall` measures CPU time, including threaded benchmarks, and conflicts with the gate. `RUSTFLAGS` reaches both builds. For example, `RUSTFLAGS=--cfg=mir2rs_scalar` leaves out the vectors. To exercise the [negative control](../snek/tests/rs-bench.sh) after building `snek`, run `nix develop .#bench --command quest gate snek/tests/rs-bench.sh target/release/snek`. It doubles one measured call in a temporary checkout and checks the failing command's report.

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

`snek` finds the crates by these files, so a new one edits no shared list, except that one with an `[rs]`, a `[c]` or a `[js]` needs a table in [`coverage.toml`](../mir2llvm-tv/coverage.toml). A port also pins its commit in the [root's](../snek.toml), unless it is there already. The file has what the crate uses, and `[rs]` if Rust is made of its MIR: [what Rust can call, what Rattle's interpreter runs, and where that Rust is tested](../rattle/worker/snek.toml), whether its tests execute on 32-bit targets (`test-32bit = true`), and whether it [picks AVX2 as it runs](simd.md#avx2-and-fma-in-a-build-for-any-x86-64) (`avx2` and `avx2-roots`). An unknown key is an error, and so are proofs without the file. The root's pins Rattle, its standard library and each commit that we ported from. A crate sees only what it names and what those use in turn, so an edit to any other makes no proof of it stale. Of one that is a program too, it sees only the library: a file that `lib.rt` doesn't reach is that program's own. `snek` doesn't complain if a crate uses one that it only has through another.

**`[c]` is for a program of which `just c` makes [a library that C calls](../rattle/c_abi/README.md#a-library-that-c-calls)**, [such as `c_abi_models`](../rattle/c_abi_models/snek.toml). It has the functions that C can call, what a crate below declares, each with its name in C, the C files that are part of the library, the names that [only its host has](../rattle/cpython_bytes/README.md#cpythons-rules-as-types), the types that only C knows what is in, and optional `[c.python]`, `[c.node]`, or `jni = true` sections for CPython, Node-API, and JNI entry points. A program has only one of `[c]`, `[rs]` and `[foreign]`. Its MIR is kept, uploaded and fetched like that of `[rs]`.

**`[ffi]` and `generated`** configure [`snek ffi`](snek-ffi.md#language-bindings): `[ffi]` records refused exports (`refused`, `refused-by-python`), `parts` for types borrowing slices in private fields, `poll` pairs, `may-panic`, and opt-in async exports for C, C++, Python, Go, Swift, Kotlin and Node (`async-functions`); `generated = { from = "CRATE", lang = "c"|"python"|"node"|"kotlin" }` marks large glue crates whose `.rt` sources `snek` regenerates on demand into `.tmp/ffi-glue/`.

**`[rs.stand-ins]` names the Rust that runs [in the place of another crate](mir2rs.md#stand-ins)**, and `model-only = true` says that nothing may be made of a crate's own bodies. Each needs its contracts in a file, `stand-ins.axioms` for the first and `imports.axioms` for `[c.imports]`. Every `snek prove` compares these with what it proved, also without `--write` or `--check`, and fails if one is missing, differs or has no reason. What Rust does in the place of a crate is only tested, so `snek status` has the MIR as `proven` and its Rust as `conditional (stand-ins.axioms)`.

**`aliases` names the modules of another crate whose items a crate exports**, as `{ "slab_store::store" = "slab::store" }` in [`slab`](../rattle/slab/snek.toml) does. `snek js` and the Node package give each function and type below `slab_store::store` the name below `slab::store`, and any other its path in MIR. One that isn't a path, is below another, shares its target or is of a crate that this one doesn't use is an error, and so are two items that then have one name.

**`[js]` is for a crate that is only a test of [`mir2llvm`](mir2llvm.md#for-the-web)**, and [`collections`](../rattle/collections/snek.toml) is the one there is. It has no `[rs]`, `[c]` or `[foreign]` beside it. Its `exports` have a function each, with its name in JavaScript, and `calls` names the function that prints a line for each call in `mir/calls.txt`. The exports of any other crate are those of its `[rs]`.

**`[foreign]` is for a program that calls [foreign code](../rattle/native_ffi/README.md#foreign-calls)**, [such as `native_ffi`](../rattle/native_ffi/snek.toml). It names the script that links that code with what Rattle writes, all files that this comes from, the committed list of axioms, and the stack that the code gets. `just prove` stages the declared inputs in a private temporary directory and runs the linker offline there, then proves the program with the image and fails if the verdict took other axioms than the list has. Both are steps like any other, so they run only after an edit, and one of the code, the script, the list or a declaration makes the proof `stale`. The trusted link scripts also need the host toolchain on `PATH`. `snek_runner` uses a C compiler. A script that runs Cargo, such as `native_ffi`'s, has to name its `Cargo.toml` by its path, as after `--manifest-path`. The step first fetches what that workspace's lockfile has over the network, into a private Cargo home, and then runs the script offline. Without that path it fetches nothing. For a program without a `snek.toml`, there are `--foreign`, `--image` and `--axiom`.

**`[foreign.hosted]` supplies an optional hosted link for that program.** See [the runner](../rattle/snek_runner/snek.toml) and [the C and Cargo fixture](../snek/tests/hosted-foreign.sh). Adding the table leaves the native default on x86-64 intact. Select it with `snek prove --hosted --executable NAME` or top-level `hosted = true`. ARM64 selects it by default. The native-only options `--image` and `--foreign` conflict with `--hosted`.

- Map each reachable foreign path to its C symbol in `imports` and to its committed ABI in `signatures`, for example `"fn(u32) -> u32"`. Set `axioms` to the crate-relative list of imports and the reason for trusting each one.
- By default the executable starts at `main`. An optional `entry` names a different top-level function in the same crate, such as the runner’s `hosted` entry. This changes only the tested executable.
- List repository-relative C files in `c`, Cargo manifests in `drivers`, or both. Each driver needs a locked Cargo package with `crate-type = ["staticlib"]`. The native image's `sources` stay separate. Use ordinary files inside the checkout. Declared paths and local driver sources cannot be symlinks.
- Optional `libraries` accepts `-lNAME` or a pair such as `"-framework", "Security"`. Supported `flags` are `-pthread`, `-rdynamic`, `-Wl,--as-needed`, `-Wl,--no-as-needed`, `-Wl,--gc-sections` and `-Wl,-dead_strip`. The host linker must support the selected flags and libraries.

**Trust.** Requesting a hosted executable runs Clang and any declared Cargo builds on the host before cache lookup. Cargo runs with the caller's environment and may fetch dependencies and run build scripts and procedural macros. Use only trusted drivers and dependencies. The cache covers the binding, axiom bytes, compiled objects, static archives, Cargo's local package inputs and linker arguments. Proof-only requests and status do not build hosted drivers.

**Conditional MIR.** On x86-64 the native runner still checks the native image and its verdict axioms first. On ARM64 the installed runner checks the crate theorem and typing under its foreign contracts. A successful hosted link reports the verified imports and writes the checked list to `.tmp/proofs/NAME-unproved.axioms` beside `NAME-unproved`. The hosted executable, foreign code and lowering are tested only. They receive no whole-program proof facts. Explicit `--unproved` skips MIR proofs and still checks the bindings.

**Declaration limit.** `mirtext` currently omits `extern "C"` declarations from the package interface. For these imports `snek` compares the forwarding wrapper's MIR types with the committed signature and checks the symbol and justification in the axiom list. It cannot compare omitted source clauses or totality with that list. A contract-only edit can therefore go undetected by the hosted check. [Rattle issue 258](https://github.com/kixel-ai/rattle/issues/258) tracks the missing metadata.

**`[oracle]` says what a crate is a port of.** `files` has each file of the original that we ported, with the hash of its contents, under the commit that it is from. `just drift` asks GitHub for `main`, and fails if one of them changed or is gone, or if GitHub doesn't answer. [`harness`](../rattle/moq_wire/snek.toml) is the folder in `parity/` that calls both. `checkout` names the commit that it builds, and `ported` instead gets only the files that crates of ours port from those commits. `just parity` gets them into `.tmp`, checks the hash of each ported file, and runs the harness's `patch.sh`, for what no manifest can say, such as a module that makes something private public. Then both sides take `count` random inputs of each kind. `just record` has the original answer random inputs and those that we keep, and [picks the cases](testing.md#recorded-cases) from them. `answers` says which file has them, and stays as it was until all are there. What agrees is **tested**, and never proven.

**`[external.NAME]` in the root's `snek.toml` is for a crate of another repository**, so that a shared library has one owner and no copies. `deps` then takes its name like that of any crate:

```toml
[external.rbsp]
git = "https://github.com/moq-dev/kodecs"
rev = "b1bdd46b74bd151ac62ec91a73fdcd7dbb747470" # All 40 digits: no branch, tag or shorter hash.
path = "rattle/rbsp"
```

- **It brings what it uses**: the crates beside it in that commit, and those that the `[external]` of that commit's root pins. Two crates of one name are refused, unless both are the same folder of the same commit.
- **`~/.cache/snek/git/COMMIT` has all files of a commit**, read-only. Only what proves, prints, or builds a web package (`just prove`, `just mir`, `just status`, `snek js`) gets it. `just fetch` and a build of the Rust don't: they need the hash in `mir/rpkg.sha256`, and `just fetch` only checks that the MIR is of the pinned commits. `just fetch --sources` gets them too, for `mir2llvm`'s own web tests and examples, whose translator refuses some sources.
- **Each file is checked against the hash that the commit has for it whenever it is read**, and an edited one is refused. Rattle's sandbox has them as it has ours, by their contents, which are in the key of each step. `sources.sha256` lists them as `COMMIT:PATH`, which `git show` takes, with each `snek.toml` that decided what they use.
- **Proven or tested**: with the [pinned Rattle](../snek.toml) of this repository, each of these crates is proven here again, for 64 bits, and no verdict of its owner counts. What reads the pins and gets the commits is Rust, which is only **tested**, [without Rattle](../snek/src/external/test.rs) and [with it](../rattle/test_external.sh) by `just test-external`.

**`snek rs` is the Rust/LLVM backend for bootstrapping**, beside Rattle's own compiler, whose binaries `just prove --executable` makes. `snek rs emit` writes the Rust that a build makes, which only tests check. Both call the [`mir2rs`](../mir2rs/src/lib.rs) library, and nothing that proves does. So an edit to the translator makes tests run again, and never a proof. Another translator starts from [`rattle-ir`](../rattle-ir/src/lib.rs), the library that reads [a crate's package](#the-package-of-a-crate) for `mir2rs`: it gives the syntax, the types with nothing generic left, their layouts, and the types in each signature. It writes no code. `snek js` instead uses [LLVM 23 and Binaryen 133](#llvm-and-binaryen), and verifies the `.rt` source named by each proof, including a pinned external `COMMIT:path` source, before `mir2llvm` translates it to wasm32.

**[`rattle_lower::mono`](../rattle-lower/src/mono.rs) lowers a whole program once.** It fills in generic arguments, closes the tables of a `dyn`, and records the origin of each function. A frozen `LoweredUnit` holds this program, its [layouts](../rattle-lower/src/mono/table.rs), [what each function may do](../rattle-lower/src/mono/effects.rs) and [what the crate exports](../rattle-lower/src/export.rs). `mir2rs`, `mir2llvm` and `snek ffi` read these tables. Rust and the foreign bindings opt into the same [safe library checks](../rattle-lower/src/safe.rs). The two can still have different effects because native Rattle runs heap code for which Rust supplies a constant answer. Rattle proves only the input MIR with 64-bit `core` and `alloc`. The lowering and the generated bindings are **tested**.

## The package of a crate

What Rattle proved of a crate leaves the sandbox as one file of JSON, `<hash>.rpkg.zst`, with:

- `program`: its MIR, with each function and type in the order that `mirtext` reached them. Then the types of `interface` that no function reached, and all that they name: MIR has only an address for a `&T` that is never read. Nothing that only those lead to counts for `declared` or `needs_64bit`.
- `interface`: what each public item asks of a caller, with every type as the compiler resolved it, so nothing has to find what a name in the source stands for. It also has:
  - for each `From` and `TryFrom`, the exact MIR path of its method, and the error of a `TryFrom`. MIR has one type for all references, so only the path tells two conversions apart.
  - the compiler's names of the `Drop`, `Fn` and `FnMut` traits.
  - `declared`: the lines, without a body, of each public function of another crate that the program reaches. A Rust function can stand in for one. One that a macro makes isn't there.
  - whether a `Drop` is derived, and the source order of a `#[repr(C)]` struct's fields, private ones too, for `snek release` to compare.
  - whether a public type carries `#[non_exhaustive]`, which `mir2rs` preserves for Rust callers.
  - the declaration of each function that has clauses or is `#[total]`, without its body.
  - `variances`: for each lifetime of a type, whether a value may stand for one with a shorter lifetime, a longer one or neither. It is the compiler's own answer, but Rattle's logic lets nothing vary inside a function pointer. So a type that may reach one has only invariant lifetimes. MIR has a private `&'a T` as the same address as a function pointer, so that is invariant too until [the compiler tells them apart](https://github.com/kixel-ai/rattle/issues/149). A private `&'a [T]` is covariant.
  - `needs_64bit`: what depends on 64-bit pointers. Rattle folds most of it to numbers before MIR.
- `targets`: the `#![targets]` of each crate that is in it.
- `schema_version`: [`rattle-ir`](../rattle-ir/src/pkg.rs) reads version 3 and refuses any other, a field that it doesn't know and one that isn't there. Only release baselines may use versions 1 or 2 through read-only adapters. Those packages did not record `#[non_exhaustive]`, so release reports state that gains of the attribute are not compared.
- `metadata`, which may be left out: only for diagnostics. It is the one place whose keys a reader doesn't have to know, so nothing that a proof or a safe caller relies on may be there. `mirtext` doesn't write it yet.

The same crate always gives the same bytes. The hash is of the JSON and not of the compressed file, so another zstd changes nothing. `snek inspect mir spike` prints the MIR as text, of which [`shown.mir`](../rattle/spike/mir/shown.mir) has some. Rattle's own MIR is what is **proven**. `mirtext`, the package, its reader and that text are only **tested**: all that we translate from it answers as Rattle's interpreter does on the crate's inputs.

## A proven crate on crates.io

A crate of Rattle can be a package of Rust in the same folder: a `Cargo.toml` beside its `snek.toml`. Copy [`snek/tests/consumer`](../snek/tests/consumer), whose [`build.rs`](../snek/tests/consumer/build.rs) uses only `std` and needs no `[build-dependencies]`, and set the name. Have Git ignore `target/` and the Rust, with `**/src/generated/`, as `src/generated/` in the root's `.gitignore` would match only there. Its build script must declare `cargo::rustc-check-cfg=cfg(mir2rs_scalar)`, `cargo::rustc-check-cfg=cfg(mir2rs_test_sets)` and `cargo::rustc-check-cfg=cfg(mir2rs_wasm_simd128_lshr_ok)` before compiling generated Rust.

Keep the template’s `check_wasm()` call and [std-only probe](../mir2rs-rt/src/wasm.rs) in both checkout and packaged builds. Only wasm32 with `simd128` needs the probe. It asks Cargo’s rustc to compile a small offline library with the target’s `core` and inspects the assembly before enabling the cfg. If the probe fails or is missing, generated Rust refuses that target because LLVM 23 can [miscompile vectorized right shifts](https://github.com/kixel-ai/snek/issues/887). Drop `+simd128` or use a rustc that passes the probe. To protect published crates, sync `build.rs`, materialize again with the updated `snek` and publish a new version.

| Where | What `build.rs` does | What it needs |
|---|---|---|
| A Git checkout | runs `snek rs emit`, with `--size` at `opt-level` `s` or `z` | `snek` on `PATH`, and the MIR from `snek fetch` |
| A published package | takes `src/generated`, which it has, and fails if that isn't of the `mir/rpkg.sha256`, `mir/sources.sha256` and `snek.toml` beside it | nothing: no `snek`, no `mir2rs` and no network |
| A checkout with `src/generated` | requires `SNEK_ALLOW_MATERIALIZED=1`, then checks the same files and fails if the `snek` on `PATH` has another translator | a `snek` only for that last check |

**Rattle proved the MIR, for a 64-bit `core` and `alloc`.** `mir2rs`, `rustc` and the package are only **tested**, which the crate's docs and what is generated say too. Translation and materialization paths check the source ledger and refuse stale `.rt`, `specs/`, `lemmas/`, `proofs/`, dependency or active `[rattle]` pin inputs. `--allow-stale-mir` is available only for local debugging with `snek rs emit`, `snek c`, `snek js`, `snek ffi` or `snek test`. Materialization, package verification, FFI packing and `snek upload --check` always fail closed.

`snek rs emit` keeps the Rust in `~/.cache/snek/rs`, by the hash of the MIR, the crate's `snek.toml`, the translator, `--size` and each `--export`. So the same again needs no MIR, also after an edit of the rest of `snek`. `snek rs translator-digest` prints the hash of that translator, which is of the manifests and sources of `mir2rs`, `rattle-ir`, `rattle-lower` and, when present, `mir2rs-rt`. That may have a tenth of `--cache-gb`, and `snek cache prune` tidies it too. Cargo runs `build.rs` again once the `snek` that it found on `PATH` changes. With a `build.rs` from before it did that, or another `PATH`, run `cargo clean -p CRATE`.

A release takes three steps:

```bash
snek rs materialize CRATE     # writes src/generated
snek rs verify-package CRATE  # packs it, then checks and tests that offline, with no snek on PATH and an empty cache
cargo publish --allow-dirty   # or `release-plz release`, with `publish_allow_dirty = true`
```

- **Delete `src/generated` after a local try.** While it is there, a build takes it. A Git checkout must set `SNEK_ALLOW_MATERIALIZED=1` explicitly, and it fails once `mir/rpkg.sha256`, `mir/sources.sha256`, `snek.toml`, any generated-file checksum or the translator of the `snek` on `PATH` is another one.
- `--allow-stale-mir` is a local debugging opt-out for `snek rs emit`, `snek c`, `snek js`, `snek ffi` and `snek test`. With this flag, `snek test` builds the translated Rust in a private workspace, leaves proof files untouched and neither reuses nor records test passes. Ordinary Cargo builds always verify sources.
- **A published package never asks the `snek` on `PATH`**, as whoever builds it can't write its Rust again. Its `build.rs` knows it by the `Cargo.toml.orig` that Cargo adds, so `cargo publish` doesn't check the translator either: `verify-package` does.
- **The materialized-package test runs Clippy with warnings denied and checks the generated crate with `--cfg mir2rs_scalar` outside the workspace.** This catches generated-code lint, configuration and scalar-build regressions.
- **`verify-package` refuses** Rust that isn't of the committed MIR, a package that lacks the Rust or what was proven (`.rt`, `specs/`, `proofs/`, `mir/rpkg.sha256`, `mir/sources.sha256`), any other file of `mir/`, a changed generated-file checksum, and more than the 10 MiB that crates.io takes. `--offline` binds only Cargo: nothing stops a build script from using the network.
- **The published Rust is always the one for speed**, as a package can't have both. `opt-level = "s"` still works there, and gives a larger program than in a checkout.
- **release-plz** needs `materialize` only before `release-plz release`. `release-plz update` and `release-pr` copy the repository without what Git ignores, so to them each package differs from the published one. They then take only the commits since the release's tag, so keep `git_tag_enable` on. We read that in [its source](https://github.com/release-plz/release-plz/blob/d83d34eb6021baaffb11851f20b1a1ad244f39b6/crates/release_plz_core/src/command/update/updater.rs#L734), and didn't run it.
- **A new version makes no MIR stale.** Cargo metadata, licenses, Rust code and Rust test fixtures can share a crate with Rattle without changing [its MIR inputs](#what-makes-mir-stale).

[A test](../snek/tests/consumer.rs) does all but publish, with a package of each of these. In the checkout and in the package, it gives the answers of Rattle's interpreter on all recorded inputs:

| Package | `.crate` |
|---|---:|
| `kodecs_h265` | 321 KiB |
| `moq_auth` | 294 KiB |

## What makes MIR stale

`mir/sources.sha256` has the hashes of all that a program's MIR and answers come from, the same on every host. `just ci` and `snek fetch` refuse MIR whose sources changed.

Proof steps stage `.rt` files under `src/` and `.antt` files under `specs/`, `lemmas/` and `proofs/`, including subdirectories. The MIR ledger omits test-only proofs and files used only by a dependency's own program. For the program being translated it also hashes `stand-ins.axioms` and the file named by `[oracle].answers` outside `mir/`. The C binding checks `imports.axioms` separately.

The ledger also tracks the settings and tools that produce the MIR and answers.

| Line | What changes it |
|---|---|
| `snek.toml` | `commit` in `[rattle]`, the standard library below, and what the crates' own `snek.toml` say of `deps`, `model-only` and of what is translated, with each stand-in |
| `SNEK_PRINT_DIGEST`, `rattle/mirtext/` | what prints the MIR |
| `SNEK_INTERPRET_DIGEST`, `rattle/interpret/` | what runs the interpreter, only for a program with `interpreted`, `calls` or `shown` |

- **The standard library** is there by what defines it: `LIBRARY` in [`stdlib.rs`](../rattle-ir/src/stdlib.rs), and each function of [`steps.py`](../rattle/steps.py) that `make_stdlib` uses. A new crate or proof option there makes all MIR stale. Another tool in the script doesn't.
- **No bundle's hash is there.** A new host in `[rattle.hosts]`, or a new bundle of the same library, changes no `sources.sha256`. That host's own `compiler` and `stdlib` are in the key of each step, so it proves everything again, and `just ci` compares the MIR with Git.
- **Tested, not proven**: no proof covers that this list is whole. A bundle that is built from the same commit and definitions with another library in it stales no MIR in Git. Only a host that proves with it notices, if the MIR or an answer differs.

### After a rebase

An edit of a crate on two branches conflicts in `mir/sources.sha256` and `mir/rpkg.sha256` of each program that uses it. Don't choose between those by hand. With `-merge` in [`.gitattributes`](../.gitattributes), Git keeps one side's file whole, and elsewhere it leaves its markers. Both are found:

```bash
rattle/snek.sh list --stale # a name per line. It proves nothing
just mir --upload           # prove just those, write their mir/ again, and upload what the store lacks
```

Then `git add` the `mir/` files that it says it wrote or deleted, and nothing if it fails. It names no file that was already right, which Git may still have in conflict. So once `list --stale` prints nothing, also `git add` what `git diff --name-only --diff-filter=U -- 'rattle/**/mir/*.sha256'` still lists. Never stage all of `rattle/` here: that marks each other conflict below it as resolved, also one that nobody has looked at.

- **Stale** is a program whose `sources.sha256` isn't of these sources, or whose `rpkg.sha256` isn't of the files beside it. One without these two files, or with conflict markers in them, always counts. So does one with a `lines.sha256` that isn't of both. Few programs have that file, and none needs it. And so does one whose `mir/cases.txt` lacks an input or a Miri case of a function that the interpreter runs, as after `--bootstrap-cases`.
- **`snek prove --write --stale [--upload]`** is what `just mir` runs without a crate, as `--affected` without one means the same. Proofs in `~/.cache/snek` are reused, so a program that only had a conflict takes no step again. If nothing is stale, it proves and uploads nothing. Then `just upload` finishes an upload that stopped halfway. `snek prove --write` without either proves every crate.
- **Nobody writes over inputs.** `mir/cases.txt` has those that a person or an original gave, so the run fails before it proves or writes anything if that file has markers or lacks a case, or if Git's index still has it in conflict. Put in the inputs of both sides, `git add` it, and run this again.
- **What `snek ffi` writes** is stale if a crate that it is written from is. Otherwise it is written again from that crate's MIR to compare it. Without that MIR on this host, both commands fail and name the `snek fetch` that gets it.

Which programs it takes, and what it writes over, is **tested**. Rattle still **proves** the 64-bit MIR of each, which is `conditional` where it rests on [contracts of foreign code](#a-crates-snektoml), and `just ci` still compares all of them. Speeding up that proof is the longer-term way out: with it, harnesses that only we use need [no `mir/` in Git](../VISION.md).

## MIR for hosts without Rattle

Git has the SHA-256 hash of [each crate's package](#the-package-of-a-crate), and `~/.cache/snek/mir` has the package itself. [Beside it](../rattle/spike/mir/rpkg.sha256) are the hashes of the answers and the sources that came with that MIR, so files of two proofs, which a merge can leave side by side, are refused on every host and by every build. On x86-64 Linux, ARM64 Linux and ARM64 macOS, `just ci` proves what changed and fails if a hash or an answer differs from what Git has. `just mir` writes these files for [each program that is stale](#after-a-rebase), or for a named crate and the stale programs that use it, and `just upload` or `just mir --upload` uploads the package to `https://mir.moq.dev` (`SNEK_R2_ENDPOINT`, `SNEK_R2_BUCKET`, `SNEK_R2_ACCESS_KEY_ID`, and `SNEK_R2_SECRET_ACCESS_KEY`), where nothing is ever replaced. That is a normal part of a push, and as public as the branch: only a maintainer can delete it. `just ci` there also fails if the store lacks it. [The lines of a crate for a debugger](mir2llvm.md#lines-for-a-debugger) go the same way.

Any other host gets the MIR with `just fetch`, which `just ci` runs, and refuses bytes with another hash and sources that changed since. It can then test the Rust, but nothing is `proven` there. A plain `cargo build` never uses the network: without the MIR, it fails and names these commands. Comparing against a pre-cutover commit (`--base`) reuses the current checkout's `mir-url`, so packages older than the backfilled set must be cached locally.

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

**With `--rust`, it only strips the crate and leaves a Rust-shaped `.rt` source file.** The result still needs native-Rattle contracts and proofs. [moq-net's priority queue](../rattle/moq_priority/README.md#priority-queue) is one example, and [`thiserror`](../rattle/thiserror/src/lib.rt) supports the attributes of the crate of that name.

`just migrate` is adapted from [ts-rattle](https://github.com/pingdotgg/ts-rattle) ([MIT](../migrate/LICENSE)).

## In another repository

`snek` is one executable with all of our scripts and programs in it, so a repository needs only crates and a `snek.toml` at its root. `snek init [DIR]` starts one, with a small crate in `rattle/` that is ready to prove, the Git settings below, and `git init` where there is no repository yet. It replaces no file of a project.

```toml
repository = "moq-dev/kodecs"
mir-url = "https://mir.moq.dev" # public MIR and line maps
# crates = ["rattle/*"]          # repository-relative crate roots and patterns
# skipped = ["rattle/old"]       # repository-relative folders with proofs that `snek` leaves alone
```

- **Public downloads** use `curl` over HTTPS. `snek fetch`, `snek toolchain` and `snek upload --check` need no GitHub login. Each MIR and line map is named by its SHA-256 before compression. The stdlib pin hashes the compressed archive.
- **Publishing** checks public availability at `mir-url` with HEAD and creates missing keys in Cloudflare R2 using curl's `--aws-sigv4`. Set `SNEK_R2_ENDPOINT` to the HTTPS S3 endpoint, `SNEK_R2_BUCKET` to the bucket behind the public URL, and supply `SNEK_R2_ACCESS_KEY_ID` and `SNEK_R2_SECRET_ACCESS_KEY` only for writing.
- **The pinned Rattle** is the one of this `snek`, as `mirtext` compiles with no other. `snek toolchain` gets `stdlib-<sha256>.tar.zst` from the store of this `snek`, whatever the `mir-url` here, and checks each hash. It also works outside any repository. A `[rattle]` in that file takes its place, with a `[rattle.hosts]` entry for each host that proves, and has its bundles at its own `url` or else at the `mir-url` here. Each such entry has to have the `manifest` key, the hash of the library's files, which `snek toolchain` says when it is missing. Either way its commit is in each `sources.sha256`, so with a `snek` of another commit the MIR that Git has is of other sources, and `prove --check` and `fetch` say so.
- **`record`** comes with `snek`, for each crate that has it in its `deps`. So do `ffi_runtime` and the `ffi_free`, `ffi_parked` and `history` around it for `snek ffi`, with `cpython`, `cpython_glue`, `cpython_raw` and `cpython_values` for Python, `jni_raw` for Kotlin, and `napi_raw` and `napi_values` for Node, which go to `.tmp/snek/runtime`. A repository's own goes first, and so does an `[external.record]`. A crate that you pin by `[external]` and whose repository has no `record` shares yours, or else the one of `snek`. If its repository has one, and yours use that of `snek`, `snek` says what to pin. Those of `snek` for `snek ffi` refuse one of the others that isn't.
- **`snek ffi CRATE --lang c`** writes the C functions as Rattle to `rattle/CRATE_c`, as here. `snek prove --write CRATE_c` proves them, with the runtime, and `snek c CRATE_c` makes the library. That needs [LLVM's tools](#llvm-and-binaryen).
- **`snek ffi CRATE --lang python`** writes the extension as Rattle to `rattle/CRATE_py` and `rattle/CRATE_pyraw`, and the package to `.tmp/ffi/CRATE/python`. `snek prove --write CRATE_py` proves it, and `snek c CRATE_py --python abi3` makes the extension.
- **`snek ffi CRATE --lang kotlin`** writes the JNI crate to `rattle/CRATE_kt` and the wrappers to `.tmp/ffi/CRATE/kotlin`. Run `snek prove --write CRATE_kt` and `snek c CRATE_kt` to build the [direct JNI library](snek-ffi.md#kotlinjvm-and-android).
- **`mir/cases.txt`** has the inputs that the interpreter runs, with a line `FUNCTION INPUT` for each. `snek record` picks them only in this repository, so write them by hand: `snek prove --write` adds the answers. At least one line of each function has to end in ` miri`, [for Miri to run](testing.md#which-cases-miri-runs), or both `snek prove --write` and `snek prove --check` refuse it. See [bootstrapping local MIR](testing.md#recorded-cases) for a new program.
- **Git should ignore `.tmp/`**, where `snek` writes.
- **`rattle/** -text` in `.gitattributes`** keeps Git from changing line endings, as `snek` hashes the files as they are. `snek prove --write` requires this attribute on every host. Without it, `fetch` there takes all MIR for that of other sources.

| Where | How to get it | What it does |
| --- | --- | --- |
| x86-64 Linux | The flake, or a [release](https://github.com/kixel-ai/snek/releases) archive, `.deb` or `.rpm`, with a C compiler for runner setup | Proofs run directly without `bwrap` or Nix `rattle-root`. An [opted-in](#executable-backends) hosted executable needs [LLVM's tools](#llvm-and-binaryen), and `gcc` with the headers of the C library |
| ARM64 Linux | The flake, or a release archive, `.deb` or `.rpm` | The same proofs, with [other binaries](#the-arm64-bundle). Runner setup and hosted executables need [LLVM's tools](#llvm-and-binaryen), and `gcc` with the headers of the C library |
| ARM64 macOS | The flake or release archive | The same proofs, with [other binaries](#the-arm64-bundle). Runner setup and hosted executables need [LLVM's tools](#llvm-and-binaryen), and Apple's Command Line Tools (`xcode-select --install`) |
| Other hosts | The flake on Unix, or a release archive for x86-64 Windows | `fetch`, `rs`, `ffi`, `drift`, `status` and `lookup`. It refuses `prove` and `check` |

`snek toolchain --can-prove` exits with 0 where it proves, and needs no repository.

`nix profile add github:kixel-ai/snek` installs the flake's `snek` with LLVM 23 and Binaryen 133. The others don't bring them:

- **The Linux executable is static**, so the archive, `.deb` and `.rpm` need no glibc, and `fetch`, `rs` and `ffi` run on any distribution, Alpine included. The packages depend on `curl`, `git` and `ca-certificates`, and recommend `gcc`, which proofs link their runner with.
- **`snek c`, `snek js`, `snek ffi pack` and [hosted executables](#executable-backends)** also need LLVM 23, and those for the web Binaryen 133, which have a libc of their own to match. [What `PATH` lacks, `snek` gets](#llvm-and-binaryen) once a bundle is pinned. With musl or an older glibc than a bundle takes, use Nix or the LLVM 23 of the system.

Hosted builds on ARM64 Linux use `ld.lld --thinlto-jobs=<jobs>` for optimized
multi-CGU programs. Apple and Windows targets use LLVM 23's `llvm-lto2` with
parallel ThinLTO backend threads. The linker and LTO tool must come from the
same shell or bundle as `clang`, `opt`, `llvm-link` and `llc`. ThinLTO, linking and allocator selection are tested after Rattle has
proved the MIR. They do not extend the proof claim beyond that MIR.

What it bundles is an input of each step that sees it, so another `snek` proves a crate again only if that changed. [`standalone.sh`](../snek/tests/standalone.sh) tests all this in a new repository, and `just ci` runs it. [`release.yml`](../.github/workflows/release.yml) runs it with each archive on its own platform before it publishes any, but without the proofs, which take more memory than those hosts have. It also installs each `.deb` on Ubuntu and each `.rpm` on AlmaLinux 9. After that, [`apt-repo.yml`](../.github/workflows/apt-repo.yml) and [`rpm-repo.yml`](../.github/workflows/rpm-repo.yml) add the packages of the release to the signed repositories at `https://snek.kixel.me/apt` and `https://snek.kixel.me/rpm`, which [the Worker](../site/src/worker.ts) serves from R2, as it does `https://snek.kixel.me/mir`.

### LLVM and Binaryen

`snek c`, `snek js`, `snek ffi pack` and [hosted executables](#executable-backends) run LLVM 23 and Binaryen 133. All that these make is only **tested**: a proof ends at the MIR, and the hash of a bundle says only that it is the pinned one.

- **What is on `PATH` comes first.** If all programs that a command runs are there in these versions, `snek` uses them and downloads nothing. `nix develop` has them all.
- **Otherwise `snek` gets a bundle**, `tools-<sha256>.tar.zst`, checks its hash before it unpacks anything, and keeps it read-only in `~/.cache/snek/tools`. Then all of LLVM and Binaryen comes from there, and nothing from `PATH`. `snek cache prune` deletes one that no run used for `--cache-days`, but not the pinned one.
- **`snek toolchain --llvm`** gets it ahead of time, such as for an image, and `--all` gets Rattle too. With `SNEK_NO_DOWNLOAD=1`, `snek` uses only a bundle that is in the cache.
- **Pins** are `[tools.hosts.HOST]` with a `sha256`, for `x86_64-linux`, `aarch64-linux`, `aarch64-darwin` and `x86_64-windows`. A repository without any has those of its `snek`, as has whoever runs `snek toolchain --llvm` outside any, from the `mir-url` of that `snek` and never from its own. One that has its own serves them at its `mir-url`. `url` in `[tools]` names another base for either, and `url` beside a `sha256` for that host alone. No bundle is pinned yet, so for now `snek` says what `PATH` lacks.
- **Linux needs glibc** as of Debian 12, Ubuntu 22.04 or RHEL 9. That is 2.35, or RHEL's 2.34, which has the one later function that the tools call. They need no libstdc++. Alpine and older distributions need Nix or LLVM of their own.
- **For programs of the host**, a bundle has neither a C library nor an SDK. On Linux install `gcc` with `libc6-dev` or `glibc-devel`. On macOS, `snek` asks `xcrun` for the SDK unless `SDKROOT` is set. Libraries for other targets need none of that. It has no sanitizers either: `snek c --sanitize` for macOS needs a whole LLVM 23 on `PATH`.

[`bundle.py`](../snek/tools-bundle/bundle.py) makes a bundle on its own platform, and [`tools-bundle.yml`](../.github/workflows/tools-bundle.yml) all four. Windows gets LLVM's own release. The others are built from source for our targets alone: LLVM has no such release for macOS, and its Linux ones need a newer libstdc++ than RHEL 9 has. The script refuses a program that needs a library or a symbol that these distributions lack, and [`smoke.sh`](../snek/tools-bundle/smoke.sh) runs all 17 in each of them.

## The Rattle compiler

Upstream Rattle is frozen at `3237c149`. We maintain the compatible compiler and standard-library fork at [kixel-ai/rattle](https://github.com/kixel-ai/rattle), tracked in [m19](../quest/m19/README.md). Proofs here use the compiler and standard library pinned in [`snek.toml`](../snek.toml). The earlier performance experiment with 13 patches did not speed up proofs and was dropped.

## Releases of Cargo crates

`snek release` plans and bumps the versions of a Cargo workspace. Rattle proves only a crate's MIR. This planner, `cargo-semver-checks` and the packaging are **tested**, by [`snek-release`'s own suite](../snek-release/tests) against an index in a folder.

```sh
snek release plan                        # each crate's next version, why, and which can release together
snek release plan --changed origin/main  # only what this branch can move, for a gate on a pull request
snek release plan --package NAME         # the same for one crate
snek release plan --candidate REV        # as merging REV would leave it
snek release bump                        # edit the manifests and Cargo.lock, and package each crate against the others
snek release publish                     # publish the checked batch, then tag and release it
snek release publish --dry-run           # show the dependency order without side effects
```

A change is a `fix`, `additive` or `breaking`, by what `cargo-semver-checks`, rustdoc, the features and a `!` in a commit say. Cargo's rules turn that into a version: on `0.x` a break takes a minor and an addition a patch. `plan` exits with 1 if a crate is over its ceiling, and with 2 if it can't tell. `cargo-semver-checks` has to be on `PATH`, as it is in `nix develop`.

A Rattle-backed package is materialized first, which refuses stale MIR, so its generated Rust is compared as it ships. Another
translator that writes the same Rust is no change, as only the hashes in the comments above it differ. `--changed REV` also covers
the packages whose MIR comes from a Rattle crate that changed, by the `deps` of their `snek.toml`.

Such packages then get a fast input-side interface diff before rustdoc. It compares the package from the last
`<crate>-v<version>` tag, wherever the crate was then, and scopes gating findings to what `[rs].exports` reaches: the types of each
signature, the type that a method is of, and `From` and `TryFrom` with their errors. An export that only the manifest drops or refuses
is a break too, and so is a type that leaves `[rs].zeroed`, whose constructors go. One that joins it is additive. Changes outside those exports remain notes, as does what the diff can't see. A release from before a crate had
Rattle, or with an older package schema, is reported and the Rust-side check continues. A release whose manifest can't be read fails the plan.
Use `--all-checks` when a Rattle ceiling failure should still collect the Rust findings.

`bump` and `publish` only take a plan that is within its ceilings, for a `--unit` those of its own crates.
They materialize generated Rust in an isolated release operation and remove files
they created when the operation ends. `bump` stages packages in dependency order so a batch can
verify against sibling versions before any upload. `publish` runs `snek rs verify-package` on each Rattle-backed crate before its upload, uses `cargo publish --locked`, waits
for sparse-index visibility, pushes `<crate>-v<version>` tags only after visibility, and creates
the corresponding GitHub Releases. A prebuilt archive can be supplied with `--archive FILE
NAME@VERSION`, which has to say that it is of the release commit and have exactly the files that Cargo packages in a fresh checkout of it, generated Rust
and MIR hashes included. Re-running the command resumes indexed and tagged steps.

Rattle proves the MIR only. The release suite tests interface-record validation, baseline
interface gating, semver classification, standalone and nested materialization, packaging,
Rust-package offline verification, staged Rattle verification setup, and publish dry-run
planning against local fixtures. The staged Rattle test observes the isolated `CARGO_HOME` that
the verifier receives. Live registry, OIDC, and GitHub services are not part of the suite. They
are exercised only by the platform commands after the local checks pass.

All configuration is the `[release]` of the `snek.toml` at the repository's root, which then needs no `repository`. One in a crate's `snek.toml` is refused, and so is `[workspace.metadata.release]` in `Cargo.toml`.

```toml
[release]
groups = { moq = ["moq-lite", "moq-net"] }  # crates that share one MAJOR.MINOR
post-bump = ["just", "generate"]            # runs after `bump` edits the manifests
check = ["just", "ffi-diff"]                # prints more findings, as JSON

[release.policy]
default = "additive"  # the ceiling of each crate that no other line names
moq = "fix"           # of a group, or a crate

[release.crates.hardware]
release = false       # leave its first upload to a maintainer

[release.crates.codec]
features = [["default"], ["session"]]
```

`release = false` parks a Cargo package that can publish to crates.io. It stays out of plans, bumps, uploads, tag recovery and first-publish registration. Remove the setting to resume releases. Cargo still applies shared workspace versions and dependency requirements. A parked package cannot also have `publish = false` or appear in a group, policy, `--package` selection or explicit publish batch. A releasable member's path dependency on it must have a matching published version with the requested features. This includes build and versioned dev-dependencies. Leave the version off a dev-dependency to let Cargo strip it when packaging.

Each row in `features` selects a separate stable Rust API. The example checks Cargo defaults alone, then `session` with defaults disabled. Use `["default", "session"]` in one row to enable both or `[]` as a row for no features. Cargo follows the selected features' dependencies. Unselected features such as `fuzz` and `internals` need no semver guarantee. Without a matrix, the check covers all non-`_` features together. Unknown package or feature names, an empty matrix, duplicate rows and repeated names in a row are errors.

The planner labels findings by row and caches each published API separately. A new feature counts as an addition. If a row mixes new and existing features, the planner also compares the existing subset on both sides. When every row contains only new features, the plan notes that no published Rust API could be compared. Removing a feature selected at the release tag is breaking even if you also delete its row. These release checks are **tested** only.

The external `check` command must omit parked packages. If a shared version bump would force a dependency on a parked package beyond its published versions, the plan fails before any manifest edits.

`--max LEVEL` only lowers a ceiling. To raise one, edit the file, or pass `--no-check`, which ignores the policy but no `--max`.

`--changed REV` compares the working tree, or the merge of `--candidate`, with the merge base. It plans each releasable crate with a file there, all that depend on one, and all that share a version line with those. A change of the root `Cargo.toml`, `Cargo.lock`, the toolchain or `snek.toml` is one of every crate. The planner still validates dependencies on parked packages across the workspace. Other dependencies of a planned crate count as last published. If a planned one requires a version of another releasable member that isn't published yet, that one waits in `blocked`. So an earlier break in a dependency shows only in a plan without the flag.

What was published is kept in `~/.cache/snek/release`, which `snek cache prune` bounds by `--cache-days` and `--cache-gb`.

## The standard library at 32 bits

**The pinned `core` can't be proved for pointers of 32 bits,** so `mir2rs` keeps its overflow checks on wasm32 and armv7. [A concluded spike](https://github.com/kixel-ai/snek/blob/70d23f4322736171a484aa692c43f1f4241a4123/rattle/stdlib32/README.md) patched the compiler and found 31 functions of `core` and 14 of `std` that only hold at 64 bits, none of `alloc`, and that Rattle has no 32-bit host or build target. This was **tested**, and nothing repeats it.

- `snek inspect wide CRATE` lists the functions of a program that are proved only for 64 bits, from its MIR and [what the spike found of the library](../snek/src/wide_catalog.txt). A new Rattle needs that file made again, by the spike's own script.
- **A use of `usize::BITS` or `usize::to_le_bytes` is refused at 32 bits.** `core` fixes them at 64 bits and 8 bytes, so `mirtext` records each in [`needs_64bit`](#the-package-of-a-crate). `mir2llvm` then refuses wasm32, and what `mir2rs` writes fails to compile there. This is **tested**. It goes by names: a `size_of` of an alias, a generic type or a crate's own type isn't recorded, while a crate's own `to_be_bytes`, called by its path, is.
