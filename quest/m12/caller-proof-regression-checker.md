# [M] Add opt-in cross-crate caller proof-regression checker

## Goal

Add an opt-in cross-crate caller proof-regression checker (strictly separate from `snek release plan`'s fast path and distinct from [`/quest/m19/release-proof-canary.md`](/quest/m19/release-proof-canary.md)) that discovers reverse-dependent Rattle crates from the baseline revision using `snek`'s manifest graph (plus optional explicitly passed local downstream checkouts such as `moq` or `kodecs`), proves the **unmodified baseline caller sources** against both the baseline library revision and the transplanted candidate library revision via `snek`'s proving engine, and pinpoints broken hand-proof sites with structured `--json` attribution even when open-goal counts remain zero.

Non-goals: running caller re-proving inside `snek release plan` (which must stay millisecond/second fast and work on non-proving hosts such as Windows and x86-64 macOS), porting `rattle-foundation/rattle`'s Python `callers.py` verbatim, replacing `snek-semver`'s input-side contract diffing ([`/quest/m20/contract-aware-snek-semver.md`](/quest/m20/contract-aware-snek-semver.md)), or claiming discovery/revision-comparison plumbing itself is proven.

## Plan

Decided 2026-12-31 (orchestrator triage, `/quest-import` for [`#839`](https://github.com/kixel-ai/snek/issues/839)):
- ✅ Split cross-crate caller proof-regression checking out of `snek-semver` into an opt-in `m12` Rust tool built directly on `snek`'s manifest graph (`affected.rs`, `chains.rs`) and proving engine, coordinating its CLI entry point with `snek audit` (`#838`) while keeping `snek release plan` fast and non-proving-host compatible (rejected: wiring caller re-proving into `snek release plan`; porting external Python `callers.py` scripts verbatim).

Verified baseline on `main`:
- [`snek/src/affected.rs`](/snek/src/affected.rs#L94-L133) (`folders`) and [`snek/src/chains.rs`](/snek/src/chains.rs#L59-L119) (`Crates::chain`, `library_chain`, `chains`) already compute crate dependency chains and reverse-dependent kept crates from `Manifest`.
- [`snek/src/goals.rs`](/snek/src/goals.rs#L59-L120) already parses Rattle/AnTT diagnostic blocks (`file`, `fn`, `goal`, `line`, `claim`, `source_line`, `hypotheses`), which can attribute both open goals and non-goal proof failures (`type mismatch`, missing lemma/clause, failed tactic/step with zero open goals).

Implementation steps:

1. **Discover baseline reverse-dependent Rattle crates from `Manifest` (and optional external checkouts):**
   - Reuse `snek`'s existing manifest graph (`affected.rs` / `chains.rs`) on the **baseline revision** (`--against <ref>`) to compute the deterministic set of reverse-dependent crates (both library and program crates) for one or more target library crates.
   - Default discovery is strictly offline and scoped to the local workspace checkout; also accept optional `--caller-repo <PATH>` flags pointing at local checkouts of downstream repositories (e.g. `moq` or `kodecs` pinned via `[external]` to this repo) so cross-repo caller regressions can be tested locally or in release canaries without hidden network fetches.
   - Coordinate the CLI surface cleanly with [`/quest/m12/snek-audit-compiler-contracts.md`](/quest/m12/snek-audit-compiler-contracts.md) (e.g. `snek audit callers` or a dedicated opt-in mode) so `snek release plan` never invokes proving and remains usable on Windows and x86-64 macOS.
   - Fail closed on non-proving hosts with an explicit diagnostic explaining that caller proof-regression checking requires a proving host (`x86_64-linux`, `aarch64-linux`, or `aarch64-darwin`).

2. **Prove unmodified baseline caller sources against baseline vs transplanted candidate library:**
   - **Critical invariant (never compare self-consistent trees):** extract the caller crates' sources (`src/`, `specs/`, `lemmas/`, `proofs/`) from the **baseline revision** (or `--caller-repo` checkout) and hold them **frozen**, proving those exact baseline callers twice in isolated staging worktrees:
     1. Against the **baseline** library crate(s) (`--against <ref>`), establishing baseline proof status;
     2. Against the **candidate** library crate(s) transplanted into the baseline dependency graph (replacing only the target library crate(s) and their internal dependencies with the candidate revision while leaving every caller untouched).
   - This catches breaking library changes even when the candidate PR updated all in-repo callers in the same commit (which proving each revision's own self-consistent tree would miss).
   - Reuse `snek`'s content-addressed proof store safely so unchanged dependency steps stay cached while modified library interfaces re-check cleanly, and classify each caller deterministically: `pass` (baseline callers pass on both), `regressed` (passed on baseline library, fails on candidate library), `still-failing` (failed on both, distinguishing new failure sites from pre-existing ones), or `fixed`.

3. **Pinpoint broken hand-proof sites even at zero open goals:**
   - Parse both open-goal failures (via [`snek/src/goals.rs`](/snek/src/goals.rs)) and non-goal AnTT/Rattle hand-proof failures (type errors, mismatched proof obligations, broken `proofs/*.antt` lines where the open-goal count is `0`) so callers whose hand proofs break without emitting an open goal are still attributed to exact `(crate, file, line, fn/theorem, error)` sites.
   - Emit machine-readable `--json` output (with explicit schema version, baseline/candidate refs, affected caller list, per-caller status, and exact regression sites) alongside terse human diagnostics.

4. **Tests and verification (proven vs SMT-validated vs tested):**
   - Add integration tests exercising a local two-crate fixture (library + caller with hand proof) across revisions covering:
     - Caller passes on baseline and still passes after a compatible library edit.
     - Candidate revision changes a library lemma's shape **and** updates the in-repo caller in the same commit so both trees pass individually, yet baseline caller proofs break in `proofs/*.antt` with **zero open goals** against the candidate library — checker proves the frozen baseline caller against the candidate library, classifies `regressed`, and pinpoints the exact file and line.
     - Caller breaks with an open goal — checker pinpoints the goal and source line.
     - Unrelated crates outside the reverse-dependency closure are not spuriously re-proved.
   - **Proven (64-bit Rattle MIR):** re-proved 64-bit MIR of reverse-dependent callers is **proven** by Rattle/AnTT (under each crate's own `Allows.antt` / `.axioms` trust boundary).
   - **SMT-validated:** unchanged (`mir2llvm-tv` is untouched).
   - **Tested only:** reverse-dependency discovery, git revision checkout/comparison, zero-open-goal diagnostic attribution, JSON output, and `just ci`.

## Related

- [`kixel-ai/snek#839`](https://github.com/kixel-ai/snek/issues/839) - split from contract-aware `snek-semver`
- [`kixel-ai/snek#838`](https://github.com/kixel-ai/snek/issues/838) - coordinate CLI entry point with `snek audit`
- [Add standalone snek audit for compiler weak-contract checks and spec-freeze diffs](/quest/m12/snek-audit-compiler-contracts.md) - sibling verification CLI surface
- [Add contract-aware semver classification to snek-semver and snek-release](/quest/m20/contract-aware-snek-semver.md) - fast-path release semver counterpart
- [Proof-canary snek release archives on self-hosted runners before promoting --latest](/quest/m19/release-proof-canary.md) - distinct release-archive canary (tests release tarballs rather than library-revision caller regressions)

## Hosts

- linux
- x86_64 - proves caller regression fixtures via `snek` and runs `just ci`
- aarch64 - verifies ARM64 proving parity and `just ci`
