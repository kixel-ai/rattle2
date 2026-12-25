# [M] Split README.md into per-crate docs and generate the proven catalog

## Goal

Split the 545 KB [`README.md`](/README.md) into per-crate `rattle/<crate>/README.md` files and topic pages under `docs/`, keeping root [`README.md`](/README.md) concise (~150 lines) with its "What is proven, and what is only tested" table generated and checked from those files and committed crate metadata (`snek.toml`, `mir/program.sha256`, `.axioms`), with zero broken internal links and no schema changes to `snek.toml` or [`rattle/snek_manifest`](/rattle/snek_manifest).

Non-goals: rewriting prose content beyond fixing verified scope inaccuracies, or adding prose fields to `snek.toml`.

## Plan

Decided 2026-12-25: ✅ per-crate `rattle/<crate>/README.md` plus `docs/*.md` for cross-cutting topics, with root `README.md`'s proven/tested table assembled and checked from committed files only (rejected: topic-only `docs/*.md` keeping crate folders doc-free; keeping a manually edited slim root `README.md`).

- **Per-crate and topic split:**
  - Move each crate's section from root [`README.md`](/README.md) into `rattle/<crate>/README.md` so parallel PRs never collide on one god-file and crate docs travel cleanly with the folder during graduation ([`graduate`](/quest/m9/graduate/README.md)).
  - Move cross-cutting architecture, translator, FFI, and development sections (`mir2rs`, `mir2js`, `mir2llvm`, `snek ffi`, `wasm2lean`, testing, development workflow) into focused `docs/*.md` files.
  - Keep root [`README.md`](/README.md) to the overview, quickstart, link index, and the generated "What is proven, and what is only tested" table.
- **Generated and checked proven/tested table (host-independent):**
  - Define a lightweight marker block (e.g., `<!-- proven -->` ... `<!-- /proven -->` markdown table rows) inside each `rattle/<crate>/README.md` and relevant `docs/*.md` so `snek.toml` and proven [`rattle/snek_manifest`](/rattle/snek_manifest) stay untouched.
  - Add a small generator/checker (wired into `just docs` and a fast `quest.toml` gate check) that reads committed files only — never `snek status`, which refuses non-x86-64 hosts (`azure-arm`, macOS) and depends on local cache state — assembles root [`README.md`](/README.md)'s table in deterministic order, verifies every translated or proven crate declared in `rattle/**/snek.toml` (`mir/program.sha256`, `[foreign]`, `.axioms`) is represented with matching standing (proven vs conditional axioms vs tested-only), and fails if root [`README.md`](/README.md) is out of date.
- **Link migration:**
  - Rewrite all ~155 `README.md#...` links across `quest/`, `rattle/*.md`, `AGENTS.md`, and `.agents/` to their new `rattle/<crate>/README.md` or `docs/*.md` targets, and verify zero broken links with `quest check`.

## Related

- [Graduate proven crates into owning repositories](/quest/m9/graduate/README.md) - per-crate `README.md` moves cleanly with graduated crates
