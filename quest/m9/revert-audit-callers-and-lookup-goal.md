# [S] Revert snek audit callers (#896) and snek lookup --goal/--conclusion (#852)

## Goal

Revert two speculative, wrong-layer additions merged on 2026-12-31 / 2027-01-01 while keeping [`snek lookup --crate` / `--workspace`](https://github.com/kixel-ai/snek/pull/861) intact:

1. **Revert [#896](https://github.com/kixel-ai/snek/pull/896) (`835d97484`, `snek audit callers`, +1,763/-77 LOC):** zero consumers, workflows, `just` recipes, or `snek-release` callers use it, yet `[tests.callers]` in [`quest.toml`](/quest.toml#L870-L883) runs 8 full real-Rattle/AnTT proof tests on every `snek/**` PR (and collides with `[tests.tools]` on `.tmp/targets/tools`), while [`snek/src/cmd/audit.rs`](/snek/src/cmd/audit.rs#L119-L137) scrapes English `anyhow::Error` prose, [`snek/src/cmd/audit/stage.rs`](/snek/src/cmd/audit/stage.rs#L51) creates empty directory trees for the entire repo before filtering, x86-64 `[foreign]` callers always return `unsupported`, and [`snek/src/lookup/antt.rs`](/snek/src/lookup/antt.rs) carries an ad-hoc AnTT declaration line scraper.
2. **Revert [#852](https://github.com/kixel-ai/snek/pull/852) (`acd5042d1`, `snek lookup --goal` / `--conclusion`, +1,019/-79 LOC):** [`snek/src/lookup/goal.rs`](/snek/src/lookup/goal.rs) hardcodes 28 AnTT infix precedences (missing any user-defined infix operator discovered via `--crate`/`--workspace`) and matches shapes by flat token-vector length (`skeleton.len()`), causing compound arguments (`R (a + b) c` vs `R x y`) to fall through to head-only alphabetical ties. Elaborated goal-directed lookup and enclosing-declaration diagnostics belong in `kixel-ai/rattle`'s AnTT ([`kixel-ai/rattle#231`](https://github.com/kixel-ai/rattle/issues/231)).

Non-goals: reverting [#861](https://github.com/kixel-ai/snek/pull/861) (`snek lookup --crate` / `--workspace`), reverting [`quest/m12/snek-audit-compiler-contracts.md`](/quest/m12/snek-audit-compiler-contracts.md) (which drives compiler-owned `kixel-ai/rattle` PR #52 primitives once pinned), or implementing AnTT-side lemma search here (tracked in [`kixel-ai/rattle#231`](https://github.com/kixel-ai/rattle/issues/231)).

## Plan

Decided 2027-01-01 (maintainer, `/quest-plan` 35h audit):
- ✅ Revert both [#896](https://github.com/kixel-ai/snek/pull/896) (`snek audit callers` + `[tests.callers]`) and [#852](https://github.com/kixel-ai/snek/pull/852) (`snek lookup --goal`/`--conclusion`) while keeping [#861](https://github.com/kixel-ai/snek/pull/861) (`--crate`/`--workspace`) and tracking elaborated goal-directed lookup + enclosing-theorem diagnostics upstream in [`kixel-ai/rattle#231`](https://github.com/kixel-ai/rattle/issues/231) (rejected: keeping either speculative host-side text-scraping subsystem and patching its bugs in place).

Implementation steps:

1. **Remove `snek audit callers` (`#896`):**
   - Delete `snek/src/cmd/audit.rs`, `snek/src/cmd/audit/stage.rs`, `snek/tests/callers.rs`, the `audit` CLI subcommand dispatch in `snek/src/main.rs` / `snek/src/cmd/mod.rs`, `external::downstream`, `lookup/antt.rs::declaration` (and any `#896`-only helpers in `snek/src/store.rs`, `snek/src/lookup.rs`, `snek/src/repo.rs`), and `[tests.callers]` in [`quest.toml`](/quest.toml).
   - Remove the `## Auditing caller proofs` section and references from [`docs/proving.md`](/docs/proving.md) and any other docs/tests referencing `snek audit callers`.

2. **Remove `snek lookup --goal` / `--conclusion` (`#852`) while preserving `#861`:**
   - Delete `snek/src/lookup/goal.rs`, `--goal` and `--conclusion` CLI flags and dispatch in `snek/src/main.rs` / `snek/src/lookup.rs`, the `#852`-only tests in `snek/src/lookup/test.rs`, and the `--goal`/`--conclusion` integration tests in [`snek/tests/json.rs`](/snek/tests/json.rs#L60-L120) (`lookup_refuses_ambiguous_stdin_before_opening_the_toolchain` and `lookup_stdin_and_patterns_use_the_same_versioned_results`).
   - Keep `--crate`, `--workspace`, word/module/contract/ruleset lookup, and all `#861` discovery code and tests working cleanly.
   - Update [`docs/proving.md`](/docs/proving.md) and [`quest/m9/README.md`](/quest/m9/README.md) so neither advertises `--goal` / `--conclusion` (pointing to [`kixel-ai/rattle#231`](https://github.com/kixel-ai/rattle/issues/231) instead).

3. **Verification (proven vs SMT-validated vs tested):**
   - **Proven (64-bit Rattle MIR) / SMT-validated (`mir2llvm-tv`):** unchanged (no `.rt`, `.antt`, MIR, or `mir2llvm` edits).
   - **Tested only:** `just quest-paths`, `just docs`, `cargo test -p snek lookup`, `just fix`, and `nix develop --command just ci`.

## Related

- [`kixel-ai/rattle#231`](https://github.com/kixel-ai/rattle/issues/231) - upstream AnTT elaborated goal-directed lemma search and enclosing-theorem error spans
- [Add standalone snek audit for compiler weak-contract checks and spec-freeze diffs](/quest/m12/snek-audit-compiler-contracts.md) - standalone compiler-owned `snek audit` waiting on `[rattle].commit` pin bump

## Hosts

- linux - runs `just quest-paths`, `just docs`, `cargo test -p snek`, and `just ci`
