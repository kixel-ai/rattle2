# [M] Isolate ForTests.antt from production proofs and mir/sources.sha256

## Goal

Exclude `ForTests.antt` (and `*/ForTests/*.antt`, matching Rattle's `prover::is_for_tests`) from production (`is_tested == false`) proof step inputs and `mir/sources.sha256` across [`snek/src/plan.rs`](/snek/src/plan.rs), [`snek/src/repo.rs`](/snek/src/repo.rs), and proven [`rattle/snek_plan`](/rattle/snek_plan), so editing test-only proofs leaves production MIR, verdicts, and committed source hashes byte-identical while keeping `snek prove --tests` green.

Non-goals:
- Moving `[rs].interpreted` / `cases.rt` harnesses out of `mir/rpkg.zst` via `ForTests.antt` or `snek prove --tests` (`rattle verdict --mir` runs with `Tests::Erased` and erases `#[cfg(test)]`; consumers keeping `cases.rt` out of production library crates already have `src/lib.rt` + `src/main.rt` isolated by `of_program`/`program-deps` or a sibling `*_cases` crate).
- Wiring Rattle's `tools/stack-depth` for `[rs]`/`wasm32` (premise mismatch: it parses Rattle's x86-64 baseline prologues and does not apply to `rustc` or `wasm32`; native x86-64 integration remains deferred in [`/quest/m9/llm-skills-guide-and-lookup-rulesets.md`](/quest/m9/llm-skills-guide-and-lookup-rulesets.md)).
- Wrapping `antt report` / `antt info` before upstream [`kixel-ai/rattle#90`](https://github.com/kixel-ai/rattle/issues/90) exists.

## Plan

Decided 2026-12-28 (maintainer, `/quest-import` for [`#662`](https://github.com/kixel-ai/snek/issues/662)):
- ✅ Split #662: plan `ForTests.antt` production-input & `mir/sources.sha256` isolation ONLY (reversing PR #660's deferral now that `moq-dev/kodecs` and `moq-dev/metrics` supply real consumers), drop `tools/stack-depth` for `[rs]`/`wasm32`, and defer `antt report`/`info` to [`kixel-ai/rattle#90`](https://github.com/kixel-ai/rattle/issues/90) without a `snek` quest (rejected: bundling all 3 items; adding a `mir2rs` feature to hide `[rs].interpreted` harnesses in the same quest; opening a speculative `Waiting` quest for `kixel-ai/rattle#90`; closing #662).

Verified baseline on `main`:
- `snek prove --tests <lib>` (`Mode::Tests`, `Role::Tested`) already passes `--tests` to Rattle ([`snek/src/plan.rs`](/snek/src/plan.rs#L642)), and Rattle already skips `ForTests.antt` when `Tests::Erased` (`compiler/cli/rattle/src/sources.rt`, where `prover::is_for_tests` matches any path component equal to `"ForTests"` after stripping `.antt`, i.e., `ForTests.antt` or `.../ForTests/.../*.antt` under `specs/`, `lemmas/`, or `proofs/`).
- Three places in `snek` still include `ForTests.antt` in production (`Role::Library`/`Role::Program`, `is_tested == false`) step inputs, CLI args, and `mir/sources.sha256`, causing spurious proof invalidations and dirty `mir/sources.sha256` hashes whenever a test-only proof changes.

Implementation steps:

1. **Define exact `is_for_tests` predicate matching Rattle's `prover::is_for_tests`:**
   - Match any `/`-separated path component whose value (after stripping a trailing `.antt` suffix on the final component) equals `"ForTests"` (e.g., `proofs/ForTests.antt`, `proofs/ForTests/Helper.antt`, `proofs/sub/ForTests.antt`, `specs/ForTests.antt`, `lemmas/ForTests/L.antt`), while **not** matching partial names like `ForTestsExtra.antt` or `MyForTests.antt`.

2. **Exclude `ForTests` files on production builds in [`snek/src/plan.rs`](/snek/src/plan.rs):**
   - Pass `is_tested: bool` (`role == Role::Tested`) to `specs()` ([`L2271`](/snek/src/plan.rs#L2271)), `sees_specs()` ([`L2282`](/snek/src/plan.rs#L2282)), `proofs()` ([`L2290`](/snek/src/plan.rs#L2290)), and the `draft.sees(&at(it), it.below("proofs"))` calls in `Plan::plan()` ([`L1026`](/snek/src/plan.rs#L1026)), `Plan::prove()` ([`L1101`](/snek/src/plan.rs#L1101)), and `Plan::trial()` ([`L2066`](/snek/src/plan.rs#L2066)):
     - When `!is_tested`, omit every file where `is_for_tests(path)` holds from both `--antt`/`--spec` CLI arguments and sandbox `inputs`.
     - When `is_tested` (`Role::Tested`), keep all `ForTests` files in both CLI arguments and sandbox `inputs` so `snek prove --tests` detects and proves edits to them.
     - Confirm `Mode::Trial` behavior: production trials (`is_tested == false`) match production `theorem`, so `ForTests.antt` does not invalidate or leak into production trials.

3. **Mirror the exact exclusion in proven [`rattle/snek_plan`](/rattle/snek_plan) (and re-prove dependent kernel crates):**
   - Add `is_for_tests(path: &[u8]) -> bool` (and its spec in [`rattle/snek_plan/specs/Crates.antt`](/rattle/snek_plan/specs/Crates.antt)) in [`rattle/snek_plan/src/crates.rt`](/rattle/snek_plan/src/crates.rt#L85), updating `is_there` (or adding an explicit `is_visible(file, as_program, is_tested)` helper) so `see()` and `name()` in [`rattle/snek_plan/src/steps.rt`](/rattle/snek_plan/src/steps.rt#L231) filter out `is_for_tests(&file.path)` whenever `!it.is_tested` (note that `is_chain` in [`rattle/snek_plan/src/covers.rt`](/rattle/snek_plan/src/covers.rt#L368) already requires `!one.is_tested` on all proved claims).
   - Update [`rattle/snek_plan/specs/Steps.antt`](/rattle/snek_plan/specs/Steps.antt), `rattle/snek_plan/proofs/*`, and [`rattle/snek_plan/cases.py`](/rattle/snek_plan/cases.py) so `snek_plan`'s proofs close and `snek/src/plan.rs` stays in exact parity with `snek_plan` (re-proving `rattle/snek_plan`, `rattle/snek_builds`, `rattle/snek_standing`, and `rattle/snek_runner`).

4. **Exclude `ForTests` files from production `mir/sources.sha256` in [`snek/src/repo.rs`](/snek/src/repo.rs):**
   - Update `is_source` inside `Sources::lines()` ([`snek/src/repo.rs`](/snek/src/repo.rs#L742)) to return `false` whenever `is_for_tests(part)` holds (for both the target program crate and its library dependencies), so editing `proofs/ForTests.antt` or `proofs/ForTests/*.antt` never dirties `mir/sources.sha256`.
   - Confirm no external/bundled crate source-listing helper re-includes `ForTests` files into production `sources.sha256`.

5. **Verification (proven vs tested):**
   - **Proven (64-bit Rattle MIR):** re-proved `rattle/snek_plan`, `rattle/snek_builds`, `rattle/snek_standing`, and `rattle/snek_runner` (conditional on its 6 C axioms in `rattle/snek_runner/snek_runner.verdict.axioms`) via `just prove` / `just mir --upload`.
   - **Tested only:**
     - Unit tests in `snek/src/plan/test.rs` and `snek/src/repo/test.rs` covering `proofs/ForTests.antt`, `proofs/ForTests/Sub.antt`, `specs/ForTests.antt`, `lemmas/ForTests/L.antt`, and non-matching lookalikes (`ForTestsExtra.antt`).
     - End-to-end integration test verifying that editing `proofs/ForTests.antt` or `proofs/ForTests/*.antt` leaves production step digests, `mir/sources.sha256`, and `mir/rpkg.zst` byte-identical, while `snek prove --tests` detects the edit and proves `ForTests.antt` (and fails if a `ForTests.antt` proof is broken).
     - Run `rattle/test_runner.sh` and full `just ci`.

## Closes

- https://github.com/kixel-ai/snek/issues/662

## Related

- [Other languages, and upkeep of what is proven](/quest/m9/README.md) - records PR `#660`'s original `ForTests.antt` deferral and this reversal for `moq-dev/kodecs` and `moq-dev/metrics`
- [Update Rattle/AnTT skills and GUIDE with undocumented features and add snek lookup --rulesets](/quest/m9/llm-skills-guide-and-lookup-rulesets.md) - documents `ForTests.antt` and defers native x86-64 `tools/stack-depth`
- [`kixel-ai/rattle#90`](https://github.com/kixel-ai/rattle/issues/90) - upstream issue for `antt report` / `antt info` on crate `proofs/`

## Hosts

- linux
- x86_64 - proves `snek_plan`/`snek_runner`, runs `rattle/test_runner.sh`, and runs `just ci`
- aarch64 - verifies ARM64 parity and `just ci`
