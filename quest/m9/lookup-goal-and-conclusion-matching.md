# [S] Add advisory --goal and --conclusion matching to snek lookup

## Goal

Add advisory `--goal <TEXT|->` (accepting AnTT `⊢`/`|-` goal blocks and Rattle/`snek check` `goal ... : ...` blocks) and `--conclusion <PATTERN>` structural/alpha-normalized lemma search to [`snek lookup`](/snek/src/lookup.rs), with deterministic ranking, bounded input/parser limits, explicit fail-closed errors on empty, malformed, or ambiguous multi-goal input, and a versioned `--json` schema (`schema_version`).

Non-goals: porting third-party Node/MCP servers (`rattle-lemmas`/`maraca` MCP), adding tactic-recipe guessers or proof synthesis, adding external parser dependencies, indexing workspace or `[external]` crates (handled separately in [`/quest/m9/lookup-workspace-and-external-specs.md`](/quest/m9/lookup-workspace-and-external-specs.md)), or claiming any match is verified by AnTT beyond being an advisory candidate.

## Plan

Decided 2026-12-31 (orchestrator triage, `/quest-import` for [`#840`](https://github.com/kixel-ai/snek/issues/840)):
- ✅ Keep `snek lookup` zero-extra-dep Rust inside `snek/src/lookup/`, adding a bounded `snek/src/lookup/goal.rs` matcher for `--goal <TEXT|->` and `--conclusion <PATTERN>` with deterministic ranking, versioned `--json` output, and fail-closed rejection of empty, malformed, or multi-goal input (rejected: porting Node/MCP servers; adding heuristic tactic-recipe guessers; silently matching only the first goal of an ambiguous multi-goal paste).

Verified baseline on `main`:
- [`snek/src/lookup.rs`](/snek/src/lookup.rs#L28-L85), [`snek/src/lookup/antt.rs`](/snek/src/lookup/antt.rs#L22-L35), [`snek/src/lookup/contracts.rs`](/snek/src/lookup/contracts.rs#L1-L60), and [`snek/src/goals.rs`](/snek/src/goals.rs#L59-L120) already index pinned `logic/` + stdlib `specs/` + `.rt` contracts, track `Item.is_ruleset` and enclosing `Item.sections`, and emit verified `from ... use ...` imports.
- `Found` ([`snek/src/lookup.rs#L79-L85`](/snek/src/lookup.rs#L79-L85)) currently has no `schema_version` field, and `Lookup` ([`L29-L43`](/snek/src/lookup.rs#L29-L43)) matches only substring `WORD`s or `--rulesets`.

Implementation steps:

1. **Add bounded structural/alpha-normalized goal parser (`snek/src/lookup/goal.rs`):**
   - Implement a zero-extra-dependency, bounded parser (explicit byte-size and nesting-depth caps so hostile or huge pastes fail closed quickly instead of recursing unboundedly) that handles:
     - **AnTT goal blocks** (`primer-goals.md` §2.3): hypothesis context lines followed by `⊢` or `|-` and the goal claim.
     - **Rattle / `snek check` goal blocks** ([`snek/src/goals.rs#L59-L120`](/snek/src/goals.rs#L59-L120)): `known.*` lines plus `goal NAME, line N : CLAIM` blocks.
   - Fail closed with a crisp error on empty input, unparseable input, unbalanced delimiters, exceeded byte/depth limits, or ambiguous multi-goal blocks (telling the caller to pass one goal at a time so output ranking and JSON schema stay unambiguous and deterministic).
   - Split top-level arrows on **both** Unicode `→` and ASCII `->` while respecting balanced `()`, `{}`, `⦃⦄`, and `[]` (so higher-order arrows like `(A → B) → C` keep `C` as the conclusion).
   - Strip declaration binders and enclosing `Item.sections` (`mod ... where`) binders (including multi-name binders such as `(n m : ℕ)`), alpha-normalize bound variables consistently while preserving global heads, constructors, and operators (`≡`, `≤`, `<`, `↔`, `×`, `∷`, `++`, `∨₁`, `¬`), normalize Rattle record projections (`known.args.x`, `self.now`) cleanly, and extract `(conclusion_head, normalized_skeleton)`.

2. **Wire `--goal <TEXT|->` and `--conclusion <PATTERN>` into `snek/src/lookup.rs` and `snek/src/lookup/antt.rs`:**
   - Extend `Lookup` CLI args ([`snek/src/lookup.rs#L29-L43`](/snek/src/lookup.rs#L29-L43)) with `--goal <TEXT|->` (reading stdin when `-`, bounded) and `--conclusion <PATTERN>`, making positional `WORD`s optional filters when `--goal` or `--conclusion` is supplied and rejecting conflicting combinations cleanly.
   - Track non-theorem forms (`ruleset` and `instance` declarations in [`snek/src/lookup/antt.rs`](/snek/src/lookup/antt.rs#L10-L35)) and skip them when matching `--goal` or `--conclusion`.
   - Rank candidates deterministically (exact normalized conclusion match before structural head+shape match before head-only match) with a total tie-breaker `(rank, module, name, file, line)`. Preserve exit code `1` when zero matches are found.
   - Add `schema_version` (starting at `1`) to `Found` ([`snek/src/lookup.rs#L79-L85`](/snek/src/lookup.rs#L79-L85)) for `--json` consumers while keeping matches explicitly advisory.

3. **Tests and verification (proven vs SMT-validated vs tested):**
   - Add unit and CLI tests in `snek/src/lookup/test.rs` (and `snek/src/lookup/goal.rs`) covering:
     - Exact AnTT `⊢` and `|-` goal blocks and Rattle `goal NAME, line N : CLAIM` blocks (including `known.args.*` / `self.now` projections and stdin `-`).
     - Alpha-renaming invariance (bound variable names differ between goal and lemma) while rejecting mismatched global heads/operators.
     - Higher-order arrows `(A → B) → C` and multi-name enclosing `mod ... where` section binders `(n m : ℕ)`.
     - Skipping `ruleset` and `instance` items in `--goal`/`--conclusion` mode.
     - Fail-closed rejection of empty, malformed, unbalanced, over-limit, and multi-goal inputs.
     - Deterministic ranking/tie-breaking, exit code `1` on no match, and `--json` `schema_version`.
   - **Proven / SMT-validated:** unchanged (`snek lookup` is strictly advisory; candidate lemmas must still typecheck in AnTT when imported).
   - **Tested only:** `goal.rs` parser/normalizer, ranking, CLI flags, JSON schema, and `just ci`.

## Related

- [`kixel-ai/snek#840`](https://github.com/kixel-ai/snek/issues/840) - parent issue
- [Extend snek lookup with --crate and --workspace discovery](/quest/m9/lookup-workspace-and-external-specs.md) - sibling workspace and `[external]` indexing quest (owns `Closes #840`)

## Hosts

- linux
- x86_64 - runs `snek` lookup unit/CLI tests and `just ci`
