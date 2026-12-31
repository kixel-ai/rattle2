# [S] Extend snek lookup with --crate and --workspace discovery

## Goal

Extend [`snek lookup`](/snek/src/lookup.rs) with `--crate <CRATE>` (indexing `<CRATE>` plus its transitive local and blob-verified `[external]` dependencies) and `--workspace` (cross-crate discovery across all local workspace crates and `[external]` deps) over `specs/`, `lemmas/` overlays, and `.rt` contracts, while preserving bare `snek lookup`'s zero-dep AnTT importability invariant, zero surprise network fetches, and canonical pinned `logic`/stdlib import priority.

Non-goals: changing bare `snek lookup` to scan workspace or `[external]` crates by default, emitting crate-private `proofs/` as cross-crate imports, exposing `ForTests.antt`/`ForTests/*` items as normal imports, discovering crates via raw directory globs instead of `Manifest`/`Repo`, or implementing `--goal`/`--conclusion` matching here (handled separately in [`/quest/m9/lookup-goal-and-conclusion-matching.md`](/quest/m9/lookup-goal-and-conclusion-matching.md)).

## Plan

Decided 2026-12-31 (orchestrator triage, `/quest-import` for [`#840`](https://github.com/kixel-ai/snek/issues/840)):
- ✅ Keep bare `snek lookup` pinned strictly to `logic` + stdlib (preserving [`rattle/test.sh#L593-L606`](/rattle/test.sh#L593-L606)'s >30,000 zero-dep importability check and fast zero-network latency), and add opt-in `--crate <CRATE>` and `--workspace` built on `Manifest`/`Repo` (after multi-root/hyphenated crate normalization in [`/quest/m9/multi-root-and-hyphenated-crates.md`](/quest/m9/multi-root-and-hyphenated-crates.md)) and blob-verified `[external]` resolution (rejected: scanning the workspace on bare `snek lookup`; raw filesystem globs for `specs/`/`lemmas/`; letting workspace re-exports override canonical stdlib import paths).

Verified baseline on `main`:
- [`snek/src/lookup/antt.rs`](/snek/src/lookup/antt.rs#L66-L86) (`Index::add`) walks a single folder rooted at `Lib.antt` without overlaying `lemmas/` at `Lemmas/` or filtering `ForTests`, and [`Index::importable()`](/snek/src/lookup/antt.rs#L267-L292) ranks import paths by `(path != home.0, path.split('.').count(), path.len())`, which lets shorter workspace `pub from ... use` re-exports (such as [`rattle/kuic_connection/specs/Lib.antt#L4`](/rattle/kuic_connection/specs/Lib.antt#L4)) hijack canonical stdlib paths if workspace crates are added naively.
- [`snek/src/plan.rs`](/snek/src/plan.rs#L2297-L2340) (`visible`, `is_impls`, `specs`, `sees_specs`) defines the exact AnTT module layout Rattle proofs see: `specs/` at `Rattle.<crate_name>.specs`, `lemmas/` overlaid at `Lemmas/` under `Rattle.<crate_name>.specs`, and `ForTests.antt`/`ForTests/*` excluded via `rattle_ir::modules::is_for_tests`.
- [`snek/src/external.rs`](/snek/src/external.rs#L50-L88) and [`L190-L265`](/snek/src/external.rs#L190-L265) verify every `[external]` file read against its pinned Git commit blob hash and resolve transitive external dependencies.
- [`rattle/zlib/lemmas/snek.toml`](/rattle/zlib/lemmas/snek.toml) demonstrates why crate discovery must go strictly through `Manifest`/`Repo` rather than raw directory globs (`lemmas/` can itself be a crate).

Implementation steps once `Required` lands:

1. **Preserve bare `snek lookup` and canonical stdlib import priority:**
   - Keep bare `snek lookup` unchanged (pinned `logic` + stdlib only, zero workspace walk, zero surprise network fetches).
   - Update [`Index::importable()`](/snek/src/lookup/antt.rs#L267-L292) so pinned `logic` and stdlib modules always take canonical priority over workspace/external re-exports (e.g. a workspace `pub from Rattle.core.specs.Unsafe.Slot use IsFull` at [`rattle/kuic_connection/specs/Lib.antt#L4`](/rattle/kuic_connection/specs/Lib.antt#L4) can never hijack `Rattle.core.specs...` as the emitted import path).

2. **Mirror Rattle's exact `specs/` + `lemmas/` overlay in `antt::Index`:**
   - Extend [`snek/src/lookup/antt.rs`](/snek/src/lookup/antt.rs#L66-L86) to index a crate's `specs/` at `Rattle.<crate_name>.specs` and overlay its `lemmas/` directory at `Rattle.<crate_name>.specs.Lemmas` (mirroring [`snek/src/plan.rs#L2318-L2340`](/snek/src/plan.rs#L2318-L2340)).
   - Exclude `ForTests.antt` and `ForTests/*` via `rattle_ir::modules::is_for_tests`, and never emit crate-private `proofs/` as cross-crate imports.
   - Index each crate's `.rt` contracts via [`snek/src/lookup/contracts.rs`](/snek/src/lookup/contracts.rs) alongside its AnTT specs/lemmas, honoring multi-root `crates = [...]` and `-` -> `_` module normalization from [`/quest/m9/multi-root-and-hyphenated-crates.md`](/quest/m9/multi-root-and-hyphenated-crates.md).

3. **Add `--crate <CRATE>` and `--workspace` modes with fail-closed `[external]` reading:**
   - **`--crate <CRATE>`** (mutually exclusive with `--workspace`): resolve `<CRATE>` via `Manifest`/`Repo`, compute its transitive `deps` chain (local workspace crates + pinned `[external]` deps), read external specs/lemmas/`.rt` files through [`snek/src/external.rs`](/snek/src/external.rs#L50-L88) blob-verified reads (failing closed if tampered, missing, or uncached/offline), and guarantee every emitted `from ... use ...` is genuinely importable by `<CRATE>`'s proofs.
   - **`--workspace`**: discover all local workspace crates strictly via `Manifest`/`Repo` (never raw directory globs) plus their `[external]` deps, index their `specs/`, `lemmas/`, and `.rt` contracts, and annotate each match with its owning crate in both human and `--json` output.

4. **Tests and verification (proven vs SMT-validated vs tested):**
   - Add unit/CLI tests covering `--crate` transitive scoping (excluding unrelated sibling crates), `--workspace` owning-crate annotations, `lemmas/` overlay at `Rattle.<crate>.specs.Lemmas`, `ForTests` and `proofs/` exclusion, canonical stdlib priority under workspace re-exports, hyphenated multi-root crate names, and fail-closed errors on unknown `--crate` or tampered/missing `[external]` blobs.
   - Extend [`rattle/test.sh`](/rattle/test.sh#L593-L606) with an AnTT importability test exercising `snek lookup --crate <CRATE>` on a real workspace crate with `specs/`, `lemmas/`, and an `[external]` dependency, verifying AnTT accepts every emitted import while keeping the existing >30,000 zero-dep bare `snek lookup` check green.
   - **Proven / SMT-validated:** unchanged (`snek lookup` discovery is advisory; the AnTT importability test confirms emitted imports typecheck under AnTT for the tested crate).
   - **Tested only:** crate/workspace/`[external]` discovery, overlay indexing, import ranking, CLI/JSON output, `rattle/test.sh`, and `just ci`.

## Required

- [Support multi-root crates patterns and hyphenated directories](/quest/m9/multi-root-and-hyphenated-crates.md) - resolves crates via multi-root `crates = [...]` and `-` -> `_` module normalization (open PR `#825`)

## Closes

- [Improve snek lookup with goal matching and workspace/external spec indexing](https://github.com/kixel-ai/snek/issues/840)

## Related

- [Add advisory --goal and --conclusion matching to snek lookup](/quest/m9/lookup-goal-and-conclusion-matching.md) - sibling `--goal`/`--conclusion` matching quest

## Hosts

- linux
- x86_64 - runs `snek` lookup tests, `rattle/test.sh` AnTT importability checks, and `just ci`
