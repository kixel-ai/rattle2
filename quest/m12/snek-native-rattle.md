# [M] Move snek's core to a native Rattle binary

## Goal

The part of `snek` that decides what is `proven` is itself proven: no `trial` or `stale` entry is ever reported as `proven`. It runs as Rattle's own x86-64 binary and gives the same answers as the Rust one.

## Plan

- Port `snek`'s sans-IO core: the manifest, the graph of crates and its schedule, cache keys, the ledger, and the parser of AnTT's goals. Its modules import no file system, process or clock, so the shell around them can change by itself.
- **Prove:**
  - An entry is reported as `proven` only if a verdict finished on exactly the inputs that its key names. A trial, an unproved run and a changed input never lead there.
  - Two sets of inputs have the same key only if their hashes collide, stated as `Collide a b` for the two that differ, or it says nothing.
  - The schedule starts each crate once, after those below it, and always ends.
  - A goal that doesn't parse is an error, and is never dropped.
- **Starting processes:** Rattle's library can't yet. So use about 40 lines of C around `posix_spawn` and `waitpid`, which take the arguments as one buffer. Its contract is an axiom, and the verdict then covers the MIR and not the executable. Keep it in the shell and not in the core, and delete it once Rattle has `std::process`. A child inherits ignored signals, so reset them.
- **Coexistence with Rust subcommands:** `mir2rs`, `snek rs`, `snek test`, `snek bench`, `snek ffi`, `snek js`, and hosts without Rattle stay in Rust. The native Rattle binary owns the proof-core decisions (`prove`, `check`, `status`, `explain` on x86-64 Linux), invoked directly or dispatched by the Rust `snek` CLI so one command still serves every subcommand.
- Run both versions on the same recorded runs and negative unit tests (a ledger that mistakes a trial for a verdict, a key that drops an option), and compare every answer. Switch the default on x86-64 Linux only once they agree and the native one is no slower for an unchanged run.

## Required

- [snek.toml](/quest/m7/snek-manifest.md) - settles the manifest and the ledger that this ports

## Related

- [Foreign calls](/README.md#foreign-calls) - how a verdict with foreign code is built and audited

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
