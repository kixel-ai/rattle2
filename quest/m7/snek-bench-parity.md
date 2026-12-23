# [M] snek parity, record, drift and bench

## Goal

One set of commands compares every port with what it was ported from, in answers and in speed. Agents see how fast a port is as Rattle's own x86-64 binary and, apart from that, as the Rust of `snek rs`, so they never tune Rattle for the wrong compiler. They also see which line of Rattle costs the most in that Rust.

## Plan

**`snek parity`, `snek record` and `snek drift`**

- An `[oracle]` in a crate's `snek.toml` names its upstream pin, the ported files with their blobs, and the recorded answers. It replaces `rattle/*.tsv`, `parity/*/fetch.sh` and the recipes for each crate in the `justfile`.
- Keep the handwritten harnesses in [`parity/`](/parity). Patches to a fetched copy that a manifest can't state stay beside the harness that needs them.
- `drift` fails when an upstream file changed or is gone, and when GitHub doesn't answer. `record` writes the answers whole or not at all.
- For each crate, compare the pins, files and answers before and after the move.

**`snek bench --backend rattle|rs|both [crate...] [sim|bench|inspect] [base]`**

- The two backends are separate benchmarks. What is fast through `rustc` and LLVM can be slow in Rattle's own compiler, and the other way round. So `--backend` has no default, and an agent names the one that it optimizes.
- `rs` wraps `swole` over the Rust that `snek rs` writes, against the original or a base commit. It replaces the `bench.sh` scripts and `simd_bench.sh`.
- `rattle` measures Rattle's own x86-64 binary, built with `-O3`, against that of a base commit.
- `both` runs the same Rattle programs through each, and prints two sections, one after the other. This tracks how close Rattle-native is.
- Each section is a table of its own, headed by its compiler, and in `--json` an object of its own. No table, ratio, total or score mixes the two, and a gain in one never hides a loss in the other. Test this on a change that speeds up one backend and slows the other.
- `swole` counts a program only between marks that its harness sets, which a proven Rattle program can't call without an axiom. So for `rattle` and `both`, give both builds one entry program that takes how often to run, count the whole process of each the same way, and subtract a run of zero. Check that both give the same answers first.
- A speed is never `proven`, and a comparison is no gate.

**Lines of Rattle in `inspect`**

- `inspect` reads generated Rust, so it takes only `--backend rs`. Any other is an error, since lines that are hot there needn't be in Rattle's own binary.
- Show the `.rt` line beside each hot line of generated Rust, and in diffs of instructions. `mir2rs` writes a map beside its Rust, and `snek` applies it to what `swole` prints, so `swole` needs no change.
- Rattle's MIR has no source lines. Start by finding where the compiler still has them, and export them from [`mirtext`](/rattle/mirtext) as a file beside the MIR. A line without a known source shows its function, and says so. Never guess one.
- Test on a function that is inlined, one that is generic and one that `mir2rs` folded with another.

**Decisions**

- Decided 2026-12-23: ✅ benchmark Rattle-native separately from `snek rs` (Rust/LLVM), always in separate tables, so that we don't optimize for the wrong thing (rejected: one table or score for both).
- Decided 2026-12-23: ✅ benchmark both mir2rs -> rustc (via swole) and Rattle's own x86-64 native binary directly (rejected: mir2rs -> rustc only).
- Decided 2026-12-23: ✅ include .rt source-line mapping in swole inspect (rejected: generated Rust lines only).

## Required

- [snek.toml](/quest/m7/snek-manifest.md) - holds the pins and `[oracle]`

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
