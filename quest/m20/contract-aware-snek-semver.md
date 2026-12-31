# [M] Add contract-aware semver classification to snek-semver and snek-release

## Goal

Consume `kixel-ai/rattle`'s complete, versioned canonical public-contract and trust-surface closure ([`kixel-ai/rattle#207`](https://github.com/kixel-ai/rattle/issues/207)) in [`snek-semver`](/snek-semver/src/lib.rs) and [`snek-release`](/snek-release/src/rattle.rs) with fail-closed `Unknown`/blocked classification for absent, pre-contract-schema, truncated, incomplete, or timed-out metadata, honoring per-crate stable feature sets ([`#819`](https://github.com/kixel-ai/snek/issues/819)) and opting into compiler-generated refinement proofs for changed contracts before removing `"AnTT contract expression bodies"` from `UNCHECKED`.

Non-goals: basing semver compatibility on `contract-list` v1 or a Rust source lexer (`querygraph/rat`), weakening `snek release plan`'s fast path with cross-crate caller re-proving (handled separately in [`/quest/m12/caller-proof-regression-checker.md`](/quest/m12/caller-proof-regression-checker.md)), removing `"AnTT contract expression bodies"` from `UNCHECKED` before the complete compiler-owned closure is enforced end-to-end, or claiming `snek-semver`/`snek-release` orchestration itself is proven.

## Plan

