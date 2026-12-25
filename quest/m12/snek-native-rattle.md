# [M] Move snek's core to a native Rattle binary

## Goal

The part of `snek` that decides what is `proven` is itself proven: no `trial` or `stale` entry is ever reported as `proven`. It runs as Rattle's own x86-64 binary and gives the same answers as the Rust one.

## Plan

- **Done:** the whole sans-IO core, in Rattle: [the keys](/rattle/snek_key), [the ledger](/README.md#the-ledger-in-rattle), [the check of a plan](/README.md#the-plan-in-rattle), [what is known of a crate](/README.md#the-standing-in-rattle), with the check of `conditional` plans and the records of earlier runs, [the schedule](/README.md#the-schedule-in-rattle), [the parser of goals](/README.md#the-goals-in-rattle), [the manifest](/README.md#the-manifest-in-rattle) and [what makes the plan](/README.md#what-makes-the-plan-in-rattle). The Rust still decides everything.
- **What is left:** what the shell reads before a plan, the shell, and the switch of the default. The first needs no I/O and no decision, so start there.
- **What the shell reads before a plan** is still only in Rust. Write it as functions of what was read, in a crate of its own, and compare each with the Rust:
  - `modules::of_program`: which files only a program has. It takes the text of each file under `src/` and needs both `lib.rt` and `main.rt`. It cuts each line at `//`, collects the word after each `mod`, and takes a file as reached if its module is among those or if some text has its file name. `snek_plan` trusts this for `proven`, so prove at least that a file which the library names is never left out.
  - `repo::declares_foreign`: whether a text has an `extern` that doesn't go on as a word and isn't followed by `"Rattle"`. It decides whether a library can be `proven`, so prove what a text without one looks like. The Rust knows Unicode's letters and spaces after `extern`. If the Rattle takes any byte above 127 there as foreign, it errs on the safe side, and the Rust can do the same.
  - `main::without_images`: the programs that call foreign code and have no `[foreign]` are left out, with a note.
  - `settings()` and the text of a program's `sources.sha256` (`Sources::of` in `repo.rs`): lines of `digest  path` in a fixed order, with a list of names that don't count. `mir/` keeps both and `snek` compares them, so they have to be the same byte for byte.
  - `Repo::foreign`: the sources of an image, from the files that Git lists below each path of `[foreign]`, and which of those paths have none.
  - all of `snek bench`, with the steps `Count` and `Time`. This can stay in Rust.
- **The shell makes a plan with `snek_maker`:** `front::asked` says which folders to read for a crate and what is kept of it, `front::fill` gives each what it can use, and `Plan::add` adds the steps. A plan that was refused is no use any more. `Refused::Broken` is a bug in `snek`, so exit with 2. It also has to look for a claim of each crate that was asked for: `claimed` proves that a plan has one, and nothing makes the shell look.
- **The shell reads a report with `snek_goals::goals::parse`** and has to show each line that is `Unknown` and each error that is marked as lacking goals, as `snek/src/report.rs` does. It never takes either for closed. A goal's facts are those that `uses` allows, each with the `More` lines below it. Their search is quadratic in the facts of one error, so if a report ever has tens of thousands, find each one's end once from a map of the names.
- **The manifest needs every `snek.toml`** below `rattle/`, sorted by folder, or an entry that the shell forgets is one that nobody refuses. `Checked` has only what the plan needs: the wrappers, `targets`, `avx2`, the benchmarks, `opaque`, `host` and `imports` are checked and then dropped, as `snek rs`, `test`, `bench` and the harnesses stay in Rust.
- **What grows with the square:** each crate that a file names is looked for among all, and each step among all before it. For 197 crates that was 68 ms in all. A map would do if there are ever so many.
- **Plant each mistake in the code and in its specification alike.** A specification that is a program again proves cheaply and says little by itself, so its meaning is in theorems against forms that are written without it, as in [`Printed.antt`](/rattle/snek_goals/specs/Printed.antt).
- **The shell drives `snek_schedule::Schedule`** and settles from its `ledger`. It has to carry out each order and answer it once: an answer that wasn't asked for changes nothing and comes back as `None`, which is a bug in the shell. `Schedule::new` gives `None` for a plan whose steps aren't in order, and that is one in what made the plan. Why an entry was damaged or a step broke stays with the shell, which gives the first to `records::record`.
- **A contract about what a function returns has to say how that follows from what it was given.** The theorems about a run of the schedule all held for one that called a refused step `Passed`, that found what the cache doesn't have, that refused every answer, or that took another plan than it was given. Ask of each contract what a useless or lying function could still do under it. Only planted mistakes and a review showed these.
- **The shell asks `snek_standing`** what a crate is, by `settle` for this run or `with_record` for `status`, and never the ledger's or `snek_plan`'s own `settle`. `Wrong` is a plan that the check refuses. That is a bug in `snek`: exit with 2, and never record it. It makes the `Subject` from the crates as read, their files sorted by the parts of their paths, and the `Role` from the mode that was asked for, never from the plan or its claim. Otherwise a wrong plan could pass a program off as a library.
- **Still only in Rust of the records** are their file format (JSON) and all that `status` and `explain` print (`report.rs`). A record that can't be read is none, as in Rust, and `snek_standing` proves that a wrong one can't make a crate `proven`.
- **The shell runs outside of the sandbox,** and starts it for each step, as the Rust `snek` does today: `sandbox.sh --sealed ROOT --ro-bind FILE PATH ... step.sh`, which ends in `bwrap` with no network, an empty home and only the step's own files. Outputs come back through a pipe, and `snek` writes them to the store.
  - Decided 2026-12-25 by the maintainer: ✅ outside, since [the pinned Rattle is trusted](/AGENTS.md) (rejected: a native binary in the sandbox that only decides, beside a small Rust program outside, which would keep Rust in `snek` for good and need a protocol; the same code through `mir2rs`, which keeps Rust in the middle).
  - `status` of every crate takes 20 s and 25 s of CPU time now, and of six crates 0.34 s and 0.58 s. Of the 20 s, 37% is hashing and 21% is unpacking what the cache has, so the shell needs both fast, in Rattle.
- **Starting processes:** `std::os::linux` has `pidfd_open` and no `fork`, `clone`, `execve` or `waitid`. So use about 40 lines of C around `posix_spawn` and `waitpid`, which take the arguments as one buffer. Its contract is an axiom, and the verdict then covers the MIR and not the executable. Keep it in the shell and not in the core, and delete it once Rattle has `std::process`. A child inherits ignored signals, so reset them.
- **Coexistence with Rust subcommands:** `mir2rs`, `snek rs`, `snek test`, `snek bench`, `snek ffi`, `snek js`, and hosts without Rattle stay in Rust. The native Rattle binary owns the proof-core decisions (`prove`, `check`, `status`, `explain` on x86-64 Linux), invoked directly or dispatched by the Rust `snek` CLI so one command still serves every subcommand.
- Compare every answer of both versions on the same recorded and random runs, and plant mistakes in each part, as the tests of [the ledger](/parity/tests/ledger/main.rs), [the plan](/parity/tests/plan/main.rs), [what is known of a crate](/parity/tests/standing/main.rs), [the schedule](/parity/tests/schedule/main.rs), [the goals](/parity/tests/goals/main.rs), [the manifest](/parity/tests/manifest/main.rs) and [what makes the plan](/parity/tests/maker/main.rs) do. Try every name that a specification has beside the Rust, as that of the manifest does: random files never had a key that only one of both knows. They compare what `snek rs` makes of the Rattle, and Rattle's own binary is still to be compared. Switch the default on x86-64 Linux only once they agree on everything and the native one is no slower for an unchanged run.
- Decided 2026-12-25: ✅ upgrade `rattle/snek_*` off quadratic/cubic scans (`snek_schedule`, `snek_maker`, `snek_manifest`, `snek_plan`, `snek_ledger`) before switching the default binary so native `snek` scales cleanly to 500+ crates (rejected: switching the default first with `O(S^2)`/`O(C^3)` loops intact).

## Required

- [Eliminate quadratic and cubic loops in proven rattle/snek_* crates](/quest/m12/snek-rattle-scale.md) - removes `O(S^2)`/`O(C^3)` bottlenecks before switching the default binary

## Related

- [Sub-second snek status, O(V+E) Rust scheduler, and multi-crate check](/quest/m9/snek-scale-status.md) - fast metadata `status` and `O(V + E)` Rust baseline
- [Direct bwrap sandbox launcher, decoupled cache key, and weighted parallelism](/quest/m9/snek-direct-bwrap.md) - direct `bwrap` launcher model that the native shell mirrors
- [Foreign calls](/README.md#foreign-calls) - how a verdict with foreign code is built and audited

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
