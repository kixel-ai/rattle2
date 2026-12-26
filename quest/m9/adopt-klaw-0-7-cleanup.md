# [S] Adopt bounded klaw 0.7 optimizations across wait and generated model tests

## Goal

Optimize `klaw` in dev builds ([`Cargo.toml`](/Cargo.toml)), apply measured `.parallel()` / `.threads(n)` on `.live()` checks where it improves real test wall time without oversubscribing `just ci`, and collapse remaining duplicate `check()` + `live()` and `.find()` / `.find_quiet()` witness searches in `moq_ietf_session`, `qmux`, `moq_relay`, and `wait/tests/tasks.rs` into single-pass `.cover()` / `.cover_quiet()` — resolving [#417](https://github.com/kixel-ai/rattle2/issues/417).

Non-goals: speculative `.quotient()` / `.audit_limit()`, `Checker::properties()`, or overlapping `Fair::fairness` rewrites; re-doing `generated/moq_session/tests/model/mod.rs` or `wait/tests/payload.rs` (already migrated in PR `#414`); or rewriting `qmux`'s full-BFS state-merge audit (`states_that_are_the_same_go_on_alike`) with `klaw::walk`.

## Plan

Decided 2026-12-26: ✅ scope `#417` to the bounded `[S]` cleanup (dev-build optimization, measured `.parallel()` / `.threads(n)` on `.live()`, and collapsing remaining redundant witness/check passes) and drop the open-ended `.quotient()` / `Checker::properties()` / `Fair::fairness` audit (rejected: `[M]` full exploratory audit; closing as mostly superseded by PR `#414`).

- **1. Optimize `klaw` in dev builds ([`Cargo.toml`](/Cargo.toml)):**
  - Add `[profile.dev.package.klaw] opt-level = 3` alongside existing hot tool/hash overrides, and measure before/after dev-build test wall time across `wait`, `qmux`, `moq_relay`, and `kuic_connection`.
- **2. Collapse remaining duplicate searches into single-pass `.cover()` / `.cover_quiet()`:**
  - [`generated/moq_ietf_session/tests/model.rs`](/generated/moq_ietf_session/tests/model.rs): fold the per-outcome `.find_quiet(...)` loop in `holds()` and `a_group_waits_for_its_name`'s `.find(World::is_early)` into `.cover_quiet(...)` / `.cover(...)` on `.live()`, matching [`generated/moq_session/tests/model/mod.rs`](/generated/moq_session/tests/model/mod.rs)'s `comes_to()` pattern.
  - [`generated/qmux/tests/endpoints.rs`](/generated/qmux/tests/endpoints.rs): fold the duplicate `check()` + `live()` pair in `come_to_rest()` where `live()` already enforces every invariant and quiet rule, and fold `the_races_are_reached()`'s five `.find(...)` witness searches on `TIGHT` / `CROSSING` into `.cover(...)` on `every_schedule_comes_to_rest` / `crossing_closes_come_to_rest` (preserving `SNEK_SMOKE` coverage). Keep `states_that_are_the_same_go_on_alike` intact (it is a full-BFS state-merge soundness check, not a single-path walk).
  - [`generated/moq_relay/tests/handoff.rs`](/generated/moq_relay/tests/handoff.rs): fold `klaw::checker(world).find(|it| it.is_handed && it.kills == 0)` in `every_socket_has_an_owner` into `.cover(...)` on `check()`.
  - [`wait/tests/tasks.rs`](/wait/tests/tasks.rs): fold `the_races_are_reached`'s separate `.find(is_stale)` and `.find(is_early)` passes on `(1, 2, 2, true)` into `.cover(...)` on `every_schedule_delivers`, and remove the redundant separate `check()` pass in `every_schedule_delivers` if `live()` checks the same invariants, quiet states, and state count.
- **3. Measure `.parallel()` / `.threads(n)` on `.live()`:**
  - Benchmark `.live()` with and without `.parallel()` / `.threads(n)` on [`generated/moq_session/tests/model/mod.rs`](/generated/moq_session/tests/model/mod.rs), [`generated/moq_ietf_session/tests/model.rs`](/generated/moq_ietf_session/tests/model.rs), [`generated/qmux/tests/endpoints.rs`](/generated/qmux/tests/endpoints.rs), and [`generated/moq_relay/tests/handoff.rs`](/generated/moq_relay/tests/handoff.rs) under realistic parallel `cargo test` runs (release builds for `moq_session` and `moq_ietf_session`, dev builds for `qmux` and `moq_relay`). Enable `.parallel()` / `.threads(n)` only where matched before/after wall and CPU measurements show a net win without CPU oversubscription.
- **Verification (tested only; no Rattle source or MIR changes):**
  - Run `cargo test -p rattle-wait -p qmux -p moq_relay -p kuic_connection`, release model suites (`cargo test --release -p moq_session -p moq_ietf_session -p kuic_recovery`), verify every planted-bug negative test (`Bug::*`) still fails on its exact expected rule, record before/after timings in `## Validation`, and run `just ci`.

## Closes

- [Adopt new klaw 0.7 features across wait and generated model tests](https://github.com/kixel-ai/rattle2/issues/417)
