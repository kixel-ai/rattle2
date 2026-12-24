# [M] Move snek's core to a native Rattle binary

## Goal

The part of `snek` that decides what is `proven` is itself proven: no `trial` or `stale` entry is ever reported as `proven`. It runs as Rattle's own x86-64 binary and gives the same answers as the Rust one.

## Plan

- **Done:** [the keys](/rattle/snek_key), [the ledger](/rattle/snek_ledger) with [what `proven` says](/README.md#the-ledger-in-rattle), and [the check](/README.md#the-plan-in-rattle) that the plan of a `proven` claim names every step and every file that each reads, and [the schedule](/README.md#the-schedule-in-rattle), which starts each step at most once, only after all below it, always ends, and reports what a failed one blocks, and [the parser of goals](/README.md#the-goals-in-rattle), which loses no line and overlooks no goal. The Rust still decides everything.
- **Port the rest of the sans-IO core**, in PRs of their own and crates near 1,000 lines: the manifest and what makes the plan (`plan.rs`). Its modules import no file system, process or clock, so the shell around them can change by itself.
- **The shell reads a report with `snek_goals::goals::parse`** and has to show each line that is `Unknown` and each error that is marked as lacking goals, as `snek/src/report.rs` does. It never takes either for closed. A goal's facts are those that `uses` allows, each with the `More` lines below it. Their search is quadratic in the facts of one error, so if a report ever has tens of thousands, find each one's end once from a map of the names.
- **A specification that is a program again proves little by itself, but it proves cheaply.** With each function's contract as an `abbrev` that computes the same, `auto` closed all but 12 goals of the parser. What it means is then in theorems about the specification, against forms that are written without it, as in [`Printed.antt`](/rattle/snek_goals/specs/Printed.antt). So plant each mistake in the code and in its specification alike, and see that a theorem refuses it: one of them only repeated the specification's own word for what ends a fact.
- **The shell drives `snek_schedule::Schedule`** and settles from its `ledger`. It has to carry out each order and answer it once: an answer that wasn't asked for changes nothing and comes back as `None`, which is a bug in the shell. `Schedule::new` gives `None` for a plan whose steps aren't in order, and that is one in what made the plan. Why an entry was damaged or a step broke stays with the shell, as the schedule only has that it did.
- **A contract about what a function returns has to say how that follows from what it was given.** The theorems about a run of the schedule all held for one that called a refused step `Passed`, that found what the cache doesn't have, that refused every answer, or that took another plan than it was given. Ask of each contract what a useless or lying function could still do under it. Only planted mistakes and a review showed these.
- **What makes the plan needs no contract**, since `snek_plan::covers::settle` checks what it made. It can use the steps in `rattle/snek_plan/src/steps.rt`, and has to make all other modes too. A plan that the check refuses comes back as `Failed` with no step and none blocked. That is a bug in `snek`: exit with 2, never record it as `failed`, and never let `status` make it `unknown`, as the Rust `ledger::standing` would.
- **The binary has to settle with `snek_plan`**, and not with the ledger's own `settle`, or a stale plan could still say `proven`. It makes the `Subject` from the crates as read, their files sorted by the parts of their paths, and from the mode that was asked for, never from the plan or its claim. Otherwise a wrong plan could pass a program off as a library. The test in `parity` takes the role from the claim, which is no pattern to copy.
- **A `conditional` claim** still trusts its plan. `snek_plan` has no steps of foreign code yet, such as those of `rattle/native_ffi`. This is still to do, after `proven`.
- **Records of earlier runs** (`stale` in `status`, and `explain`) and the names of axioms are still only in the Rust ledger. `stale` must never lead to `proven`.
- **Starting processes:** `std::os::linux` has `pidfd_open` and no `fork`, `clone`, `execve` or `waitid`. So use about 40 lines of C around `posix_spawn` and `waitpid`, which take the arguments as one buffer. Its contract is an axiom, and the verdict then covers the MIR and not the executable. Keep it in the shell and not in the core, and delete it once Rattle has `std::process`. A child inherits ignored signals, so reset them.
- **Coexistence with Rust subcommands:** `mir2rs`, `snek rs`, `snek test`, `snek bench`, `snek ffi`, `snek js`, and hosts without Rattle stay in Rust. The native Rattle binary owns the proof-core decisions (`prove`, `check`, `status`, `explain` on x86-64 Linux), invoked directly or dispatched by the Rust `snek` CLI so one command still serves every subcommand.
- Compare every answer of both versions on the same recorded and random runs, and plant mistakes in each part, as the tests of [the ledger](/parity/tests/ledger/main.rs), [the plan](/parity/tests/plan/main.rs), [the schedule](/parity/tests/schedule/main.rs) and [the goals](/parity/tests/goals/main.rs) do. They compare what `snek rs` makes of the Rattle, and Rattle's own binary is still to be compared. Switch the default on x86-64 Linux only once they agree on everything and the native one is no slower for an unchanged run. The check of the plans took 0.2 s for all 196 `proven` claims here, and the schedule of all 2,318 steps 0.9 s with everything in the cache, as Rust at `opt-level = 1`. Each call of its `next` looks at every step. If it is what is slow, compare sorted inputs in one pass or check shared libraries once, and don't drop it.

## Related

- [Foreign calls](/README.md#foreign-calls) - how a verdict with foreign code is built and audited

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
