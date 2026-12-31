# [S] Close verification-tier bypasses in docs/catalog.py and stale-cache derivations in scripts/quest_paths.py

## Goal

Close verified enforcement gaps in both repository gate scripts so prose claims cannot misrepresent verification tiers and CI task caches cannot skip affected tests:

1. **Close three verification-tier bypasses in [`docs/catalog.py`](/docs/catalog.py):**
   - Check *all* backticked repository crates appearing in a `**Proven**` claim (not only those listed in `<!-- proven: ... -->`), matching `check_coverage()` at line 362 so an unlisted unproved/conditional/model-only crate cannot ride alongside a proven one.
   - Fix `asserted()` (`catalog.py:125-141`) while preserving its intentional first-boundary cut (required by [`docs/catalog_test.py:190-193`](/docs/catalog_test.py#L190-L193) so tested-only crates after a comma are never credited as proven): skip only an immediate introductory parenthetical after `**Proven**` / `**Validated**` (such as `, by Rattle,` or `, on native,`) before applying the first-clause boundary cut, so rows like `**Proven**, by Rattle, for \`bad_crate\` while bindings are **tested**` still inspect `bad_crate`.
   - Propagate sibling `*_models` axiom files transitively in `axiom_files()` (`catalog.py:216-242`), while keeping `program-deps` local to the root crate (matching [`docs/proving.md:183`](/docs/proving.md), where dependent crates follow only `deps`, never a dependency's `program-deps`).
2. **Close three stale-cache derivation gaps in [`scripts/quest_paths.py`](/scripts/quest_paths.py):**
   - Parse Cargo `--all-features`, short `-F`, `--workspace --features` / `--no-default-features`, and space-separated `--features "a b"` cleanly (`quest_paths.py:319, 407-436`) instead of silently dropping optional workspace dependencies.
   - Trace `.nix` `import` edges transitively in `of_flake()` (`quest_paths.py:456-480`), including `../` relative paths (such as `nix/shells/llvm.nix:48`'s `../../rust-toolchain.toml`) and `devShells.${system}.*` references inside imported files.
   - Resolve Rust 2018+ non-`mod.rs` submodules (`foo/bar.rs` and `foo/bar/mod.rs` from `foo.rs`) in `modules()` (`quest_paths.py:293-299`).

Non-goals: replacing static `quest.toml` path globs (tracked upstream in [`kixel-ai/quest#3007`](https://github.com/kixel-ai/quest/issues/3007)) or editing frozen shadow-crate prose beyond fixing any genuinely unchecked `**Proven**` table.

## Plan

Decided 2026-12-31 (orchestrator, `/quest-plan` read-only bug hunt):
- ✅ Close all three `docs/catalog.py` tier-enforcement bypasses and all three `scripts/quest_paths.py` cache-invalidation gaps with targeted regression tests and regenerated `quest.toml` / `docs/catalog.md` (rejected: ignoring unlisted backticked crates; leaving `--all-features`/`-F`/transitive `.nix` imports untracked in `quest.toml`).

1. **Harden [`docs/catalog.py`](/docs/catalog.py) and [`docs/catalog_test.py`](/docs/catalog_test.py):**
   - In `table()` (`catalog.py:308`), match backticked names against `self.crates` (failing if a `**Proven**` row names a repository crate omitted from `<!-- proven: ... -->`, or checking its standing and axioms directly).
   - Update `asserted()` (`catalog.py:125-141`) to keep its first-boundary cut (preserving [`docs/catalog_test.py:190-193`](/docs/catalog_test.py#L190-L193) as a must-pass test) while skipping an immediate introductory parenthetical right after `**Proven**` / `**Validated**` (e.g. `, by Rattle,`) so crates named immediately after it are not dropped.
   - Update `axiom_files()` to propagate sibling `*_models` axiom files transitively while continuing to follow only `deps` (not `program-deps`) for dependencies.
   - Add negative regression tests for all three bypasses in `docs/catalog_test.py`.

2. **Harden [`scripts/quest_paths.py`](/scripts/quest_paths.py) and [`scripts/quest_paths_test.py`](/scripts/quest_paths_test.py):**
   - Use `shlex.split` (or preserve quoted feature lists before tokenizing) in `cargo_roots()`, handle `-F` alongside `--features`, handle `--all-features`, and propagate feature / `--no-default-features` flags to `--workspace` (`*`) packages.
   - Make `of_flake()` recursively follow `import` and `importTOML` relative paths (`./` and `../`) across all discovered `.nix` files until fixpoint.
   - Update Rust `modules()` resolution for non-`mod.rs`/`lib.rs`/`main.rs` files `foo.rs` to also check `foo/<mod>.rs` and `foo/<mod>/mod.rs`.
   - Run `just quest-paths` to update `quest.toml` if new transitive inputs are discovered, and add unit tests in `scripts/quest_paths_test.py` covering every case.
