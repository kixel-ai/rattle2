# Proving a crate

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
just status                        # what is proven, tested, only tried or stale, without running anything
just explain moq_wire              # why each step ran the last time, and which input had changed
just prune --dry-run               # say what is old in the cache of proofs, or delete it without --dry-run
just migrate path/to/rust path/to/new --off feature=lab --dep path/to/lib # each --dep is a crate of native Rattle that it uses
just migrate path/to/rust path/to/new --rust # keep it in Rattle's dialect of Rust, and prove only that it is memory-safe
```

A failed `just check` prints each open goal. The first few have what is known there and the lines that would answer them, cut short for a whole crate and in full with `--only`, and the log that it names has the rest. A prefix that no function has gets those that someone may have meant, from the crate's compiled bodies.

`just lookup` reads the libraries that proofs get, without AnTT. It prints an import only for what a proof can name, so through modules that are all `pub`, and names the sections whose parameters a lemma takes first. `just test-prove` has AnTT take each import that it can print.

A program's proven MIR goes to `.tmp/proofs/NAME.mir`. `proven` is only ever Rattle's verdict on its own MIR: a trial says `trial`, Rattle's own binary passing its tests says `tested`, and what an edit made old says `stale`. What rests on contracts of [foreign code](../rattle/native_ffi/README.md#foreign-calls) says `conditional`, with the names of a program's axioms or of the crates that declare a library's, and never `proven`.

**A step runs once for all checkouts.** `~/.cache/snek` has what each step wrote, by the hash of all that it could read: the compiler, the standard library, the tools in the sandbox, the command and each input. So a comment proves only its own crate again, and a second checkout proves nothing. Only `snek` writes there, never a sandbox, and each run checks each file against its hash, once, before its first use. Steps start once the contracts below them are there, without waiting for proofs, but nothing is proven until all below it is.

**Runs share what they unpack.** The first run that needs a compressed file unpacks it to `~/.cache/snek/unpacked`, read-only, and each run links that copy into a folder of its own and then checks the linked file's hash. MIR that a run would write again byte for byte to `.tmp/proofs` stays the same file. Medians of three runs on a busy host, of `snek` as it was and as it is:

| | Bytes written | CPU time |
|---|---|---|
| `snek prove --check` of 52 programs, nothing changed | 1,265 MB to 25 MB | 12.5 s to 11.6 s |
| The same in two checkouts at once, together | 2,531 MB to 51 MB | 19.2 s to 17.5 s |
| `just prove slab` after an edit of it | 39 MB to 14 MB | no gain: 30 s, nearly all of it Rattle's |

What is left are the sources that a run reads, and its notes for `just status`. The very first run also writes the copies.

- **Ruled out, and tested**: a copy with another byte, or one that was cut off, by a crash for example, is never used. It is made again, or its step runs again if the compressed file is damaged too. A copy that someone deletes or replaces after a run's check changes nothing for that run, whose link is to the file that it checked.
- **Trusted**: that nobody writes into that file itself after the check. It is read-only, and no sandbox can write to it, but you can, and so can all that runs as you. That was so before too, but now all runs that go on share the file.

**The cache stays small.** A run that added to it deletes, at its end, what no run used for 30 days, and then, while more than 20 GB are left, first unpacked copies and then steps, from what was used longest ago. `SNEK_CACHE_DAYS` and `SNEK_CACHE_GB` change that, or `--cache-days` and `--cache-gb`. A day of heavy work adds about 1 GB, and copies of what later runs use of that, which are about 5 times as large. All that our tree needs today is 0.6 GB of copies, beside 3.7 GB of compressed files from some days of work. A run pins what it looks up or makes until it ends, however it does, so another run never deletes that, and the cache can be larger until then. What was deleted is only a miss: its step runs again. We **tested** this with runs and deletions side by side, and with a run that is killed.

| `moq_wire` and the 6 crates below it, on NixOS with 64 cores, busy with other work | |
|---|---|
| Our first driver, with nothing proven yet | 67 s |
| `snek`, with nothing proven yet | 28 s |
| Nothing changed, here or in a second checkout | 0.5 to 0.8 s |
| A trial of `moq_ietf`, the first and the second time | 17 s, 5 s |

These are single runs. The MIR had the same bytes each time.

`just toolchain` takes about 26 seconds, and then 4 GB of disk.

**What you trust.** Besides what Rattle trusts, a verdict from `just prove` trusts our scripts, in place of Bazel, and the machine that proved the standard library. That is [pinned by its hash](../snek.toml), and `just stdlib` builds it again from source: Ubuntu and NixOS gave the same bytes. AnTT has accepted false statements from a stale cache, so every step of a proof starts without one. Only a trial keeps it, where no proof looks. You also trust whoever can write to your `~/.cache/snek`: a hash finds damage, not a lie. What `snek` decides, such as when to say `proven`, is [code without any I/O](../snek/src/lib.rs), which we **tested** and didn't prove, though [a copy of its ledger in Rattle](../rattle/snek_ledger/README.md#the-ledger-in-rattle) is, with [a check of its plans](../rattle/snek_plan/README.md#the-plan-in-rattle), [what it says of a crate](../rattle/snek_standing/README.md#the-standing-in-rattle) and [its schedule](../rattle/snek_schedule/README.md#the-schedule-in-rattle): its [tests](../snek/src/session/test.rs) let steps finish in any order, fail or lose their entry, and compare it with the plain rule. [Others](../rattle/test.sh) run Rattle, and check that a false contract, a failed theorem below a finished crate and a damaged cache each leave nothing proven.

## How fast a crate is

`just bench` runs each function that a crate's `snek.toml` has as `interpreted`, over the inputs that Git has for the interpreter, in Rattle's own x86-64 binary at `-O3`. It fails unless each gives the interpreter's answers. The cost is what the whole process runs for one pass over them, without what it runs for none. `--json` has the same numbers.

- **It counts instructions**, in Valgrind's Callgrind, as `swole sim` does. So a busy host gives the same numbers, and only what changed is counted again. `--wall` takes the CPU time of all threads on this host instead, for user and system together, the least of ten. The time by the clock is only beside it, since more threads shorten that and save nothing.
- **`--base COMMIT`** builds that commit's sources the same way, with the Rattle that it pins, and shows each change.
- **`--compare-rs`** also builds the same programs with `snek rs` and rustc, at `-O3` with fat LTO. It prints a table for each compiler, and one line with the geometric mean of what native costs over what LLVM costs. Without it, no Rust is made or compiled.

With `--compare-rs`, Rattle's compiler runs 0.77 times the instructions of LLVM, over 131 functions of 33 crates. **That isn't 0.77 times the CPU time.** By `--wall`, the six of `varint` and `slab` take the same CPU time, where they run 0.81 times the instructions. All of this was counted before [`mir2rs` told LLVM](https://github.com/kixel-ai/rattle2/pull/192) that a pointer in a field isn't null, and not again since. The functions are those that test a port, so some of their work is to read a script and hash what came of it, and no user waits for that. A speed is measured, and never proven.

Rattle's binary finds the end of its stack with a system call that Valgrind doesn't know how to answer. So what is counted is a copy that first [writes to its stack](../snek/src/bench.rs), which the run with no pass also does.

**`just rs-bench`** asks something else: what a port's Rust costs through LLVM, beside what it was ported from. `swole` counts both on the same recorded scripts, and `[[rs.benches]]` in the crate's `snek.toml` names the benchmarks. With `--base COMMIT`, the other side is the port of that commit, by its own benchmarks. What it counted of a commit, it never builds again. `--wall` takes CPU time, also of those that run threads. `RUSTFLAGS` reaches both sides, so `RUSTFLAGS=--cfg=mir2rs_scalar` leaves out the vectors. What is fast here needn't be in Rattle's own binary, nor the other way round.

**`just rs-inspect`** says where those instructions go. It is `swole inspect`, with the line of Rattle beside each line of generated Rust, as in `slab/mir.rs:2940 ← rattle/slab/src/store.rt:285`. With `--base COMMIT` it shows what changed since then. That works for benchmarks of ours alone, since `swole` can't build an original into its own checkout of the base. Nothing is guessed. `mir2rs` writes `mir.map` beside `mir.rs`, which says which statement of MIR each line is from. Rattle keeps no lines in its MIR, so [`rattle/lines`](../rattle/lines/make.py) compiles the program again, with a compiler that writes a mark before each statement. A function has lines only if its MIR without the marks is exactly what was proven. That was so for all functions of all 32 programs. The rest says `no line of Rattle`, and names its function: the head and the end of a function, or what was made for a `#[derive]`. The marked program is only ever read, and nothing here is proven.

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

