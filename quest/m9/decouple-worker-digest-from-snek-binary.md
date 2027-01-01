# [M] Decouple Toolchain.worker from /proc/self/exe to stop invalidating 395 proof-suite steps on unrelated snek edits

## Goal

Replace whole-binary executable hashing (`hash("/proc/self/exe")` in [`snek/src/sandbox.rs`](/snek/src/sandbox.rs#L175-L178) and `hash(&host.worker)` in [`rattle/snek_runner/src/seal.rt`](/rattle/snek_runner/src/seal.rt#L64)) with a verified, embedded `SNEK_WORKER_DIGEST` marker covering the full worker execution surface and its transitive dependencies, so unrelated edits to `snek/src/cmd/*`, `snek-ffi`, `snek-semver`, `snek-ts`, `mir2llvm`, `rattle-lower`, or `mir2rs` stop invalidating all ~395 non-proof steps (`217 .answers` = 5,837 CPU-s, `88 .print` = 279 CPU-s, `89 .expand` = 67 CPU-s ≈ 1.72 CPU-h / 7–9 min wall per run across every `just ci` and Merge Queue candidate, ~350–550 CPU-h/7d) without weakening proof soundness or `snek_runner` fail-closed sealing.

Non-goals: weakening proof-step isolation (proof steps execute `stdlib/rattle` directly and never read `Toolchain.worker`), splitting `snek` into two shipped binaries (`snek` + `snek-worker`), changing `snek_key`/`snek_ledger`/`snek_plan`/`snek_standing` proof theorems, or removing per-operation `SNEK_PRINT_DIGEST`/`SNEK_INTERPRET_DIGEST`/`SNEK_LINES_DIGEST` command markers.

## Plan

Decided 2027-01-01 (orchestrator, `/quest-plan` CPU/CI audit):
- ✅ Key `Toolchain.worker` from an embedded `SNEK_WORKER_DIGEST=<64-hex>` marker compiled into `snek` (covering every worker execution module, transitive internal imports including `rattle-ir/src/stdlib.rs`, `rust-toolchain.toml`, and resolved `Cargo.lock` entries for worker crates, while excluding per-op `print.rs`/`interpret.rs`/`marks.rs`/`lines.rs` already keyed in step commands) and have `rattle/snek_runner` scan `host.worker` bytes on disk using a split needle (so `seal.rt`'s bundled source inside `snek` cannot self-match), failing closed if zero, malformed, or multiple distinct markers appear (rejected: keeping whole-binary `/proc/self/exe` hashing, which burns ~1.72 CPU-h per `snek`/FFI/compiler PR; shipping a separate `snek-worker` binary, which complicates `release.yml`, packaging, and standalone installs; folding worker code into `SNEK_SANDBOX_DIGEST`, which would invalidate all 2,500+ direct proof steps whenever helper-only code like `tool.rs` or `rattle-ir/src/stdlib.rs` changes). Note on trust boundary: proof verdicts never depend on `Toolchain.worker` (proof steps execute `stdlib/rattle` directly and `snek_standing` excludes worker steps); non-proof worker steps rely on `build.rs` completeness enforced by a static import-following coverage test.

Verified baseline on `main`:
- [`snek/src/sandbox.rs:175-178`](/snek/src/sandbox.rs#L175-L178) hashes the entire `snek` binary (`/proc/self/exe`) into `Sealed.worker`, and [`rattle/snek_runner/src/seal.rt:64`](/rattle/snek_runner/src/seal.rt#L64) hashes the entire `host.worker` file into `Sealed.worker_hash`.
- [`snek/src/session.rs:58-61`](/snek/src/session.rs#L58-L61) and [`rattle/snek_ledger/src/ledger.rt:38-40`](/rattle/snek_ledger/src/ledger.rt#L38-L40) fold `Toolchain.worker` into the step cache key of every non-proof step (`!is_proof_command && !direct_axioms`).
- [`snek/build.rs:20-51`](/snek/build.rs#L20-L51) embeds all of `rattle/snek_runner` (including `seal.rt`) into `snek` via `include_bytes!`, so a naive literal `b"SNEK_WORKER_DIGEST="` inside `seal.rt` would match its own embedded source text inside `host.worker`.
- [`snek/src/sandbox/tool.rs:54,89`](/snek/src/sandbox/tool.rs#L54) imports `rattle_ir::stdlib::{IMPLICIT, names}` from [`rattle-ir/src/stdlib.rs`](/rattle-ir/src/stdlib.rs), and [`snek/build.rs:78-105`](/snek/build.rs#L78-L105) / [`snek/src/plan.rs:24-26,1533,1751,1791`](/snek/src/plan.rs#L24-L26) already embed `SNEK_SANDBOX_DIGEST`, `SNEK_PRINT_DIGEST`, `SNEK_INTERPRET_DIGEST`, and `SNEK_LINES_DIGEST`.

Implementation steps:

1. **Isolate the `__step` worker execution boundary and compute `SNEK_WORKER_DIGEST` in [`snek/build.rs`](/snek/build.rs):**
   - Separate the `__step` child-worker code (`worker::main`, `Sealed::stage`, `Work::run`/`execute`, and the small pure file-copy/hashing helpers currently pulled from `store.rs`) from parent-only orchestration (`Sandbox::new_with_images`, `crate::repo`, `crate::jobs`, `crate::store` cache management) so the worker modules (`sandbox/{worker,stage,execute,process,run,tool}.rs`, `image.rs`, `cores.rs`, `unix.rs`) have **zero** imports of `crate::repo`, `crate::jobs`, `crate::store`, `crate::checked`, or `crate::glue`.
   - Hash that isolated worker boundary in `SNEK_WORKER_DIGEST`: `snek/src/sandbox/{worker,stage,execute,process,run,tool}.rs`, `snek/src/image.rs`, `snek/src/cores.rs`, `snek/src/unix.rs`, `rattle-ir/src/stdlib.rs` (used by `sandbox/tool.rs`), `rattle/snek_runner/process.c`, `rust-toolchain.toml`, `snek/build.rs`, plus the resolved `Cargo.lock` package versions/checksums of worker-used crates (`anyhow`, `libc`, `sha2`, `tar`, `tempfile`, `zstd`, `rattle-ir`, `snek-manifest`).
   - Keep `SNEK_PRINT_DIGEST` (`snek/src/sandbox/print.rs`), `SNEK_INTERPRET_DIGEST` (`snek/src/sandbox/interpret.rs`), and `SNEK_LINES_DIGEST` (`snek/src/lines.rs`, `snek/src/sandbox/marks.rs`) separate and embedded in their respective step commands so editing `print.rs` or `interpret.rs` invalidates only the affected operations.
   - Embed a `#[used] static WORKER_MARKER: &[u8] = concat!("SNEK_WORKER_", "DIGEST=", env!("SNEK_WORKER_DIGEST")).as_bytes();` in the worker module matching `SOURCE_MARKER` (`SNEK_SANDBOX_DIGEST=`).
   - Add a static coverage test that walks both `Work::execute` ([`snek/src/sandbox.rs:647-706`](/snek/src/sandbox.rs#L647-L706)) AND every `use` / `crate::` / workspace-crate import inside the isolated worker modules, failing closed if any worker module imports a parent-only module (`repo`, `jobs`, `store`, `checked`, `glue`, `ffi`, `snek-ffi`, `snek-semver`, `rattle-lower`) or an unlisted source file.

2. **Read `SNEK_WORKER_DIGEST` fail-closed in both `Sandbox` and `rattle/snek_runner` without self-matching bundled source:**
   - In [`snek/src/sandbox.rs:168-209`](/snek/src/sandbox.rs#L168-L209) and [`snek/src/sandbox/worker.rs:62`](/snek/src/sandbox/worker.rs#L62), parse `WORKER_MARKER` into `Sealed.worker` instead of hashing `/proc/self/exe`.
   - In [`rattle/snek_runner/src/seal.rt:58-70`](/rattle/snek_runner/src/seal.rt#L58-L70), replace `worker_hash: hash(&host.worker)?` with an exact byte scan of `host.worker` using a split prefix (`b"SNEK_WORKER_"` concatenated at runtime with `b"DIGEST="`) so the 19-byte literal never appears inside `seal.rt` (which `snek/build.rs` bundles into `host.worker` via `include_bytes!`). Fail closed (exit 2) if zero occurrences, any malformed occurrence (not followed by 64 lowercase hex chars), or more than one distinct digest are found.
   - Confirm `snek_key`, `snek_ledger`, `snek_plan`, `snek_schedule`, and `snek_standing` require zero proof or schema changes (`Toolchain.worker` remains `Digest`).
   - Re-prove `rattle/snek_runner` and refresh committed MIR if needed (keeping [`rattle/snek_runner/snek_runner.verdict.axioms`](/rattle/snek_runner/snek_runner.verdict.axioms) unchanged).

3. **Verify invariance, positive control on shipped `snek`, and negative controls ([`snek/tests/standalone.sh`](/snek/tests/standalone.sh), [`snek/src/runner/test.rs`](/snek/src/runner/test.rs)):**
   - Add a positive-control test in [`snek/src/runner/test.rs`](/snek/src/runner/test.rs) confirming `snek_runner` accepts the real built `snek` binary (which contains bundled `seal.rt` bytes) and extracts the exact `SNEK_WORKER_DIGEST` with zero self-matches.
   - Extend [`snek/tests/standalone.sh:349-407`](/snek/tests/standalone.sh#L349-L407) to test:
     - Modifying unrelated bytes in a copied `snek` binary (simulating an edit to `snek/src/cmd/*` or `snek-ffi`) leaves `SNEK_WORKER_DIGEST` unchanged and reuses **all** `.expand`, `.print`, and `.answers` steps (`ran == []`).
     - Planting a changed `SNEK_WORKER_DIGEST=` invalidates worker steps while preserving direct proof steps.
     - Planting a changed `SNEK_INTERPRET_DIGEST=` invalidates only `.answers` (not `.expand` or `.print`).
   - Add runner negative controls in [`snek/src/runner/test.rs`](/snek/src/runner/test.rs) confirming `snek_runner` exits 2 on a worker binary with a missing, truncated/malformed, or duplicated `SNEK_WORKER_DIGEST=` marker.

4. **Verification (proven vs SMT-validated vs tested):**
   - **Proven (64-bit Rattle MIR):** `rattle/snek_runner` (UB-freedom conditional on its six C axioms in [`rattle/snek_runner/snek_runner.verdict.axioms`](/rattle/snek_runner/snek_runner.verdict.axioms)); `snek_key`/`snek_ledger`/`snek_plan`/`snek_schedule`/`snek_standing` proofs unchanged.
   - **SMT-validated (`mir2llvm-tv`):** unchanged.
   - **Tested only:** `cargo test -p snek`, `rattle/test_runner.sh`, `rattle/test_runner_regressions.sh`, `snek/tests/standalone.sh`, and `nix develop --command just ci`.

## Related

- [Harden snek_runner process.c C-axioms, input sealing, and symlink checks](/quest/m12/harden-snek-runner-process-and-sealing.md) - sibling `rattle/snek_runner/src/seal.rt` sealing work

## Hosts

- linux - runs `cargo test -p snek`, `snek/tests/standalone.sh`, and `just ci`
- x86_64 - re-proves `rattle/snek_runner` and runs `rattle/test_runner.sh`
- aarch64 - verifies ARM64 `Sandbox` `SNEK_WORKER_DIGEST` invariance and `just ci`
