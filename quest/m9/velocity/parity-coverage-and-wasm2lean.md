# [M] Report parity branch coverage before proving and gate wasm2lean hashes

## Goal

Surface unexercised branches in `just parity` before agents spend turns proving buggy state machines, refresh the stale `wasm2lean` Lean proofs for `auth` and `packet`, and add a fast Lean-free `.wasm` hash check to `just ci` so `mir2rs` edits never silently break `wasm2lean` again.

Non-goals: enforcing an arbitrary coverage percentage threshold in `just parity`, or running Lean itself inside `just ci`.

## Plan

Decided 2026-12-25: ✅ fix the stale `auth` and `packet` Lean proofs in `wasm2lean/` and add a fast (~2s, Lean-free) `.wasm` SHA-256 check to `quest.toml` scoped to `mir2rs/**` and the four leaf crates (rejected: keeping `wasm2lean` manual/report-only; archiving `wasm2lean` and closing `#255`).

- **Report-only branch coverage in `just parity` ([`snek/src/oracle.rs`](/snek/src/oracle.rs), [`justfile`](/justfile)):**
  - Add a `--coverage` mode (or lightweight post-run summary) to `just parity` that compiles the generated Rust crate with `-C instrument-coverage` / `llvm-cov` and reports any **0-hit functions or uncovered regions** in the ported crate's translated code.
  - Keep it strictly report-only calibration (no hard percentage gate); print the top uncovered functions clearly so agents verify random inputs actually reach newly ported branches *before* investing in full proofs.
- **Fix stale `wasm2lean` proofs ([`wasm2lean/`](/wasm2lean)):**
  - Run `just wasm2lean` on `azure-x64` (per host rules, Lean runs only on `azure-x64` or `azure-arm`) to update the `auth` and `packet` Lean proofs and pinned SHA-256 hashes in [`wasm2lean/leaves.sh`](/wasm2lean/leaves.sh) to match current `main`'s `mir2rs` output, and verify `just wasm2lean-bugs auth packet` catches the planted mistakes.
- **Fast Lean-free `wasm2lean` hash gate ([`wasm2lean/leaves.sh`](/wasm2lean/leaves.sh), [`quest.toml`](/quest.toml)):**
  - Add a `--check-hashes` mode to `wasm2lean/leaves.sh` (using `wasm2lean/build.sh` without invoking Lean) that builds the four tiny `wasm32` leaves (`auth`, `lite`, `packet`, `varint`) and compares their SHA-256 digests against the pinned hashes in `leaves.sh`, failing with exact instructions to refresh proofs on `azure-x64` when `mir2rs` or a leaf changes the output bytes.
  - Wire `[tests.wasm2lean-hashes]` into [`quest.toml`](/quest.toml) with every input that affects [`wasm2lean/build.sh`](/wasm2lean/build.sh): `mir2rs/**`, `rattle-ir/**`, `wasm2lean/**`, `rust-toolchain.toml`, `Cargo.*`, `snek.toml`, `snek/**`, `rattle/snek.sh`, and the four leaf crates' `snek.toml` and `mir/` (so toolchain or emitter bumps trigger the hash check immediately while unrelated crate edits skip it).

## Closes

- [wasm2lean: the proofs of auth and packet no longer fit what mir2rs makes](https://github.com/kixel-ai/rattle2/issues/255)

## Hosts

- linux - Lean proofs must run on `azure-x64` (never `fedora`)
- x86_64
