# [M] Build snek's core: check, prove, status and explain

## Goal

An agent runs `snek` to check one function in seconds, prove crates with a cache that all worktrees share, and read what is `trial`, `proven`, `tested` or `stale`, and why something ran again.

**We want to be Rattle-native eventually. Any Rust tools, `snek` and `mir2rs` included, are for bootstrapping.** If Rattle is too slow to use in CI, we fix it, rather than hiding behind committed MIR indefinitely.

## Plan

A plain Rust crate, `snek/`, in this workspace. It stays here until a second repository needs it or its core moves to native Rattle. The name is taken on crates.io, so publishing would need another.

- **Sans-IO core**: the checks of a manifest, the graph and its schedule, cache keys and the ledger of what is proven are pure functions of their inputs, in modules that import no filesystem, process, clock or thread. A thin shell does the rest. That core can then move to Rattle, where we could prove that no trial or stale entry is ever reported as `proven`.
- **Commands**, each with `--json` and by default a short answer for an LLM, the failures first:
  - `snek check [crate] [--only fn]`: a trial.
  - `snek prove [crate...] [--no-cache]`: the proof, which replaces `steps.py prove`, `prove.sh` and `mir.sh` behind `just prove` and `just mir`. It keeps their `--unproved`, `--tests` and `--executable`, and takes folders outside `rattle/`, which scripts such as `wait.sh` and `bugs.py` need. A result of `--unproved` is never `proven`.
  - `snek status`: the ledger for each crate and target.
  - `snek explain`: why a step ran or was reused, naming the input that changed.
- **Goals as records**: parse what AnTT prints into `(file, fn, goal, line, hypotheses)`. If a part doesn't parse, print it as it is and fail, and never drop it. Test on recorded output of real failures.
- **Results are types**: `trial`, `proven` (Rattle's MIR only), `tested` (with its target) and `stale`. Only a verdict that finished makes `proven`. Unknown keys, crates and targets are errors.
- **Cache**: `~/.cache/snek/`, addressed by content and written only by the host. A key has the compiler, the standard library, `snek`'s proof steps, the options and all files read. An entry is checked against its hash when read, and appears whole or not at all.
- **Sandbox**: keeps today's policy, but gets its inputs read-only and returns outputs through a pipe. AnTT's own `.cache` is never shared, and never used for a verdict.
- **Keep [the faster driver's](/quest/m7/steps-fast-loop.md) gains**: early cutoff, scheduling by contract, parallel jobs and trials. If it hasn't landed, build them here.
- Until [`snek.toml`](/quest/m7/snek-manifest.md) exists, read the dependencies from [`crates.sh`](/rattle/crates.sh), in one place that quest can replace. Add no temporary format.
- `just ci` tests the core and the parser without Rattle, with simulated steps that finish in any order or fail. By hand on x86-64 Linux: prove `moq_wire`, then again in a second worktree, which runs no proof step and gives the same bytes. A planted false contract, a corrupt entry and a failed theorem below a finished crate each leave nothing `proven`.
- Decided 2026-12-23: ✅ build snek in rattle2 as an LLM-first CLI (rejected: adopt hiss/maraca, steps.py-only patch, drop).
- Decided 2026-12-23: ✅ pure Rust CLI for bootstrapping with clean sans-IO boundary for future native-Rattle migration (rejected: writing snek's core in Rattle up front).
- Decided 2026-12-23: ✅ local cross-worktree cache first, defer cross-host until write-trust is settled (rejected: cross-host day one, per-worktree only).
- Decided 2026-12-23: ✅ call mbx + cargo + swole + quest directly (rejected: depend on kixel-ai/rust2 vango). Borrow `vango`'s `explain` and replayed verdicts as ideas.

## Related

- [Speed up today's proof driver](/quest/m7/steps-fast-loop.md) - the same gains, sooner

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
