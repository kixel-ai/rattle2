# [M] Add standalone snek audit for compiler weak-contract checks and spec-freeze diffs

## Goal

Add a standalone `snek audit` subcommand (strictly separate from `snek prove` and proven `snek_runner` proof steps) that runs pinned `kixel-ai/rattle` PR #52 compiler primitives (`rattle theorem --weak-contracts --diagnostic-format json` and fail-closed validated `rattle contract-list` v1) alongside git-based `--freeze-specs --against <ref>` checks over `specs/`, `lemmas/`, `proofs/Impls.antt` (`proofs/Impls/`), `specs/Allows.antt`, `proofs/Guarantee.antt`, and `.axioms`, reporting explicit `proved-weak` / `no-witness` / `changed` / `unknown` statuses with `--json` output, default advisory exit behavior, explicit policy flags (`--fail-on-weak`, `--freeze-specs`), and negative fixtures.

Non-goals: wiring `--weak-contracts` into `snek prove` or `rattle/snek_ledger`, porting an independent Rust AnTT evaluator/implication engine (`ProofGap/rattle-guard` `eval.rs`/`implies.rs`), synthesizing `.rt` wrapper crates in Rust text (`rattle-audit`/`rattle-couplet`), copying unlicensed third-party code (`po1onius/nanio`), reviving mutation-testing matrices, claiming weak-contract silence implies "strong", or implementing compiler-owned contract closure / refinement (`--prove`) / uniqueness (`--tight`/`--keep`) here (tracked in [`kixel-ai/rattle#207`](https://github.com/kixel-ai/rattle/issues/207)).

## Plan

Decided 2026-12-31 (orchestrator triage, `/quest-import` for [`#838`](https://github.com/kixel-ai/snek/issues/838)):
- ✅ Build a standalone `snek audit` command driving pinned `kixel-ai/rattle` PR #52 primitives (`--weak-contracts --diagnostic-format json` and validated `contract-list` v1) plus git-based `--freeze-specs --against <ref>` checks over `specs/`, `lemmas/`, `proofs/Impls*`, `specs/Allows.antt`, `proofs/Guarantee.antt`, and `.axioms`, with fail-closed validation, strict `proved-weak` vs `no-witness` vs `unknown` vs `changed` tier separation, and advisory-by-default exit codes gated by `--fail-on-weak` / `--freeze-specs` (rejected: wiring `--weak-contracts` into `snek prove` / `snek_ledger`; porting a Rust AnTT evaluator/implication checker; synthesizing `.rt` wrapper crates in Rust text; copying unlicensed code; reviving mutation matrices).

Verified baseline on `main`:
- [`snek.toml`](/snek.toml#L15) pins `[rattle].commit = "02de178b9799f273b1f11f84d6f565fd8d326263"`, predating `kixel-ai/rattle` PR #52 (`97cb6e22355df27ae912ef9bdeeab06002b8bee3`).
- [`rattle/snek_ledger/src/command.rt`](/rattle/snek_ledger/src/command.rt#L17-L62) and [`snek/src/ledger.rs`](/snek/src/ledger.rs#L451-L497) allowlist only proof flags and intentionally reject unapproved or advisory flags; [`snek/src/store.rs`](/snek/src/store.rs#L77-L90) (`Entry`) does not cache stderr across `State::Reused`, so advisory warnings printed during `snek prove` would vanish on cached runs while serial AnTT sub-projects would slow `snek prove`.
- [`snek/src/sandbox.rs`](/snek/src/sandbox.rs#L727-L731) (`finish`) concatenates `stdout` and `stderr` into one buffer, which corrupts machine-readable JSON diagnostics unless `snek audit` captures stdout separately from stderr.

Implementation steps once `Waiting` clears:

1. **Add standalone `snek audit` command and separate stdout/stderr runner:**
   - Add a `snek audit` subcommand (coordinating CLI subcommand/flag ergonomics with [`/quest/m12/caller-proof-regression-checker.md`](/quest/m12/caller-proof-regression-checker.md)) operating on specified crates or the workspace without altering `snek prove`, `rattle/snek_ledger`, or `rattle/snek_runner`.
   - Capture child `stdout` and `stderr` separately when invoking `rattle theorem --weak-contracts --diagnostic-format json` and `rattle contract-list` (never through `sandbox::finish`'s merged stream at [`snek/src/sandbox.rs#L727-L731`](/snek/src/sandbox.rs#L727-L731)), parsing JSON strictly and failing closed on malformed or unexpected output.
   - Emit structured `--json` output (with explicit schema version and per-item status) alongside concise human output.
   - Default to advisory exit code `0` for findings while failing non-zero on validation/tool errors; enforce policy failures only when explicitly requested via `--fail-on-weak` or `--freeze-specs`. Under `--fail-on-weak`, `no-witness` passes while both `proved-weak` and `unknown` fail closed (never silently downgrading timeouts, errors, or incomplete/skipped checks to passing).

2. **Surface compiler `--weak-contracts` witnesses with honest `proved-weak` / `no-witness` / `unknown` semantics:**
   - **`proved-weak`**: positive compiler witnesses (`NeverMet` / `AnyResult`) — AnTT-proved vacuity or tautology witness; fails `--fail-on-weak`.
   - **`no-witness`**: `rattle theorem --weak-contracts` completed cleanly within budget with no weakness witness emitted — **advisory/tested only**, never labeled `"strong"` or `"proved-non-vacuous"` (and noting explicitly in docs/JSON that until [`kixel-ai/rattle#207`](https://github.com/kixel-ai/rattle/issues/207) emits per-item `Unknown` events for compiler-skipped constructs such as Rattle's `weak.rt:73` / `statements/src/functions.rt:421-550`, absence of a witness does not certify non-vacuity); passes `--fail-on-weak`.
   - **`unknown`**: timeouts, parser/checker refusals, non-zero tool errors, malformed JSON, incomplete `contract-list` v1 payloads, and (once [`kixel-ai/rattle#207`](https://github.com/kixel-ai/rattle/issues/207) lands) explicit compiler `Unknown`/skipped diagnostics — fails closed under strict flags (`--fail-on-weak`, `--freeze-specs`).

3. **Validate `rattle contract-list` v1 fail-closed and add `--freeze-specs --against <ref>`:**
   - Parse and validate `rattle contract-list` v1 output fail-closed: require exact `version == 1`, require the `contracts-finished` trailer matching exact `(types, functions, clauses)` counts, reject truncated `..` types, and require `clauses_complete: true` — any missing trailer, count mismatch, schema mismatch, truncation, or `clauses_complete: false` fails closed to `unknown` / error rather than reporting "unchanged".
   - Implement `--freeze-specs --against <ref>` using git diffs/tree reads across the crate and its transitive dependencies for the full contract-defining AnTT/axiom surface (mirroring `specs()` in [`snek/src/plan.rs#L2305-L2340`](/snek/src/plan.rs#L2305-L2340)): `specs/`, `lemmas/` (which define abbreviations/predicates referenced by contracts, e.g. `EndsBorrows` in [`rattle/ffi_runtime/lemmas/Logs.antt#L54`](/rattle/ffi_runtime/lemmas/Logs.antt#L54) used by [`rattle/ffi_cases/specs/Claims.antt#L30`](/rattle/ffi_cases/specs/Claims.antt#L30)), `proofs/Impls.antt` / `proofs/Impls/`, `specs/Allows.antt`, `proofs/Guarantee.antt`, and `.axioms`, plus validated `contract-list` v1 diffs, surfacing `changed` (with exact file/item attribution) whenever any of those files change even if `.rt` headers are unchanged.

4. **Negative fixtures and verification (proven vs SMT-validated vs tested):**
   - Add automated tests and negative fixtures covering:
     - Vacuous `requires` (`NeverMet`) and tautological `ensures` (`AnyResult`) reported as `proved-weak` and failing under `--fail-on-weak`.
     - Healthy sound crate and valid non-functional / multi-outcome contracts reported as `no-witness` (never `"strong"`) and passing under `--fail-on-weak`.
     - Timeouts, checker errors, malformed JSON, and explicit compiler `Unknown` diagnostics reported as `unknown` and failing closed under `--fail-on-weak`.
     - Hidden `specs/`, `lemmas/`, `proofs/Impls.antt`, `specs/Allows.antt`, `proofs/Guarantee.antt`, and `.axioms` edits with unchanged `.rt` headers caught as `changed` by `--freeze-specs --against <ref>`.
     - Malformed/incomplete `contract-list` v1 payloads (`clauses_complete: false`, truncated `..` types, missing or mismatched `contracts-finished` trailer, wrong schema `version`) failing closed.
   - **Proven (AnTT / 64-bit Rattle MIR):** only positive `--weak-contracts` witnesses (`NeverMet` / `AnyResult`) are AnTT-proved (`proved-weak`).
   - **SMT-validated:** unchanged (`mir2llvm-tv` is untouched).
   - **Tested only:** `no-witness` / `unknown` classification, `contract-list` v1 validation and diffs, `--freeze-specs` (`specs/`, `lemmas/`, `proofs/Impls*`, `Allows.antt`, `Guarantee.antt`, `.axioms`) git diffs, JSON parsing, CLI policy flags, and `just ci`.

## Waiting

- kixel-ai/snek: `[rattle].commit` in `snek.toml` bumped to `kixel-ai/rattle` commit `>= 97cb6e22355df27ae912ef9bdeeab06002b8bee3` (PR #52) with rebuilt 3-platform `stdlib` bundles (coordinated with [`/quest/m21/authenticated-proved-mir-handoff.md`](/quest/m21/authenticated-proved-mir-handoff.md) and [`/quest/m19/wire-antt-solver-in-stdlib.md`](/quest/m19/wire-antt-solver-in-stdlib.md)). Check with `rg '^commit = ' snek.toml`.

## Closes

- [Add snek audit for weak-contract detection and spec-freeze checking](https://github.com/kixel-ai/snek/issues/838)

## Related

- [`kixel-ai/rattle#207`](https://github.com/kixel-ai/rattle/issues/207) - compiler-owned `contract-list` v2 spec-closure, refinement (`--prove`), uniqueness (`--tight`/`--keep`), and explicit `--weak-contracts` `Unknown` reporting
- [`kixel-ai/snek#839`](https://github.com/kixel-ai/snek/issues/839) - shares compiler-owned contract closure and refinement prerequisites
- [Lock permanent snek runtime and kernel guarantees with Allows.antt and Guarantee.antt](/quest/m12/allows-and-guarantee-permanent-crates.md) - sibling `Allows.antt`/`Guarantee.antt` locking
- [Add opt-in cross-crate caller proof-regression checker](/quest/m12/caller-proof-regression-checker.md) - coordinate audit CLI subcommand and flag surface
- [Add contract-aware semver classification to snek-semver and snek-release](/quest/m20/contract-aware-snek-semver.md) - downstream semver consumer of compiler contract closure
- [Consume authenticated MirFile header and conditional verdict --mir from kixel-ai/rattle](/quest/m21/authenticated-proved-mir-handoff.md) - coordinates the next `[rattle].commit` pin bump
- [Wire antt/lib/solver into snek stdlib bundle](/quest/m19/wire-antt-solver-in-stdlib.md) - coordinates 3-platform `stdlib` bundle rebuild

## Hosts

- linux
- x86_64 - runs `snek audit` against pinned Rattle compiler primitives and `just ci`
- aarch64 - verifies ARM64 `snek audit` parity and `just ci`
