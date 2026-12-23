# [M] Move every crate to snek.toml, mir2rs into snek rs, and Rattle into CI

## Goal

Adding a crate edits no shared list, git no longer carries `program.mir`, and `just ci` on x86-64 Linux proves what changed with Rattle itself. Every other host can still test the translation without Rattle. `snek` is the only command line: `snek rs emit` writes the Rust, and `mir2rs` is a library behind it.

**If Rattle is too slow to use in CI, we fix it**, rather than hiding behind committed MIR indefinitely.

## Plan

**One cutover.** Move all crates in one PR and delete what `snek.toml` replaces, so there are never two sources of truth.

- **Root `snek.toml`**: the pins of Rattle, its standard library and the upstream repositories, and the default targets. Our ports come from seven commits of `moq`, so give each upstream named pins, and change no crate's commit here.
- **`snek.toml` in each Rattle crate**: its dependencies, its exports and what the interpreter runs. `snek` finds crates by these files. An unknown key is an error.
- **Delete** `rattle/crates.sh`, `rattle/pin.sh` and `generated/*/mir2rs.toml`. Replace the copies of `generated/*/build.rs` and `src/lib.rs` with one shared file each, which `Cargo.toml` can point to. The `mir2rs` library reads its part of `snek.toml`.
- **Lists elsewhere**: `quest.toml` uses globs. The scripts in `mir2rs/tests/` ask `snek` for the crates until [`snek test`](/quest/m7/snek-test-bugs.md) replaces them. Check this by adding a small crate without touching a shared file.

**`snek rs` replaces the `mir2rs` command.**

- `snek rs` holds the commands that write, measure and inspect generated Rust, which is for bootstrapping. This quest adds `emit`, and [`snek rs bench` and `snek rs inspect`](/quest/m7/snek-bench-parity.md) come later. Outside it, [`snek test` and `snek bugs`](/quest/m7/snek-test-bugs.md) run that Rust too, and `snek bench` only to compare, with `--compare-rs`.
- `snek rs emit CRATE [--out FOLDER]` writes a crate's Rust, by default to `.tmp/generated/CRATE`. `snek rs emit --entries PATH... < program.mir` prints that of a program without a manifest.
- `mir2rs/` stays a crate with only a library, which `snek rs emit` and the shared `build.rs` both call. So `cargo build` needs no `snek` binary, and both write the same Rust.
- Delete `mir2rs/src/main.rs`, and move every script and recipe that runs it to `snek rs emit`. `just mir2rs` becomes `just rs`. The Rust of every crate stays byte-identical.
- `snek rs --help` and the README call it the Rust/LLVM backend for bootstrapping, beside Rattle's own compiler. Only its module and what tests or measures its Rust use `mir2rs`: an edit to the translator makes `tested` results stale, and never a proof.
- Decided 2026-12-23: ✅ put bootstrapping through Rust/LLVM under its own subcommand, `snek rs`, with `emit` for the translator and `mir2rs` as the library behind it and `build.rs` (rejected: a separate `mir2rs` CLI beside `snek`, a `--backend` flag).

**Rattle in CI, and no MIR in git.**

- Delete every `program.mir` below `rattle/`, also the one in `kongest/facade` (38 MB of the 42 MB in those `mir` folders). Keep the small, readable rest: the interface, the inputs and the interpreter's answers. Don't rewrite git's history.
- Commit the hash of each crate's MIR beside its `sources.sha256`, one file per crate, so PRs don't conflict. `snek prove` writes it, and in CI fails if it differs.
- `just ci` on x86-64 Linux runs `snek prove` for what changed, with the proof cache that all worktrees share. Report its time cold, after one edit and unchanged. If it is too slow, speed up the proofs, and don't skip them.
- On other hosts, `snek` fetches a crate's MIR as a release asset of this repository, like [the standard library](/rattle/toolchain.sh), named by its hash and checked against the committed one. An x86-64 Linux host that proved it packs and uploads it, and never replaces an asset. `just ci` on x86-64 Linux fails if a committed hash has no asset, and names the command that uploads it, so no PR lands without one. A fetch that finds none fails too.
- Fetched MIR lets a host test the translation. It is never reported as `proven` there. This shares no proof between hosts, so the proof cache stays local.
- A build that finds no MIR fails, and names the `snek` command that gets it. Plain `cargo build` never uses the network.
- Test on a host without Rattle: fetch, then the whole of `just ci`. A changed byte in a bundle, a stale hash and an `.rt` edit that wasn't proved each fail.
- Update `AGENTS.md`, `justfile`, `quest.toml`, the README, `rattle/GUIDE.md` and the [`rattle` skill](/.agents/skills/rattle/SKILL.md), which names `just mir2rs`. `AGENTS.md` says today that `just ci` never needs Rattle.
- Decided 2026-12-23: ✅ drop committed MIR (~41 MB) from git, run snek prove in x86-64 CI with shared cache, and fetch pre-built MIR bundles on non-x86-64 hosts (rejected: keep program.mir.zst in git, keep uncompressed program.mir).

## Required

- [snek core](/quest/m7/snek-core.md) - the CLI and its cache

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
