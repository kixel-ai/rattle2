# [M] Consolidate duplicated snek plumbing and extract snek-ffi-publish

## Goal

Eliminate the highest-leverage structural duplication and god-files in [`snek/src`](/snek/src) and [`mir2rs/src/config.rs`](/mir2rs/src/config.rs) that repeatedly cause drift bugs across subsystems (missing `GIT_*` stripping, diverging `curl` flags, macOS `0o555` directory rename failures, duplicate `library.toml` parsers, and `mir2rs` vs `snek` manifest-closure drift):

1. **Extract [`snek/src/ffi_publish.rs`](/snek/src/ffi_publish.rs) (3,533 LOC) into its own workspace crate `snek-ffi-publish`:**
   - Match the clean crate separation of `snek-release` and `snek-ffi`, split `ffi_publish` into per-ecosystem modules (`npm`, `pypi`, `maven`, `go`, `swift`, `verify`), deduplicate `language_name` / semver compatibility against `snek/src/ffi/pack.rs`, and reuse one shared HTTP client helper with consistent `--disable` / `--proto-redir` / timeout flags.
2. **Unify four duplicated infrastructure layers:**
   - **One `git` helper with explicit isolation modes** (currently 6 separate wrappers across `toolchain.rs`, `runner/setup.rs`, `upstream.rs`, `repo.rs`, `ffi/pack.rs`, `ffi_publish.rs`): default mode strips only the repository-naming `GIT_*` variables (`GIT_DIR`, `GIT_WORK_TREE`, `GIT_INDEX_FILE`, `GIT_COMMON_DIR`, `GIT_OBJECT_DIRECTORY`, `GIT_ALTERNATE_OBJECT_DIRECTORIES`) so user-configured external fetches (`GIT_SSH_COMMAND`, `GIT_ASKPASS`, `GIT_CONFIG_COUNT` used by [`rattle/test_external.sh:33-35`](/rattle/test_external.sh#L33-L35)) keep working, paired with an explicit hermetic mode stripping all `GIT_*` for `toolchain::git` / `runner/setup.rs`.
   - **One `library.toml` parser** (currently ad-hoc deserialized 4 times across `ffi.rs:321`, `ffi/pack.rs:78`, `rs.rs:278`/`337`/`380`, `glue.rs:50`).
   - **One freeze/thaw/atomic-settle filesystem helper** (currently 4 Rust implementations across `sandbox.rs`, `toolchain.rs`, `external.rs`, `store.rs`, always freezing children before rename, root after rename, and thawing before `remove_dir_all`).
   - **Shared manifest-closure / settings-digest helper** in `snek-manifest` (eliminating ~270 LOC duplicated between `mir2rs/src/config.rs:360-505` and `snek/src/repo.rs`), plus deleting dead/copy-pasted code (`affected.rs:39,73` dead `is_resolved()` branches, `repo.rs:1399-1522` copy-pasted `*_at` test helpers, and hardcoded raw Rattle item hashes in `hosted_llvm.rs:84-120` where resolvable by symbol/interface path).
3. **Slim [`snek/src/main.rs`](/snek/src/main.rs) (2,550 LOC):**
   - Extract `Host`, `run_group`, `keep_answers`, `standings`, `fetch`, `upload`, and `interpret` into dedicated modules with explicit imports instead of `use super::super::*;` in `cmd/*.rs`.

Non-goals: retiring the Rust proof planner (`plan.rs`/`session.rs`/`ledger.rs`, tracked in [`/quest/m12/unify-snek-runner-and-retire-rust-decider.md`](/quest/m12/unify-snek-runner-and-retire-rust-decider.md)), changing any user-facing CLI flags or `.rpkg` schemas, or adding new `snek ffi publish` features (frozen under `m20` pull gate).

## Plan

Decided 2026-12-31 (orchestrator, `/quest-plan` read-only bug hunt):
- ✅ Consolidate `snek`'s duplicated `git`, `library.toml`, freeze/thaw, and manifest-closure plumbing, extract `snek-ffi-publish` as a workspace crate (keeping `snek-ffi-publish` outside `TRANSLATOR_CRATES` so edits never invalidate MIR/Rust caches), and extract `Host` out of `snek/src/main.rs` (rejected: keeping `ffi_publish.rs` as a 3,533-LOC flat file inside `snek/src/` and keeping 6 separate `git` / 4 `library.toml` / 4 freeze-thaw implementations drifting apart).

1. **Extract `snek-ffi-publish` crate:**
   - Create workspace member `snek-ffi-publish/` wired into `snek` behind the existing `ffi` feature (never in `TRANSLATOR_CRATES`), split by ecosystem and verification logic, and share `language_name` / compatibility helpers with `ffi/pack.rs`.
   - Run `just quest-paths` so `quest.toml` paths stay exact and `snek-ffi-publish` edits do not invalidate proof/translator tasks.

2. **Unify shared helpers & slim `main.rs`:**
   - Move the `Repo`, baseline loader, and `ffi::place`/`ffi::fresh_program`/`ffi::pack::{read_library,mir_inputs}` dependencies used by `ffi_publish.rs` into lower-level shared crates or pass them through explicit interfaces before extracting the crate, so `snek-ffi-publish` never depends back on `snek`. Preserve the `snek ffi publish` entry point and its `ffi` gate.
   - Consolidate `git` execution, `library.toml` loading, and freeze/thaw/settle helpers in `snek/src/` (and shared manifest-closure hashing in `snek-manifest`, replacing the copy in `mir2rs/src/config.rs`).
   - Replace hardcoded raw item hashes in `snek/src/hosted_llvm.rs:84-120` with deterministic symbol-path lookups (failing closed if missing/ambiguous), remove dead branches in `affected.rs:39,73`, and deduplicate `repo.rs:1399-1522`.
   - Move `Host` and orchestration helpers out of `snek/src/main.rs` into `snek/src/host.rs` and `cmd/` submodules with explicit imports.

## Waiting

- moq-dev/moq or moq-dev/kodecs: migrate onto `snek release` before starting this refactor, matching the `m20` feature freeze recorded in [`/quest/m20/README.md`](/quest/m20/README.md). Check the downstream issue or PR activity before clearing this wait.

## Required

- [`/quest/m12/harden-snek-runner-process-and-sealing.md`](/quest/m12/harden-snek-runner-process-and-sealing.md) - fixes runner process and sealing paths before moving related orchestration helpers
- [`/quest/m9/fix-mir2rs-enum-discriminants-32bit-nonzero-and-rt-ub.md`](/quest/m9/fix-mir2rs-enum-discriminants-32bit-nonzero-and-rt-ub.md) - fixes `mir2rs` runtime and enum paths before consolidating shared helpers
- [`/quest/m13/fix-ffi-cpp-python-kotlin-node-ts-and-pack-bugs.md`](/quest/m13/fix-ffi-cpp-python-kotlin-node-ts-and-pack-bugs.md) - fixes FFI packing and generated binding paths before extracting `ffi_publish.rs`
- [`/quest/m12/harden-seed-cache-and-plan-test-claims.md`](/quest/m12/harden-seed-cache-and-plan-test-claims.md) - fixes `Repo::listed_in` `git` sanitization before unifying the `git` helpers
- [`/quest/m9/fix-snek-process-signals-cache-races-and-macos-external.md`](/quest/m9/fix-snek-process-signals-cache-races-and-macos-external.md) - fixes `external.rs`/`toolchain.rs` freeze/thaw and `snek/src/` concurrency bugs before refactoring those helpers
- [`/quest/m20/fix-release-publish-resume-tags-and-semver-soundness.md`](/quest/m20/fix-release-publish-resume-tags-and-semver-soundness.md) - fixes `snek/src/ffi_publish.rs` `verify_artifact` and `curl` flags before moving `ffi_publish.rs` into `snek-ffi-publish/`

## Related

- [`/quest/m9/multi-root-and-hyphenated-crates.md`](/quest/m9/multi-root-and-hyphenated-crates.md) - coordinate manifest/repo refactors after PR #825 lands
- [`/quest/m12/unify-snek-runner-and-retire-rust-decider.md`](/quest/m12/unify-snek-runner-and-retire-rust-decider.md) - separate consolidation of proof planning/replay
