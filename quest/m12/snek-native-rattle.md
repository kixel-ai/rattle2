# [M] Move snek's core to a native Rattle binary

## Goal

The part of `snek` that decides what is `proven` is itself proven: no `trial` or `stale` entry is ever reported as `proven`. It runs as Rattle's own x86-64 binary and gives the same answers as the Rust one.

## Plan

- **Done:** [the keys](/rattle/snek_key), [the ledger](/rattle/snek_ledger) with [what `proven` says](/README.md#the-ledger-in-rattle), and [the check](/README.md#the-plan-in-rattle) that the plan of a `proven` claim names every step and every file that each reads. The Rust still decides everything.
- **Port the rest of the sans-IO core**, in PRs of their own and crates near 1,000 lines: the schedule (`session.rs`), the parser of AnTT's goals (`goals.rs`), the manifest, and what makes the plan (`plan.rs`). Its modules import no file system, process or clock, so the shell around them can change by itself.
- **Prove:**
  - The schedule starts each crate once, after those below it, and always ends.
  - A goal that doesn't parse is an error, and is never dropped.
- **What makes the plan needs no contract**, since `snek_plan::covers::settle` checks what it made. It can use the steps in `rattle/snek_plan/src/steps.rt`, and has to make all other modes too. A plan that the check refuses comes back as `Failed` with no step and none blocked. That is a bug in `snek`: exit with 2, never record it as `failed`, and never let `status` make it `unknown`, as the Rust `ledger::standing` would.
- **The binary has to settle with `snek_plan`**, and not with the ledger's own `settle`, or a stale plan could still say `proven`. It makes the `Subject` from the crates as read, their files sorted by the parts of their paths, and from the mode that was asked for, never from the plan or its claim. Otherwise a wrong plan could pass a program off as a library. The test in `parity` takes the role from the claim, which is no pattern to copy.
- **A `conditional` claim** still trusts its plan. `snek_plan` has no steps of foreign code yet, such as those of `rattle/native_ffi`. This is still to do, after `proven`.
- **Records of earlier runs** (`stale` in `status`, and `explain`) and the names of axioms are still only in the Rust ledger. `stale` must never lead to `proven`.
- **Starting processes:** `std::os::linux` has `pidfd_open` and no `fork`, `clone`, `execve` or `waitid`. So use about 40 lines of C around `posix_spawn` and `waitpid`, which take the arguments as one buffer. Its contract is an axiom, and the verdict then covers the MIR and not the executable. Keep it in the shell and not in the core, and delete it once Rattle has `std::process`. A child inherits ignored signals, so reset them.
- **Coexistence with Rust subcommands:** `mir2rs`, `snek rs`, `snek test`, `snek bench`, `snek ffi`, `snek js`, and hosts without Rattle stay in Rust. The native Rattle binary owns the proof-core decisions (`prove`, `check`, `status`, `explain` on x86-64 Linux), invoked directly or dispatched by the Rust `snek` CLI so one command still serves every subcommand.
- Compare every answer of both versions on the same recorded and random runs, and plant mistakes in each part, as the tests of [the ledger](/parity/tests/ledger/main.rs) and [the plan](/parity/tests/plan/main.rs) do. They compare what `snek rs` makes of the Rattle, and Rattle's own binary is still to be compared. Switch the default on x86-64 Linux only once they agree on everything and the native one is no slower for an unchanged run. The check of the plans took 0.2 s for all 196 `proven` claims here, as Rust at `opt-level = 1`. If it is what is slow, compare sorted inputs in one pass or check shared libraries once, and don't drop it.

## Related

- [Foreign calls](/README.md#foreign-calls) - how a verdict with foreign code is built and audited

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
