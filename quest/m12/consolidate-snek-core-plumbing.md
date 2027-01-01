# [M] Consolidate duplicated core snek/src and mir2rs plumbing

## Goal

Eliminate active structural duplication and god-files in core [`snek/src`](/snek/src) and [`mir2rs/src/config.rs`](/mir2rs/src/config.rs) — unbundled from [`quest/m20/consolidate-snek-plumbing-and-extract-ffi-publish.md`](/quest/m20/consolidate-snek-plumbing-and-extract-ffi-publish.md) so active core bug prevention is no longer stalled behind `m20`'s zero-consumer `snek ffi publish` freeze:

1. **One `git` helper with explicit isolation modes** (unifying the 6 separate wrappers across `toolchain.rs`, `runner/setup.rs`, `upstream.rs` — which `external.rs` already imports — `repo.rs`, `ffi/pack.rs`, and `ffi_publish.rs` including its `git archive` baseline and `git` helper calls, closing `#870`'s leftover gap where `snek/src/upstream.rs:101-108` only stripped `GIT_DIR`/`GIT_WORK_TREE`/`GIT_INDEX_FILE` and missed `GIT_COMMON_DIR`, `GIT_OBJECT_DIRECTORY`, `GIT_ALTERNATE_OBJECT_DIRECTORIES`, and `GIT_NO_REPLACE_OBJECTS=1`, while `ffi_publish.rs` still spawns plain `Command::new("git")`):
   - Default mode strips repository-naming `GIT_*` variables and sets `GIT_NO_REPLACE_OBJECTS=1` while preserving user-configured external fetch settings (`GIT_SSH_COMMAND`, `GIT_ASKPASS`, `GIT_CONFIG_*` used by [`rattle/test_external.sh:33-35`](/rattle/test_external.sh#L33-L35) and [`snek/tests/standalone.sh:122`](/snek/tests/standalone.sh#L122)).
   - Explicit hermetic mode strips all `GIT_*` for `toolchain::git` and `runner/setup.rs`.
2. **One `library.toml` parser** (replacing 4 ad-hoc deserializers across `ffi.rs:321`, `ffi/pack.rs:78`, `rs.rs:278`/`337`/`380`, `glue.rs:50`).
3. **One freeze/thaw/atomic-settle filesystem helper** (replacing 4 Rust implementations across `sandbox.rs`, `toolchain.rs`, `external.rs`, `store.rs`, always freezing children before rename, root after rename, and thawing before `remove_dir_all`).
4. **Shared manifest-closure / settings-digest helper** in [`snek-manifest`](/snek-manifest/src/lib.rs) (eliminating ~270 LOC duplicated between `mir2rs/src/config.rs:360-505` and `snek/src/repo.rs`), plus deleting dead/copy-pasted code (`affected.rs:39,73` dead `is_resolved()` branches and `repo.rs:1399-1522` copy-pasted `*_at` test helpers; keep `hosted_llvm.rs:84-120`'s pinned compiler item-hash checks intact since `snek_runner::foreign::*` calls appear in MIR only as `#hash` and `wait`/`wait_at` share identical `(i32) -> i32` signatures).
5. **Slim [`snek/src/main.rs`](/snek/src/main.rs) (2,550 LOC):** extract `Host`, `run_group`, `keep_answers`, `standings`, `fetch`, `upload`, and `interpret` into dedicated modules (`snek/src/host.rs`, `cmd/` submodules) with explicit imports instead of `use super::super::*;`.

Non-goals: extracting `snek/src/ffi_publish.rs` into `snek-ffi-publish` (remains parked behind `m20`'s consumer pull gate in [`quest/m20/consolidate-snek-plumbing-and-extract-ffi-publish.md`](/quest/m20/consolidate-snek-plumbing-and-extract-ffi-publish.md)), retiring the Rust proof planner (`quest/m12/unify-snek-runner-and-retire-rust-decider.md`), or changing any CLI flags or `.rpkg` schemas.

## Plan

Decided 2027-01-01 (maintainer, `/quest-plan` 35h audit):
- ✅ Split active core `snek/src/` & `mir2rs` plumbing consolidation out of `quest/m20/consolidate-snek-plumbing-and-extract-ffi-publish.md` into this `m12` quest (preserving `## Required` on `harden-snek-runner-process-and-sealing.md`, migrating `ffi_publish.rs`'s plain `Command::new("git")` calls alongside the other wrappers, and closing `#870`'s remaining `GIT_*` scrubbing inconsistency in `upstream.rs`), while leaving `snek-ffi-publish` crate extraction parked behind `m20`'s consumer freeze (rejected: keeping active core `git`/`library.toml`/freeze-thaw/manifest-closure deduplication stalled behind a zero-consumer `m20` freeze; dropping `ffi_publish.rs` from `git` isolation).

Implementation steps:

1. **Unify `git`, `library.toml`, freeze/thaw, and manifest-closure helpers:**
   - Add one shared `git` execution helper with default (repo-isolation + `GIT_NO_REPLACE_OBJECTS=1`) and hermetic (`GIT_*`-stripped) modes; migrate `toolchain.rs`, `runner/setup.rs`, `upstream.rs` (shared by `external.rs`), `repo.rs`, `ffi/pack.rs`, and `ffi_publish.rs`, with unit tests verifying `GIT_COMMON_DIR` / `GIT_OBJECT_DIRECTORY` / `GIT_ALTERNATE_OBJECT_DIRECTORIES` / `GIT_NO_REPLACE_OBJECTS` isolation alongside `GIT_CONFIG_*` passthrough where required.
   - Consolidate `library.toml` loading into one typed helper and unify the 4 freeze/thaw/atomic-settle directory helpers.
   - Move shared manifest-closure / settings-digest logic into [`snek-manifest`](/snek-manifest) and replace the copy in [`mir2rs/src/config.rs:360-505`](/mir2rs/src/config.rs#L360-L505).
   - Remove dead branches in `affected.rs:39,73` and deduplicate `repo.rs:1399-1522` (keeping `snek/src/hosted_llvm.rs:84-120`'s pinned compiler item-hash guards intact).

2. **Slim `snek/src/main.rs`:**
   - Extract `Host` and orchestration helpers into `snek/src/host.rs` and `cmd/` submodules with explicit imports.

3. **Verification (proven vs SMT-validated vs tested):**
   - **Proven (64-bit Rattle MIR) / SMT-validated (`mir2llvm-tv`):** unchanged.
   - **Tested only:** `cargo test -p snek -p snek-manifest -p mir2rs`, `rattle/test_external.sh`, `snek/tests/standalone.sh`, `just quest-paths`, `just fix`, and `nix develop --command just ci`.

## Required

- [Harden snek_runner process execution and sealing](/quest/m12/harden-snek-runner-process-and-sealing.md) - finishes overlapping `store.rs`/`toolchain.rs`/`main.rs` runner process and sealing fixes before moving related helpers

## Related

- [Extract snek-ffi-publish from snek/src](/quest/m20/consolidate-snek-plumbing-and-extract-ffi-publish.md) - remaining `m20`-gated extraction of `snek/src/ffi_publish.rs`
- [Fix audit soundness bugs and consolidate single-source-of-truth helpers](/quest/m9/fix-audit-soundness-and-single-source-of-truth.md) - sibling `snek-manifest` / `snek-semver` consolidation
- [Unify proven snek_runner across x86-64/ARM64/macOS and retire duplicate Rust decider](/quest/m12/unify-snek-runner-and-retire-rust-decider.md) - separate consolidation of proof planning/replay

## Hosts

- linux - runs full workspace tests, `test_external.sh`, `standalone.sh`, and `just ci`
- macos - verifies unified freeze/thaw/atomic-settle helper on Darwin `0o555` directories
