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
- Run both versions on the same recorded runs and planted failures, and compare every answer. Replace the Rust one only once they agree and the native one is no slower for a run where nothing changed.
- Plant a ledger that takes a trial for a verdict and a key that leaves out an option.
- `mir2rs` and the hosts without Rattle still need Rust, so say what remains.

## Required

- [snek.toml](/quest/m7/snek-manifest.md) - settles the manifest and the ledger that this ports
- [Foreign calls](/quest/m8/native-ffi-crypto-udp-spike.md) - settles how a verdict with foreign code is built and audited

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
