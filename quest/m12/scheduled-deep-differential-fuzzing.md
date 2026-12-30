# [S] Add scheduled deep differential fuzzing across MIR, Rattle, ThinLTO, and allocators

## Goal

Move beyond the tiny 2-seed (36-function) fixed smoke in [`quest.toml`](/quest.toml) by extending [`mir2llvm-fuzz`](/mir2llvm-fuzz) to differentially fuzz multi-CGU ThinLTO and custom hosted allocators (`mimalloc`) alongside `-O0`/`-O3`/`mir2rs`/`wasm32`/`interpret`/`mir2llvm-tv`, and adding a nightly scheduled + `workflow_dispatch` GitHub Actions workflow (`.github/workflows/fuzz.yml`) running thousands of fresh seeds on `public-async` (`azure-x64`) with automatic shrinking and failure artifact upload.

Non-goals: slowing down local `just ci` with multi-minute fuzz campaigns (keep `just ci`'s fast deterministic smoke intact), fuzzing `snek ffi` multi-language APIs (owned by parallel [`snek-ffi-differential-api-fuzzer.md`](/quest/m12/snek-ffi-differential-api-fuzzer.md)), or claiming fuzzing proves absence of bugs.

## Plan

Decided 2026-12-29 (maintainer, `/quest-plan` vision/agents audit):
- ✅ Add multi-CGU ThinLTO and custom-allocator differential modes to `mir2llvm-fuzz` and run a deep nightly fuzzing workflow on `public-async` (`azure-x64`) once [`kixel-ai/dotfiles#2035`](https://github.com/kixel-ai/dotfiles/issues/2035) allowlists `snek/.github/workflows/fuzz.yml@refs/heads/main`, while keeping a hosted `ubuntu-24.04` fallback on non-`main` `workflow_dispatch` per `HOSTS.md` (rejected: leaving `mir2llvm-fuzz` at 36 fixed-seed functions in CI with no continuous campaign).

Recurring schedule contract:
- **Where the next run goes:** GitHub Actions `.github/workflows/fuzz.yml` triggered daily (`cron`) on `kixel-ai/snek` `main` (running on `[self-hosted, public-async]`) plus manual `workflow_dispatch` (with configurable `--minutes`, `--start`, `--tier`, and hosted `ubuntu-24.04` fallback when `github.ref != 'refs/heads/main'`).
- **What gates it:** Any mismatch between `mir2llvm -O0` (ASan + `--checked`), `mir2llvm -O3` (`Facts::ALL`, 1-CGU and 4-CGU ThinLTO, system and `mimalloc` allocators), `mir2rs` (debug + release), `mir2llvm` `wasm32`, `rattle/interpret`, or `mir2llvm-tv` (wrong/refused verdict) shrinks automatically to a minimal `.tmp/fuzz/*.txt` reproducer, uploads it as a workflow artifact, and fails the workflow run (triaged into a regression test + bug fix).
- **When it ends:** Runs continuously as an ongoing compiler verification guardrail while `mir2llvm` and `mir2rs` remain active backends; retire individual tiers only if their backend is retired or fully certified end-to-end.

Implementation steps:

1. **Extend [`mir2llvm-fuzz`](/mir2llvm-fuzz/src/main.rs) with ThinLTO & allocator lanes and time-boxed seed randomization:**
   - Add `--thinlto` (comparing 4-CGU ThinLTO `-O3` output against 1-CGU `-O3`, `-O0`, `mir2rs`, and `interpret`) and `--allocator mimalloc` (exercising `MIR2LLVM_TEST_ALLOCATOR` under `nix develop .#llvm`) to [`mir2llvm-fuzz/src/backend.rs`](/mir2llvm-fuzz/src/backend.rs) and `main.rs`.
   - Support `--seed-from-date` (or `--start <epoch-day * 1000>`) so each nightly run explores fresh deterministic seeds that remain 100% reproducible from the workflow log.
   - Add a `just fuzz-deep` recipe in [`just/llvm.just`](/just/llvm.just) running time-boxed Tier 1 + Tier 2 + ThinLTO/allocator sweeps locally.
2. **Add `.github/workflows/fuzz.yml`:**
   - Schedule daily on `refs/heads/main` (`kixel-ai/snek`), with `concurrency` (`cancel-in-progress: false`), `permissions: contents: read`, and runner selection `github.repository == 'kixel-ai/snek' && github.ref == 'refs/heads/main'` -> `[self-hosted, public-async]` else `ubuntu-24.04` (per `HOSTS.md`).
   - Run `mir2llvm-fuzz` Tier 1 (`--minutes 15`), Tier 1 `--validated` (`--minutes 10`), Tier 2 with Rattle compiler + interpreter (`--minutes 20`, including `--thinlto`), and Tier 3 FFI fuzzer once [`snek-ffi-differential-api-fuzzer.md`](/quest/m12/snek-ffi-differential-api-fuzzer.md) lands.
   - Upload `.tmp/fuzz/**` on failure (`if: failure()`) with exact replay command printed in job summary.
3. **Verification (proven vs validated vs tested):**
   - **Proven:** Rattle's 64-bit MIR proofs are unchanged.
   - **SMT-validated / Tested only:** `mir2llvm-tv` checks pre-`opt` IR on generated functions; differential execution across `-O0`/`-O3`/ThinLTO/allocators/`mir2rs`/`wasm32`/`interpret` is **tested only** (proves nothing about unreached seeds). Run unit tests with tampered ThinLTO output confirming failure + shrinking, validate workflow YAML, and run `just ci`.

## Waiting

- kixel-ai/dotfiles: allowlist `snek/.github/workflows/fuzz.yml@refs/heads/main` on `('public-async', 'kixel-ai')` in `py/dotfiles/cli/repo_settings.py` and apply ([`kixel-ai/dotfiles#2035`](https://github.com/kixel-ai/dotfiles/issues/2035)). Check `gh issue view 2035 --repo kixel-ai/dotfiles --json state`.

## Related

- [Build Tier-3 snek ffi differential API fuzzer across all 7 native languages and web](/quest/m12/snek-ffi-differential-api-fuzzer.md) - plugs into `.github/workflows/fuzz.yml` once landed

## Hosts

- linux - runs Tier 2 Rattle fuzzing, ThinLTO/mimalloc differential checks, and `just ci`
- x86_64
