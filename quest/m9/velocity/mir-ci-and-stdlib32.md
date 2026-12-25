# [M] Streamline just mir, drop committed stdlib32 program list, and tighten CI

## Goal

Eliminate late CI failures and unnecessary multi-minute reruns: delete the committed per-program section of [`rattle/stdlib32/catalog.txt`](/rattle/stdlib32/catalog.txt) and `[tests.catalog]`, make `just mir` handle stale transitive dependents (with opt-in `--upload`), and order fast `quest.toml` checks ahead of heavy suites while tightening over-broad path globs.

Non-goals: weakening any test or proof gate, removing the static Rattle-commit stdlib audit in [`rattle/stdlib32/catalog.txt`](/rattle/stdlib32/catalog.txt), or generating throwaway Miri index lists (superseded by [tagged-minimal-fixtures.md](/quest/m9/test-purge/tagged-minimal-fixtures.md)).

## Plan

Decided 2026-12-25: ✅ delete the committed `# What our programs have` section of `rattle/stdlib32/catalog.txt` and `[tests.catalog]`, keeping only the static Rattle-commit stdlib audit and computing per-program 64-bit reachability on demand with `just stdlib32-programs` (rejected: per-crate `mir/stdlib32.txt` committed in git; auto-updating a single global `catalog.txt` inside `just mir`).
Decided 2026-12-25 (afk, /quest-afk): ✅ drop `#223` Miri byte-offset index list generation from this quest, since `tagged-minimal-fixtures.md` shrinks recorded fixtures directly and drops redundant `generated/*/tests/miri/` lists (rejected: generating throwaway index lists right before `tagged-minimal-fixtures.md` deletes them).

- **Drop committed per-program `stdlib32` list ([`rattle/stdlib32/reach.py`](/rattle/stdlib32/reach.py), [`rattle/stdlib32/catalog.txt`](/rattle/stdlib32/catalog.txt), [`quest.toml`](/quest.toml)):**
  - Keep the top static stdlib audit and controls in `rattle/stdlib32/catalog.txt` (updated only on a new Rattle commit).
  - Remove `# What our programs have of those, and of their own` from `catalog.txt`, delete `[tests.catalog]` from `quest.toml`, and update `just stdlib32-programs` (`reach.py`) to compute and print per-program reachability on demand (stdout) instead of rewriting a git-tracked file (`mir2rs` already refuses 64-bit-only crates on 32-bit targets).
- **Atomic stale-dependent `just mir` (`snek/src/main.rs`, [`justfile`](/justfile)):**
  - Add `--affected` (or default when updating a changed crate's dependents) to `snek prove --write` / `just mir` so editing a lower crate refreshes all stale transitive translated programs' `mir/` hashes in one command instead of failing CI later, plus an opt-in `--upload` flag (keeping default `just mir` offline-safe and compatible with [`mir-https-r2.md`](/quest/m9/graduate/mir-https-r2.md)).
- **Fail-fast CI ordering & narrower `quest.toml` paths ([`quest.toml`](/quest.toml)):**
  - Ensure fast checks (`format`, `lint`, `quest-check`, and a fast `prove --check` / `upload --check` staleness pre-flight) run without waiting behind slow `crates` runs.
  - Audit `quest.toml`'s hand-maintained `paths` globs so edits to an unrelated crate's `mir/` don't invalidate suites that only test named crates (while keeping `[tests.plans]` watching every crate in `rattle/` since `parity/tests/{maker,standing}/checkout.rs` hashes all of them), and add a unit/script check that `snek/src/tester/passes.rs` and its key-computing modules are always included in pass cache keys.

## Related

- [Replace gh release MIR storage with unauthenticated HTTPS GET and R2 upload](/quest/m9/graduate/mir-https-r2.md) - `just mir --upload` delegates to `snek`'s upload backend
- [Stop mir2rs::build() from recursively scanning 201 snek.toml files](/quest/m9/workspace-cleanup.md) - complementary build-script cleanup
- [Lift ExportSchema and EffectTable into rattle-ir for mir2llvm, mir2js, and snek-ffi](/quest/m13/rattle-ir-export-schema.md) - replaces `reach.py`'s regex scan with `EffectFlags::NEEDS_64BIT`
- [Replace Cartesian recorded fixtures with single target-tagged minimal files](/quest/m9/test-purge/tagged-minimal-fixtures.md) - shrinks recorded fixtures directly so Miri no longer scans 268 KB files

## Hosts

- linux - `just mir` checks require x86-64 Linux
- x86_64
