# [M] Unify snek_runner across all proving hosts and retire duplicate Rust planning

## Goal

Make proven [`rattle/snek_runner`](/rattle/snek_runner) the default certificate-checking decider on **all three proving hosts** (`x86_64-linux`, `aarch64-linux`, and `aarch64-darwin`), and — conditioned on a verified net deletion budget across [`snek/src/plan.rs`](/snek/src/plan.rs) (2,326 lines), [`snek/src/session.rs`](/snek/src/session.rs) (476 lines), [`snek/src/ledger.rs`](/snek/src/ledger.rs) (612 lines), and [`snek/src/runner.rs`](/snek/src/runner.rs) (1,174 lines; 4,588 total) — extend `snek_runner` to build the full mixed library/program/linked-image/trial/status graph so the duplicate general-purpose Rust planner, replay, and agreement machinery can be deleted.

Non-goals: rewriting CLI parsing, TOML manifest loading, HTTP/R2 transfer, or cache storage in Rattle, changing Rattle's MIR proof semantics, or expanding `snek_runner`'s protocol if the bootstrap requirement forces keeping nearly all of `plan.rs`/`session.rs`/`ledger.rs` intact.

## Plan

Decided 2026-12-29 (maintainer, `/quest-plan` vision/agents audit):
- ✅ Promote proven `snek_runner` to default across all three proving hosts (`x86_64-linux`, `aarch64-linux`, `aarch64-darwin`), and gate the full mixed-graph protocol rewrite on a measured deletion budget (eliminating the general-purpose Rust planner/replay/agreement layer via either a pinned prebuilt bootstrap runner or a minimal fixed-chain kernel bootstrapper) so we do not repeat PR `#650`'s zero-deletion partial subset (rejected: keeping ARM64 Linux and macOS on the unproved Rust decider indefinitely; enlarging `snek_runner` without proving real Rust LOC deletion).

Verified baseline on `main`:
- On HEAD, `plan.rs` (2,326) + `session.rs` (476) + `ledger.rs` (612) + `runner.rs` (1,174) total **4,588 lines**. As [`quest/m12/README.md`](/quest/m12/README.md) recorded after PR `#650`, keeping a general-purpose Rust bootstrap for `snek_runner`'s own proofs left nearly all of `plan.rs`/`session.rs`/`ledger.rs` in place, leaving only ~136 lines of `agree`/`replay`/`write_step`/`write_aim` plus transport code (`Asks::note`, `request`, `write_part`) deletable in `runner.rs`.
- [`snek/src/runner/setup.rs`](/snek/src/runner/setup.rs) expects an ELF machine ID and rejects ARM64 Mach-O runners on macOS; ARM64 Linux and ARM64 macOS still decide via the Rust bootstrap by default.

Implementation steps:

1. **Promote `snek_runner` to default across all three proving hosts ([`snek/src/runner/setup.rs`](/snek/src/runner/setup.rs), [`snek/src/runner.rs`](/snek/src/runner.rs)):**
   - Accept validated ARM64 Mach-O binaries alongside ELF (`x86_64` / `aarch64`) in `snek/src/runner/setup.rs` so Apple Silicon builds and runs `snek_runner` via `mir2llvm`.
   - On ARM64 Linux and ARM64 macOS, ensure `[foreign]` crates (`native_ffi` and `snek_runner`, which currently exit `2` in the ARM64 runner because the protocol has no linked-image request) report explicit `foreign_image_unchecked` status matching the non-native Rust decider rather than aborting whole-repo `status`/`prove --check`.
   - Enable `snek_runner` as the default decider on `x86_64-linux`, `aarch64-linux`, and `aarch64-darwin`, verifying parity and tampered-plan rejection on all three hosts.
2. **Audit exact Rust deletion budget before touching the wire protocol:**
   - Measure the exact net Rust lines removable from `plan.rs`, `session.rs`, `ledger.rs`, and `runner.rs` under two bootstrap designs:
     - **Option A (self-hosting bootstrap):** bootstrap edits to `snek_runner` using the last pinned `snek_runner` executable (just as Rattle self-hosts via pinned `rattle`), or a tiny fixed-order bootstrap helper strictly for the 7-crate `snek_runner` chain, retiring general-purpose Rust planning/replay/agreement (`plan.rs`, `session.rs`, `ledger.rs`, plus `agree`/`replay`/`write_step`/`write_aim`/`Asks::note` in `runner.rs`).
     - **Option B (keep existing protocol):** if bootstrap or test constraints leave `< 2,000` net Rust lines removable across those four files, stop after Step 1 (all three hosts running `snek_runner` by default), record the measured table in [`quest/m12/README.md`](/quest/m12/README.md), and do **not** enlarge `snek_runner`'s protocol for negligible net deletion.
3. **If Step 2 passes the net deletion gate (`>= 2,000` net Rust lines deleted), extend `rattle/snek_runner` for full mixed-graph requests and delete the duplicate Rust decider:**
   - Support mixed libraries + programs + `--tests` + `--only` trials + `[foreign]` linked images + all `status` targets (`mir`, `linux`, `hosted`, `tests`, `trial`) while preserving saved `status` answers, trial history, export lists, and per-step `explain` diagnostics without regressing the warm-status fast path.
   - Keep `nothing_is_stale`, `nothing_else_is_read`, and `Covers` proofs intact (conditional only on [`rattle/snek_runner/snek_runner.verdict.axioms`](/rattle/snek_runner/snek_runner.verdict.axioms)) and delete the retired Rust planning/replay/agreement code in the same PR.
4. **Verification (proven vs tested):**
   - **Proven:** `snek_key`, `snek_ledger`, `snek_plan`, `snek_schedule`, `snek_builds`, `snek_standing`, and `snek_runner` 64-bit MIR proofs (conditional on `snek_runner.verdict.axioms`).
   - **Tested only:** Runner IPC, Mach-O/ELF binary validation, tampered-input rejection tests across `x86_64-linux`, `aarch64-linux`, and `aarch64-darwin`, `scale.py` 500-crate status latency, and `just ci`.

## Related

- [Complete SHA-256 backend acceleration after fork pin](/quest/m19/adopt-wave1-fork-stdlib.md) - promotes SHA2-accelerated hosted `snek_runner` on ARM64 Linux
- [Check byte-identical self-hosting on ARM64 macOS](/quest/m19/macos-arm64-proving.md) - Darwin compiler/hosted parity context

## Hosts

- linux - proves `snek_runner` and runs x86-64 + ARM64 runner gates
- macos - verifies Mach-O `snek_runner` build, parity, and tampered-plan rejection on Apple Silicon
- x86_64
- aarch64
