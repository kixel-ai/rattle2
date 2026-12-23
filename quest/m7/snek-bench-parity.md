# [M] snek parity, record, drift and bench

## Goal

One set of commands compares every port with what it was ported from, in answers and in speed. Agents see how fast a port is as Rattle's own x86-64 binary and, apart from that, as the Rust of `snek rs`, so they never tune Rattle for the wrong compiler. They also see which line of Rattle costs the most in that Rust.

## Plan

**`snek parity`, `snek record` and `snek drift`**

- An `[oracle]` in a crate's `snek.toml` names its upstream pin, the ported files with their blobs, and the recorded answers. It replaces `rattle/*.tsv`, `parity/*/fetch.sh` and the recipes for each crate in the `justfile`.
- Keep the handwritten harnesses in [`parity/`](/parity). Patches to a fetched copy that a manifest can't state stay beside the harness that needs them.
- `drift` fails when an upstream file changed or is gone, and when GitHub doesn't answer. `record` writes the answers whole or not at all.
- For each crate, compare the pins, files and answers before and after the move.

**`snek bench [crate...] [--base COMMIT] [--wall]`: Rattle's own compiler**

- It measures Rattle's own x86-64 binary, built with `-O3`, and with `--base` compares it with that of a base commit. It never runs `mir2rs` or `rustc` without `--compare-rs`.
- `swole` counts a program only between marks that its harness sets, which a proven Rattle program can't call without an axiom. So give each benchmark an entry program that takes how often to run, count its whole process, and subtract a run of zero.
- By default, `snek bench` and `snek rs bench` count in `swole`'s simulator. `--wall` times them on the host instead.

**`snek rs bench [crate...] [--base COMMIT] [--wall]`: Rust and LLVM**

- It wraps `swole` over the Rust of `snek rs emit`, against the original or, with `--base`, a base commit. It replaces the `bench.sh` scripts and `simd_bench.sh`.

**`snek bench --compare-rs [crate...] [--wall]`: how close Rattle-native is**

- What is fast through LLVM can be slow in Rattle's own compiler, and the other way round. So this prints two tables, one headed Rattle-native and one headed `snek rs` → `rustc`, and then one line, the native-to-LLVM ratio. In `--json` these are two objects and one field of their own.
- The ratio is the geometric mean, over the entry programs, of the native cost divided by the cost through LLVM, and its label says that above 1 Rattle-native is slower. Nothing else mixes the two compilers.
- Both builds run the same entry programs, counted the same way. Check that both give the same answers first.
- It compares the two compilers on this checkout, so `--base` with it is an error.
- Test it on a change that speeds up one compiler's build and slows the other's: each table shows its own side.

A speed is never `proven`, and a comparison is no gate.

**`snek rs inspect [crate...] [--base COMMIT]`: lines of Rattle**

- It runs `swole inspect` over the Rust of `snek rs emit`. Lines that are hot there needn't be in Rattle's own binary.
- Show the `.rt` line beside each hot line of generated Rust, and in diffs of instructions. `mir2rs` writes a map beside its Rust, and `snek` applies it to what `swole` prints, so `swole` needs no change.
- Rattle's MIR has no source lines. Start by finding where the compiler still has them, and export them from [`mirtext`](/rattle/mirtext) as a file beside the MIR. A line without a known source shows its function, and says so. Never guess one.
- Test on a function that is inlined, one that is generic and one that `mir2rs` folded with another.

**Decisions**

- Decided 2026-12-23: ✅ the subcommand picks the compiler: `snek bench` runs Rattle's own x86-64 binary, and `snek rs bench` and `snek rs inspect` go through Rust/LLVM (rejected: a `--backend` flag that changes what each command does).
- Decided 2026-12-23: ✅ compare the two compilers in two separate tables or JSON objects plus one labelled native-to-LLVM ratio, so that we don't optimize for the wrong thing (rejected: one table or unlabelled score for both, no ratio).
- Decided 2026-12-23: ✅ benchmark both mir2rs -> rustc (via swole) and Rattle's own x86-64 native binary directly (rejected: mir2rs -> rustc only).
- Decided 2026-12-23: ✅ include .rt source-line mapping in `snek rs inspect` (rejected: generated Rust lines only).

## Required

- [snek.toml](/quest/m7/snek-manifest.md) - holds the pins and `[oracle]`

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
