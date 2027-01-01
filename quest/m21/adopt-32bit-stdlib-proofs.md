# [M] Adopt proven 32-bit stdlib MIR verdicts in mir2llvm, mir2llvm-tv, and mir2rs

## Goal

Once [`kixel-ai/rattle#11`](https://github.com/kixel-ai/rattle/issues/11) (`unblock-32bit-stdlib-proofs.md` and `add-32bit-mir-target-and-host.md`) lands proven 32-bit `core`/`alloc`/`std` verdicts on `kixel-ai/rattle` `main`, wire 32-bit stdlib bundle construction and 32-bit MIR verdict verification into `snek`, drop unnecessary 32-bit checked-overflow fallbacks on 32-bit-proven MIR in [`mir2llvm`](/mir2llvm) (`wasm32`) and [`mir2rs`](/mir2rs) (`wasm32`/`armv7`/`i686`), update [`mir2llvm-tv`](/mir2llvm-tv)'s `wasm32` validation assumptions to match the proven 32-bit MIR contract, and measure `wasm32` package size and V8/Bun/Chromium throughput against the 2026-12-31 `wasm64` spike baseline in [`quest/m14/README.md`](/quest/m14/README.md).

Non-goals: keeping checked-overflow fallbacks dropped for unproved or 64-bit-only MIR packages (fail closed: only MIR explicitly attested as 32-bit-proven drops 32-bit checks), reviving the No-Go `wasm64` `--memory64-lowering` backend, or building a verified 32-bit native CPU ISA model inside Rattle.

## Plan

Decided 2027-01-01 (maintainer, `/quest-plan` vision backlog audit):
- ✅ Track `kixel-ai/rattle#11` adoption as a dedicated `Waiting` `[M]` quest in `m21` so `VISION.md`'s 32-bit stdlib proof bet (and `m14`'s `wasm64` No-Go trade-off expecting 10–20% smaller/faster `wasm32` once 32-bit checks drop) has a concrete `snek` landing path (rejected: leaving 32-bit stdlib adoption untracked after rejecting `wasm64` in favor of `kixel-ai/rattle#11`).

Implementation steps once `Waiting` clears:

1. **Pin bump, 32-bit stdlib bundle, and fail-closed target width attestation (`rattle/steps.py`, `rattle/mirtext`, `rattle-ir`, `snek`):**
   - Bump `[rattle].commit` in [`snek.toml`](/snek.toml) to a commit containing both `kixel-ai/rattle#11` quests (`unblock-32bit-stdlib-proofs.md` and `add-32bit-mir-target-and-host.md`), and extend [`rattle/steps.py`](/rattle/steps.py) + `snek` proving plans to build and verify 32-bit stdlib/verdict artifacts alongside 64-bit without weakening 64-bit proofs.
   - Propagate the proven target pointer width (`32` vs `64`) explicitly through `rattle/mirtext`, `rattle-ir::Package` (`MirFile` provenance header), and `snek_runner` / `snek_ledger` so neither `mir2llvm` nor `mir2rs` can ever emit unchecked 32-bit code from a 64-bit-only MIR verdict.

2. **Drop redundant 32-bit checked-overflow fallbacks only on 32-bit-proven MIR (`mir2llvm`, `mir2llvm-tv`, `mir2rs`):**
   - **`mir2llvm` (`wasm32`):** when lowering a 32-bit-proven MIR package, emit `Facts::ALL` / unchecked `.strict` arithmetic and drop redundant 32-bit `repr.valid` / overflow trap guards that Rattle's 32-bit proof now discharges (retaining full checked fallback and fail-closed refusal whenever lowering a 64-bit-only MIR package to `wasm32`).
   - **`mir2llvm-tv` (`wasm32`):** update `wasm32` SMT translation validation to verify 32-bit-proven MIR directly against unchecked pre-`opt` `wasm32` LLVM IR (retaining the 64-bit-MIR checked-overflow refinement mode for legacy 64-bit-only inputs) and add negative controls verifying tampered overflow/bounds checks are caught.
   - **`mir2rs` (`wasm32`/`armv7`/`i686`):** when materializing/emitting from a 32-bit-proven package, allow 32-bit unchecked lowering matching 64-bit semantics while keeping the safe checked-overflow fallback for 64-bit-only MIR packages and verifying under Miri (`i686`, `s390x`) and `wasmtime`.

3. **Benchmark and update verification boundaries (`docs/mir2llvm.md`, `docs/mir2rs.md`, `quest/m12/README.md`, `quest/m14/README.md`):**
   - Re-measure `wasm32 -Oz` / `-O3` gzipped package sizes and Node/Bun/Chromium execution times on `moq_auth`, `moq_wire` (full + 14-export per-message), `moq_route`, `moq_track`, `qmux`, `fir`, and `wire_simd` against the 2026-12-31 baseline in [`quest/m14/README.md`](/quest/m14/README.md).
   - Update tier statements strictly separating **Proven** (32-bit and 64-bit Rattle MIR), **SMT-validated** (`mir2llvm-tv` pre-`opt` LLVM IR), and **Tested only** (`wasm32.c`, `opt`/`llc`/`wasm-ld`/`wasm-opt`, JS wrappers, and runtime benchmarks).

## Waiting

- kixel-ai/rattle: [`kixel-ai/rattle#11`](https://github.com/kixel-ai/rattle/issues/11) (`quest/m1/unblock-32bit-stdlib-proofs.md` and `quest/m1/add-32bit-mir-target-and-host.md`) closes completed on `kixel-ai/rattle` `main`. Check `gh issue view 11 --repo kixel-ai/rattle --json state,stateReason`.

## Required

- [Consume authenticated MirFile header and conditional verdict --mir from kixel-ai/rattle](/quest/m12/authenticated-proved-mir-handoff.md) - provides the `MirFile` provenance header plumbing used to carry proven target pointer width

## Related

- [`kixel-ai/rattle#11`](https://github.com/kixel-ai/rattle/issues/11) - upstream 32-bit `core`/`alloc`/`std` proofs and 32-bit `BuildTarget`/`Host` model
- [wasm64 lowered by Binaryen: No-Go](/quest/m14/README.md#wasm64-lowered-by-binaryen-no-go) - measured control baseline motivating 32-bit stdlib proof adoption

## Hosts

- linux - runs 32-bit stdlib builds, `mir2llvm-tv`, Miri (`i686`), `wasm32` size/runtime benchmarks, and `just ci`
- macos - rebuilds/uploads the `aarch64-darwin` `stdlib` bundle when bumping `[rattle].commit`
- x86_64
- aarch64
