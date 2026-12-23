# snek: one LLM-first CLI for proofs, tests and benchmarks

## Goal

Build `snek` and `snek.toml`, a CLI for agents that answers for each crate: what is `trial`, `proven` (Rattle's MIR only), `tested` or `stale`, and why did something rerun? It replaces about 6,000 lines of scripts, and the shared lists of crates in files that 40 of our first 56 merged PRs edited.

**We want to be Rattle-native eventually. Any Rust tools, `snek` and `mir2rs` included, are for bootstrapping.** If Rattle is too slow to use in CI, we fix it, rather than hiding behind committed MIR indefinitely.

Non-goals: a general Cargo for Rattle, a registry or publishing, an MCP server, and a daemon.

## Plan

- **Speed first**: patch today's driver for faster proofs now, and keep each gain in `snek`: early cutoff, parallelism by contract, a shared proof cache, and `--trial --only`.
- **Rattle in CI**: x86-64 Linux runs `snek prove` in `just ci`. `program.mir` leaves git, and other hosts fetch it by its hash.
- **One manifest per crate**: adding a crate edits no shared list.
- **Honest words**: `trial`, `proven` and `tested` are different types, so no trial, translation or benchmark can be reported as proven.
- **Both compilers measured**: benchmark `mir2rs` → `rustc`, which we ship, and Rattle's own x86-64 binary, to see how far away Rattle-native is.
