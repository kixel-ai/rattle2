# [S] Extract snek-ffi-publish from snek/src

## Goal

Extract [`snek/src/ffi_publish.rs`](/snek/src/ffi_publish.rs) (3,533 LOC) into its own workspace crate `snek-ffi-publish` matching the clean crate separation of `snek-release` and `snek-ffi`:

- Split `ffi_publish` into per-ecosystem modules (`npm`, `pypi`, `maven`, `go`, `swift`, `verify`), deduplicate `language_name` / semver compatibility against [`snek/src/ffi/pack.rs`](/snek/src/ffi/pack.rs), and reuse one shared HTTP client helper with consistent `--disable` / `--proto-redir` / timeout flags.
- Keep `snek-ffi-publish` outside `TRANSLATOR_CRATES` so edits never invalidate MIR or Rust caches.

Non-goals: consolidating core `snek/src/` `git` (including `ffi_publish.rs`'s `git` calls), `library.toml`, freeze/thaw, manifest-closure, or `main.rs` plumbing (unbundled into active [`quest/m12/consolidate-snek-core-plumbing.md`](/quest/m12/consolidate-snek-core-plumbing.md)), changing any user-facing CLI flags or `.rpkg` schemas, or adding new `snek ffi publish` features while `m20` remains pull-gated.

## Plan

Decided 2026-12-31 (orchestrator, `/quest-plan` read-only bug hunt) and narrowed 2027-01-01 (maintainer, `/quest-plan` 35h audit):
- ✅ Narrow this `m20`-gated quest to extracting `snek/src/ffi_publish.rs` into `snek-ffi-publish` behind `m20`'s downstream pull gate, while unbundling active core `snek/src/` and `mir2rs` plumbing deduplication into [`/quest/m12/consolidate-snek-core-plumbing.md`](/quest/m12/consolidate-snek-core-plumbing.md) (rejected: stalling active core `git`/`library.toml`/freeze-thaw deduplication behind `m20`'s zero-consumer freeze; extracting `snek-ffi-publish` ahead of any consumer adopting `snek ffi publish`).

1. **Extract `snek-ffi-publish` crate:**
   - Pass `Repo`, baseline loader, and `ffi::place` / `ffi::fresh_program` / `ffi::pack` dependencies through explicit lower-level interfaces so `snek-ffi-publish` never depends back on `snek`.
   - Create workspace member `snek-ffi-publish/` wired into `snek` behind the existing `ffi` feature (never in `TRANSLATOR_CRATES`), split by ecosystem and verification logic, and share `language_name` / compatibility helpers with `ffi/pack.rs`.
   - Run `just quest-paths` so `quest.toml` paths stay exact and `snek-ffi-publish` edits do not invalidate proof or translator tasks.

2. **Verification (proven vs SMT-validated vs tested):**
   - **Proven (64-bit Rattle MIR) / SMT-validated (`mir2llvm-tv`):** unchanged.
   - **Tested only:** `cargo test -p snek-ffi-publish -p snek`, `just quest-paths`, `just fix`, and `nix develop --command just ci`.

## Waiting

- moq-dev/moq or moq-dev/kodecs: migrate onto `snek release` / `snek ffi publish` before starting this refactor, matching the `m20` feature freeze recorded in [`/quest/m20/README.md`](/quest/m20/README.md). Check downstream issue or PR activity (`moq-dev/moq#15066`, `moq-dev/kodecs#942`) before clearing this wait.

## Related

- [Consolidate duplicated core snek/src and mir2rs plumbing](/quest/m12/consolidate-snek-core-plumbing.md) - unbundled active core `snek/src/` and `mir2rs` deduplication
- [Unify proven snek_runner across x86-64/ARM64/macOS and retire duplicate Rust decider](/quest/m12/unify-snek-runner-and-retire-rust-decider.md) - separate consolidation of proof planning/replay