`snek` finds the crates by these files, so a new one edits no shared list. A port also pins its commit in the [root's](../snek.toml), unless it is there already. The file has what the crate uses, and `[rs]` if Rust is made of its MIR: [what Rust can call, what Rattle's interpreter runs, and where that Rust is tested](../rattle/worker/snek.toml), and whether it [picks AVX2 as it runs](simd.md#avx2-and-fma-in-a-build-for-any-x86-64). An unknown key is an error, and so are proofs without the file. The root's pins Rattle, its standard library and each commit that we ported from. A crate sees only what it names and what those use in turn, so an edit to any other makes no proof of it stale. Of one that is a program too, it sees only the library: a file that `lib.rt` doesn't reach is that program's own. `snek` doesn't complain if a crate uses one that it only has through another.

**`[c]` is for a program of which `just c` makes [a library that C calls](../rattle/c_abi/README.md#a-library-that-c-calls)**, [such as `c_abi_models`](../rattle/c_abi_models/snek.toml). It has the functions that C can call, what a crate below declares, each with its name in C, the C files that are part of the library, the names that [only its host has](../rattle/cpython_bytes/README.md#cpythons-rules-as-types), and the types that only C knows what is in. A program has only one of `[c]`, `[rs]` and `[foreign]`. Its MIR is kept, uploaded and fetched like that of `[rs]`.

**`[js]` is for a crate of which `just js` makes [TypeScript](mir2js.md#straight-to-typescript)**. It exports what `[rs]` does but for what `refused` lists. Only [the shared `js_std`](../rattle/js_std/snek.toml) and [`collections`](../rattle/collections/snek.toml), a test, have `[js]` without `[rs]`. Its `exports` have a function each, with its name in JavaScript, and `[js.vec]` has the generic functions of a `Vec` and the elements to translate them for.

**`[foreign]` is for a program that calls [foreign code](../rattle/native_ffi/README.md#foreign-calls)**, [such as `native_ffi`](../rattle/native_ffi/snek.toml). It names the script that links that code with what Rattle writes, all files that this comes from, the committed list of axioms, and the stack that the code gets. `just prove` then links the image, proves the program with it, and fails if the verdict took other axioms than the list has. Both are steps like any other, so they run only after an edit, and one of the code, the script, the list or a declaration makes the proof `stale`. That script runs outside of `snek`'s sandbox, so it could read a file that `[foreign]` doesn't name, and nobody would notice an edit of that one. For a program without a `snek.toml`, there are `--foreign`, `--image` and `--axiom`.

**`[oracle]` says what a crate is a port of.** `files` has each file of the original that we ported, with the hash of its contents, under the commit that it is from. `just drift` asks GitHub for `main`, and fails if one of them changed or is gone, or if GitHub doesn't answer. [`harness`](../rattle/moq_wire/snek.toml) is the folder in `parity/` that calls both. `checkout` names the commit that it builds, and `ported` instead gets only the files that crates of ours port from those commits. `just parity` gets them into `.tmp`, checks the hash of each ported file, and runs the harness's `patch.sh`, for what no manifest can say, such as a module that makes something private public. Then both sides take `count` random inputs of each kind. `just record` has the original answer the recorded inputs, and writes `answers` only once it has all of them. What agrees is **tested**, and never proven.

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

**[`rattle_ir::mono`](../rattle-ir/src/mono.rs) lowers a whole program once, and `mir2llvm` and `mir2js` write what it has.** It fills in every generic argument, finds which functions each table of a `dyn` leads to, and says where each function comes from: its MIR, the target's heap, the backend's runtime, C or a stand-in. Beside that are [what each function may do](../rattle-ir/src/mono/effects.rs), such as wait, allocate or loop, and [what the crate exports](../rattle-ir/src/export.rs). `snek ffi` and `snek inspect wide` read the first of those. Only a backend whose callers prove nothing asks which exports are safe for them: `mir2js` does, and `mir2llvm` doesn't. `mir2rs` still has all of this on its own. Rattle proves only the MIR that this starts from, and the lowering is **tested**.

## The package of a crate

What Rattle proved of a crate leaves the sandbox as one file of JSON, `<hash>.rpkg.zst`, with:

- `program`: its MIR, with each function and type in the order that `mirtext` reached them.
- `interface`: what each public item asks of a caller, with every type as the compiler resolved it, so nothing has to find what a name in the source stands for.
- `targets`: the `#![targets]` of each crate that is in it.
- `schema_version`: [`rattle-ir`](../rattle-ir/src/pkg.rs) reads one version, and refuses any other, a field that it doesn't know and one that isn't there.

The same crate always gives the same bytes. The hash is of the JSON and not of the compressed file, so another zstd changes nothing. `snek inspect mir spike` prints the MIR as text, which [`mir2wasm`](../rattle/mir2wasm/README.md#straight-to-webassembly) reads and [`shown.mir`](../rattle/spike/mir/shown.mir) has some of. Rattle's own MIR is what is **proven**. `mirtext`, the package, its reader and that text are only **tested**: all that we translate from it answers as Rattle's interpreter does on the crate's inputs.

## MIR for hosts without Rattle

Git has the SHA-256 hash of [each crate's package](#the-package-of-a-crate), and `~/.cache/snek/mir` has the package itself. [Beside it](../rattle/spike/mir/rpkg.sha256) are the hashes of the answers and the sources that came with that MIR, so files of two proofs, which a merge can leave side by side, are refused on every host and by every build. On x86-64 Linux, `just ci` proves what changed and fails if a hash or an answer differs from what Git has. `just mir` writes these files, for a named crate also those of each program that uses it and has the MIR of other sources, and `just upload` or `just mir --upload` uploads the package to [a release](https://github.com/kixel-ai/rattle2/releases) of this repository, where nothing is ever replaced. That is a normal part of a push, and as public as the branch: only a maintainer can delete it. `just ci` there also fails if no release has it. [The lines of a crate for a debugger](mir2llvm.md#lines-for-a-debugger) go the same way.

Any other host gets the MIR with `just fetch`, which `just ci` runs, and refuses bytes with another hash and sources that changed since. It can then test the Rust, but nothing is `proven` there. A plain `cargo build` never uses the network: without the MIR, it fails and names these commands.

**It is quick enough to run before every push.** What `snek prove --check` of 30 programs costs, in seconds of CPU time, once each on an x86-64 host with other work:

| What changed | CPU time | Steps that ran, of 669 |
|---|---:|---:|
| nothing | 9 s | 0 |
| a comment in `kio` | 17 s | 12 |
| a comment at the top of two files of `moq_wire` | 54 s | 5 |
| one line of `moq_wire` | 198 s | 3 |

With an empty cache, all 415 steps of 27 programs once took 4 min 21 s on `azure-x64`, with 64 cores and a load of 100 to 160 from other work.

The interpreter costs the most, so each function that it runs is a step of its own, which sees only [the MIR that the function reaches](../rattle/interpret.sh). It answers again only when that, its inputs or the interpreter changes.

`just migrate` does the mechanical part of turning Rust into native Rattle. It resolves each `cfg`, drops tests, lints, debug assertions and `?Sized`, derives `Drop`, and then follows Rattle's errors to add `Drop` bounds and to write out what a lossy `as` does. A bound goes to a type parameter, its associated type or an `impl Trait`, and only where one place can be meant. The rest it leaves to you, and names, with each file that only tests used. Those tests still check the original Rust, not what it writes. For a stack of crates, migrate the lowest first, and pass those that a crate uses with `--dep`, in that order. [Its test](../rattle/test_migrate.sh) does so with two small ones. Nothing it writes is proven until `just prove` passes. We compare its integer casts with Rust's, but not those from or to floats. 

**With `--rust`, it only strips the crate, and keeps the rest in Rattle's dialect of Rust.** That is [the way to start a port](../rattle/GUIDE.md#port-in-the-dialect-of-rust-first): most files are proven memory-safe as they are, and may still panic. [moq-net's priority queue](../rattle/moq_priority/README.md#priority-queue) started that way, and now never panics. [`thiserror`](../rattle/thiserror/src/lib.rt) takes the attributes of the crate of that name, and [its tests](../rattle/thiserror/src/test.rt) are what that shows.

`just migrate` is adapted from [ts-rattle](https://github.com/pingdotgg/ts-rattle) ([MIT](../migrate/LICENSE)).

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