Decided 2026-12-31 (maintainer-filed [`#839`](https://github.com/kixel-ai/snek/issues/839) by `kixelated`, triaged via `/quest-import` under `decisions = "orchestrator"`):
- ✅ Supersede `m20`'s 2026-12-27 / 2026-12-28 initial-rollout deferral of AnTT contract-body diffing (recorded in [`quest/m20/README.md`](/quest/m20/README.md) when no compiler-owned contract closure existed) only once compiler-owned complete contract closure (`contract-list` v2) and compiler-generated contract refinement ([`kixel-ai/rattle#207`](https://github.com/kixel-ai/rattle/issues/207)) land AND downstream `snek release` adoption lifts `m20`'s 2026-12-30 feature freeze; keep `.rpkg` lean by storing the contract closure in a versioned, hash-attested sidecar beside `mir/rpkg.sha256` (respecting the 2026-12-27 decision against bloating `.rpkg` / `mirtext` schema), provide a clean first-release bootstrap path for pre-contract tags, update [`quest/m20/README.md`](/quest/m20/README.md)'s non-goal and decision log when implementing this quest (untouched in the import PR to avoid conflicting with open PR `#842`), and split reverse-dependent caller proof-regression checking into [`/quest/m12/caller-proof-regression-checker.md`](/quest/m12/caller-proof-regression-checker.md) (rejected: diffing contracts via `contract-list` v1 or a Rust source lexer; bloating `.rpkg` / `mirtext` with contract expressions; running full caller re-proofs inside `snek release plan`; silently treating missing or older-schema contract baselines as `Unchanged`; blocking every existing published crate's first contract-aware release without a bootstrap path).

Verified baseline on `main`:
- [`snek-semver/src/lib.rs`](/snek-semver/src/lib.rs#L16-L21) defines `Level` (`None`, `Additive`, `Breaking`) with no explicit `Unknown` variant, and [`L145`](/snek-semver/src/lib.rs#L145) explicitly lists `"AnTT contract expression bodies"` in `UNCHECKED`.
- `snek-semver` already checks dropping `#[total]` ([`L421-L435`](/snek-semver/src/lib.rs#L421-L435)), clause keyword additions/removals/starring (`clauses()` at [`L1130`](/snek-semver/src/lib.rs#L1130)), `extern "Rattle"` imports (`imports()` at [`L925`](/snek-semver/src/lib.rs#L925)), and `[rs.stand-ins]` (`diff_stand_ins()` at [`L1005`](/snek-semver/src/lib.rs#L1005)).
- [`snek-release/src/rattle.rs`](/snek-release/src/rattle.rs#L130-L141) short-circuits on `if old_hash == hash && was == is { continue; }` (which can skip `specs/*.antt`-only edits if the `.rpkg` hash did not cover contract closure) and skips `Baseline::OlderSchema { version }` with only a note instead of a fail-closed `Unknown`/blocked classification.

Implementation steps once `Waiting` and `Required` clear:

1. **Consume versioned compiler-owned contract closure (`kixel-ai/rattle#207`) via attested sidecar:**
   - Integrate the complete canonical public-contract and trust-surface closure (covering exported signatures, transitive `specs/*.antt`, `lemmas/*.antt`, `proofs/Impls*`, `specs/Allows.antt`, external-trait clauses, and non-Boolean/starred/IO/confinement clauses).
   - Store the versioned contract closure as a hash-attested sidecar beside `mir/rpkg.sha256` (e.g. `mir/contracts.sha256` pointing to content-addressed `mir-url` storage, respecting `quest/m20/README.md`'s 2026-12-27 decision against bloating `.rpkg` / `mirtext` schema; only consider an `.rpkg` schema bump if `kixel-ai/rattle#207` proves a sidecar cannot capture the closure, coordinated with [`/quest/m21/authenticated-proved-mir-handoff.md`](/quest/m21/authenticated-proved-mir-handoff.md)). Refuse version mismatch, hash mismatch, or truncation fail-closed.
   - Honor per-crate stable feature sets from [`/quest/m20/release-crate-exclusions-and-feature-sets.md`](/quest/m20/release-crate-exclusions-and-feature-sets.md) so contract diffing scopes accurately to the crate's published surface.

2. **Fail-closed `Level::Unknown`, bypass closure, and pre-contract baseline bootstrap in `snek-semver` and `snek-release`:**
   - Extend `snek_semver::Level` ([`snek-semver/src/lib.rs#L16-L21`](/snek-semver/src/lib.rs#L16-L21)) and [`snek-release/src/rattle.rs#L129-L141`](/snek-release/src/rattle.rs#L129-L141) so absent, pre-contract-schema (`Baseline::OlderSchema`), truncated, incomplete, or timed-out contract metadata classifies explicitly as `Unknown`/blocked — **never** `Level::None` / `Unchanged`.
   - Update the `old_hash == hash && was == is` fast path ([`snek-release/src/rattle.rs#L130-L133`](/snek-release/src/rattle.rs#L130-L133)) so `specs/*.antt`-only, `lemmas/*.antt`-only, `Allows.antt`-only, or trust-surface edits with unchanged MIR hashes are never skipped (compare both the MIR hash and the attested contract-closure hash).
   - **Pre-contract baseline bootstrap (for the first contract-aware release of already-published crates):**
     - **Automatic synthesis on proving hosts:** when a crate's last release tag predates the contract-closure sidecar, synthesize the baseline closure directly from that immutable tag's git tree using the pinned `kixel-ai/rattle` compiler (`rattle contract-list` v2), cache it under `~/.cache/snek/release/contracts/` keyed by `(tag_commit, rattle_commit)`, and run the normal fail-closed diff and refinement check against the candidate.
     - **Auditable per-crate one-release opt-in (when synthesis cannot run, e.g. on non-proving hosts or incompatible historical tags):** fail closed as `Unknown`/blocked by default, and allow an explicit version-pinned override (e.g. `[release.crates.<name>].bootstrap-contracts-from = "<baseline-version>"` or `--accept-pre-contract-baseline <crate>@<baseline-version>`) that waives **only** the missing contract closure for that exact prior tag version while keeping all `[release.policy]`, MIR signature, and `cargo-semver-checks` gates enforced, and fails closed automatically on any later baseline version if left in config.

3. **Compiler-generated contract refinement for changed contracts and `m20` README update:**
   - When the canonical contract closure of an exported item changes, classify structural incompatibilities immediately as `Breaking`, and invoke `kixel-ai/rattle#207`'s compiler-generated refinement prover on semantic contract-body diffs (weakened `requires` / strengthened `ensures` => compatible/non-breaking; strengthened `requires` / weakened `ensures` => `Breaking`; timeout/unproved/partial => `Unknown`/blocked).
   - Remove `"AnTT contract expression bodies"` from `UNCHECKED` ([`snek-semver/src/lib.rs#L145`](/snek-semver/src/lib.rs#L145)) **only** once the complete compiler-owned closure (including transitive `specs/*.antt`, `lemmas/*.antt`, `proofs/Impls*`, `specs/Allows.antt`, external-trait clauses, and non-Boolean/starred/IO/confinement clauses) is enforced end-to-end with zero silent skips.
   - Update [`quest/m20/README.md`](/quest/m20/README.md) in the implementation PR to remove the retired "diffing AnTT `requires`/`ensures` contract bodies" non-goal and record the decision superseding the 2026-12-27 deferral.

4. **Fixtures and verification (proven vs SMT-validated vs tested):**
   - Add mandatory positive and negative integration fixtures covering:
     - Changed `specs/*.antt` or `lemmas/*.antt` helper definition with identical `.rt` function headers and unchanged MIR hash (caught, never bypassed).
     - External inherited traits and macro/`cfg`-expanded contracts.
     - Vacuous, partial, or timed-out refinement proofs failing closed to `Unknown`/blocked.
     - Pre-contract baselines (`Baseline::OlderSchema` / missing sidecar) returning `Unknown` by default, succeeding via automatic tag-tree synthesis on proving hosts, and honoring exact-version bootstrap acknowledgement (failing closed if the pinned version does not match the actual baseline tag).
     - Compatible (weakened `requires` / strengthened `ensures`) vs incompatible (strengthened `requires` / weakened `ensures`) contract diffs.
   - **Proven (AnTT / 64-bit Rattle MIR):** compiler-generated contract refinement theorems checked by `kixel-ai/rattle#207` are Rattle/AnTT-proved.
   - **SMT-validated:** unchanged (`mir2llvm-tv` is untouched).
   - **Tested only:** `snek-semver`, `snek-release`, sidecar attestation/bootstrap adapters, feature-set scoping, and `just ci`.

## Waiting

- kixel-ai/rattle#207: complete canonical public-contract closure (`contract-list` v2) and compiler-generated contract refinement landed and adopted in `snek.toml`'s `[rattle].commit` pin. Check with `gh issue view 207 --repo kixel-ai/rattle --json state` and `rg '^commit = ' snek.toml`.
- moq-dev/moq#15066: downstream consumer adoption of `snek release` (`moq-dev/moq#15066` or `moq-dev/kodecs#942`) lifting `m20`'s 2026-12-30 feature freeze ([`quest/m20/README.md`](/quest/m20/README.md)). Check with `gh issue view 15066 --repo moq-dev/moq --json state` and `gh issue view 942 --repo moq-dev/kodecs --json state`.

## Required

- [Support per-crate release exclusions and semver feature sets in snek-release](/quest/m20/release-crate-exclusions-and-feature-sets.md) - per-crate stable feature sets (`#819`) that contract-aware semver must honor

## Closes

- [Make snek-semver contract-aware for Rattle AnTT specs](https://github.com/kixel-ai/snek/issues/839)

## Related

- [`kixel-ai/rattle#207`](https://github.com/kixel-ai/rattle/issues/207) - upstream compiler-owned contract closure and refinement prerequisite
- [`kixel-ai/snek#838`](https://github.com/kixel-ai/snek/issues/838) - shares compiler closure and `Allows.antt`/trust-surface diffing
- [Add standalone snek audit for compiler weak-contract checks and spec-freeze diffs](/quest/m12/snek-audit-compiler-contracts.md) - sibling contract audit consumer
- [Add opt-in cross-crate caller proof-regression checker](/quest/m12/caller-proof-regression-checker.md) - decoupled cross-crate caller proof-regression checker
- [Consume authenticated MirFile header and conditional verdict --mir from kixel-ai/rattle](/quest/m21/authenticated-proved-mir-handoff.md) - coordinate any future `.rpkg` schema bump

## Hosts

- linux
- x86_64 - runs compiler refinement fixtures, `snek-semver`/`snek-release` tests, and `just ci`
