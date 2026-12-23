# [M] snek parity, record, drift and bench

## Goal

One set of commands compares every port with what it was ported from, in answers and in speed. Agents see how fast both `mir2rs` → `rustc` and Rattle's own x86-64 binary are, and which line of Rattle costs the most.

## Plan

**`snek parity`, `snek record` and `snek drift`**

- An `[oracle]` in a crate's `snek.toml` names its upstream pin, the ported files with their blobs, and the recorded answers. It replaces `rattle/*.tsv`, `parity/*/fetch.sh` and the recipes for each crate in the `justfile`.
- Keep the handwritten harnesses in [`parity/`](/parity). Patches to a fetched copy that a manifest can't state stay beside the harness that needs them.
- `drift` fails when an upstream file changed or is gone, and when GitHub doesn't answer. `record` writes the answers whole or not at all.
- For each crate, compare the pins, files and answers before and after the move.

**`snek bench [crate...] [sim|bench|inspect] [base]`**

- Wraps `swole` over the Rust that `mir2rs` writes, against the original or a base commit. It replaces the `bench.sh` scripts and `simd_bench.sh`.
- Also measures Rattle's own x86-64 binary, built with `-O3`, beside the same Rattle program through `mir2rs` → `rustc`. This tracks how close Rattle-native is.
- `swole` counts a program only between marks that its harness sets, which a proven Rattle program can't call without an axiom. So give both builds one entry program that takes how often to run, count the whole process of each the same way, and subtract a run of zero. Check that both give the same answers first.
- Label each result with its compiler. A speed is never `proven`, and a comparison is no gate.

**Lines of Rattle in `inspect`**

- Show the `.rt` line beside each hot line of generated Rust, and in diffs of instructions. `mir2rs` writes a map beside its Rust, and `snek` applies it to what `swole` prints, so `swole` needs no change.
- Rattle's MIR has no source lines. Start by finding where the compiler still has them, and export them from [`mirtext`](/rattle/mirtext) as a file beside the MIR. A line without a known source shows its function, and says so. Never guess one.
- Test on a function that is inlined, one that is generic and one that `mir2rs` folded with another.

**Decisions**

- Decided 2026-12-23: ✅ benchmark both mir2rs -> rustc (via swole) and Rattle's own x86-64 native binary directly (rejected: mir2rs -> rustc only).
- Decided 2026-12-23: ✅ include .rt source-line mapping in swole inspect (rejected: generated Rust lines only).

## Required

- [snek.toml](/quest/m7/snek-manifest.md) - holds the pins and `[oracle]`

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
