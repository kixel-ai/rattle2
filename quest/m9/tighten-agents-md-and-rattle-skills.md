# [S] Tighten AGENTS.md and clean up Rattle/AnTT skills

## Goal

Cut ~60% of always-loaded prose from [`/AGENTS.md`](/AGENTS.md) (~687 words → ~270 words) by deleting rules enforced mechanically by CI guards ([`/quest/m9/enforce-repo-hygiene-and-quest-toml-guards.md`](/quest/m9/enforce-repo-hygiene-and-quest-toml-guards.md)), deduplicating global rules and stateful roadmap/CLI trivia, retaining only non-mechanizable engineering principles backed by recent PR reviews and transcripts, and cleaning minor stale items in [`/.agents/skills/rattle/`](/.agents/skills/rattle/SKILL.md) and [`/.agents/skills/antt/`](/.agents/skills/antt/SKILL.md).

Non-goals: keeping or adding prose rules for checks that CI enforces mechanically (shadow ports, `#![dialect(Rust)]`, `quest.toml` paths/caching/schema, `docs/catalog.py` links/marks), rewriting the core content of `rattle/SKILL.md` or `antt/SKILL.md` (transcripts confirm agents actively load and follow them), modifying `.claude/skills/quest-*` stubs managed by `quest`, or trimming non-rule docs (handled independently in [`/quest/m9/trim-rattle-guide-and-fix-stale-context-docs.md`](/quest/m9/trim-rattle-guide-and-fix-stale-context-docs.md)).

## Plan

Decided 2026-12-31 (orchestrator, `/quest-plan` context audit + user direction to replace prose with mechanical guards):
- ✅ Gate this quest on [`/quest/m9/enforce-repo-hygiene-and-quest-toml-guards.md`](/quest/m9/enforce-repo-hygiene-and-quest-toml-guards.md) so prose rules are deleted from `AGENTS.md` only after their mechanical guards are live, and keep only genuinely non-mechanizable engineering principles in `AGENTS.md` (rejected: adding prose `quest.toml`/`catalog.py`/`dialect(Rust)` rules to `AGENTS.md`; editing `AGENTS.md` inline without maintainer agreement).

1. **Delete from [`/AGENTS.md`](/AGENTS.md) (now mechanically guarded, global-duplicated, or stateful):**
   - **Mechanically guarded rules (delete once `enforce-repo-hygiene-and-quest-toml-guards` lands):** verbose `No new shadow ports in snek` prose (`line 30`, keeping one short sentence for arbitrary unprefixed names no prefix/oracle check can catch), verbose `Catalog & links` prose (`line 32`, keeping a brief `<!-- proven -->` + `just docs` marker reminder so agents know the syntax before hitting `[tests.docs]`, and keeping `**Proven**` tier discipline intact regardless of PR [`#842`](https://github.com/kixel-ai/snek/pull/842)'s `harden-catalog-and-quest-paths-gates` timing), and any prose rules for `#![dialect(Rust)]` or `quest.toml` `paths`/`cache`/`flake.lock` schema.
   - **Global-rule duplicates (`lines 8, 10`):** generic rewrite/no-compat-shim and LLM-first boilerplate already in global `AGENTS.md` (retain only the repo-specific delta: explicit FFI conversion/copy costs, `--json` diagnostics, and filing breaking-change issues on `moq-dev/moq`, `moq-dev/kodecs`, `moq-dev/metrics`).
   - **Stateful roadmap & CLI trivia (`lines 9, 13-17, 23`):** hardcoded `quest/m19/`, `3237c149`, and the 5-item current fork bottleneck list; recipe enumerations in `# Architecture` (which already drifted by omitting PR `#672`'s opt-in x86-64 hosted LLVM path); and the Rattle loop bullet already duplicated in `rattle/SKILL.md`.
   - **105 KB upfront reading mandate (`line 21`):** transcripts show `.rt`-editing agents load `rattle/SKILL.md` and `antt/SKILL.md` and skip `rattle/GUIDE.md` and `references/features.md`; trigger only the two skills (which route to `GUIDE.md` and `references/` on demand).
2. **Keep & sharpen only non-mechanizable principles in [`/AGENTS.md`](/AGENTS.md) (~270 words total):**
   - **Three verification tiers & `conditional` claims:** strictly separate Rattle 64-bit MIR proofs, `mir2llvm-tv` pre-`opt` SMT validation, tested-only layers, and axiom-naming `conditional` claims.
   - **Fail closed; one source of truth across layers; falsifiable verification:** refuse invalid/unsupported inputs by name; share surface/ABI/layout classification across `rattle-lower`, `mir2rs`, `mir2llvm`, `mir2llvm-tv`, `snek-ffi`, and `snek-semver` instead of duplicating parallel tables (PRs `#799`, `#801`, `#803`, `#825`, `#832`); check every translated function against Rattle's interpreter (`mir/cases.txt`) and verify every new guard or negative control fails on valid broken inputs, not malformed IR or substring checks (PRs `#709`, `#806`, `#832`, `#837`).
   - **Own `kixel-ai/rattle` + downstream breaks + sandboxing:** fix/track compiler/stdlib/AnTT ceilings in `kixel-ai/rattle`; explicit binding copies + `--json` + file issues on `moq-dev/{moq,kodecs,metrics}` on contract breaks; 1-line staged-dir vs `rattle/sandbox.sh` `bwrap` boundary.
   - **2-line `# Architecture` crate map** (`mirtext` → `rattle-ir` → `rattle-lower` → `mir2llvm`/`mir2rs`/`x86-model`, plus `snek_runner`, `mir2llvm-tv`, fuzzers, `snek-release`/`snek-semver`; run `just` for recipes).
   - **2-line `# Writing Rattle & AnTT`:** no training data on Rattle — load `rattle` and `antt` skills before editing `.rt`/`.antt`; lock permanent runtime/kernel crates with `specs/Allows.antt` and `proofs/Guarantee.antt`.
   - **4-line `# Development`:** `just fix`, diff-scoped `just ci` (`--all` for shared toolchain/infra sweeps), `just mir --upload CRATE` after editing `rattle/` (updating `rattle/<crate>/mir/` and uploading to `snek.toml`'s `mir-url`), 1-sentence reminder that `rattle/` holds only permanent toolchain/runtime/fixture crates (no new shadow ports) and crate/topic claims belong between `<!-- proven -->` marks checked by `just docs`, plus the `quest context` line.
3. **Clean up minor stale items in Rattle/AnTT skills:**
   - [`/.agents/skills/rattle/SKILL.md`](/.agents/skills/rattle/SKILL.md) (`line 30`): replace hardcoded `just on azure-x64 check CRATE` with `just on <host> check CRATE`.
   - [`/.agents/skills/rattle/references/features.md`](/.agents/skills/rattle/references/features.md) (`line 113`): mark `#![dialect(Rust)]` as legacy/allowlisted-only per [`/VISION.md`](/VISION.md).
   - [`/.agents/skills/antt/SKILL.md`](/.agents/skills/antt/SKILL.md) (`line 192`): replace the stateful `$A/lib/solver` pin caveat with a brief link to `kixel-ai/rattle#89`.
   - Update stale `rattle2` wording in [`/.agents/skills/rattle/NOTICE`](/.agents/skills/rattle/NOTICE), [`/.agents/skills/antt/NOTICE`](/.agents/skills/antt/NOTICE), [`/.agents/skills/rattle/references/errors.md`](/.agents/skills/rattle/references/errors.md), and [`/.agents/skills/rattle/references/large.md`](/.agents/skills/rattle/references/large.md) (keeping attribution and Apache-2.0 notices intact).
   - Confirm `.claude/skills/rattle` and `.claude/skills/antt` symlinks stay valid.
4. **Verify (tested only):** Run `just docs`, `just fix`, and `just ci`.

## Required

- [Replace prose repo-hygiene and quest.toml rules with mechanical CI guards](/quest/m9/enforce-repo-hygiene-and-quest-toml-guards.md) - mechanical guards must be live before deleting the corresponding prose rules from `AGENTS.md`

## Waiting

- Maintainer: Approve trimming [`/AGENTS.md`](/AGENTS.md) (~687 → ~270 words, replacing enforceable prose with mechanical CI guards) and cleaning [`/.agents/skills/{rattle,antt}`](/.agents/skills/rattle/SKILL.md) as scoped above (changing agent rules and skills requires maintainer agreement).
  - Approve both the ~270-word `AGENTS.md` rewrite and the minor skill cleanups (Recommended) - cuts ~60% always-loaded tokens by moving enforceable rules into CI guards and keeping only high-signal engineering judgment
  - Approve `AGENTS.md` edits only and leave `.agents/skills/{rattle,antt}` untouched - minimizes diff against upstream-adapted skills while cutting base-context bloat
  - Drop this quest - keeps current `AGENTS.md` and skills unchanged even after the mechanical guards land

## Related

- [Trim rattle/GUIDE.md and fix stale context docs](/quest/m9/trim-rattle-guide-and-fix-stale-context-docs.md) - companion non-rule documentation and guide cleanup
