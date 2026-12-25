# [S] Keep kio::Waiter alive in parity/wire ranges test and prune stale exceptions

## Goal

Fix `Side::wait` in [`parity/wire/tests/session/ranges.rs`](/parity/wire/tests/session/ranges.rs) so `kio::Waiter` stays alive until the next poll replaces it (stopping `moq-net` from sleeping through a requested fill wake), re-verify every named `moq-net` difference against both the pinned `moq` commit and current `moq` `main`, remove exceptions that disappear, and annotate remaining confirmed upstream differences with their `moq-dev/moq` issue links.

Non-goals: changing `rattle/session_serve` or `rattle/moq_session` (fixing open-group range holes is owned by [`serve-open-group-ranges`](/quest/m11/moq-lite-session/serve-open-group-ranges.md)), moving the `wire` pin (owned by [`moq-drift-and-cleanup`](/quest/m9/moq-drift-and-cleanup.md)), or collapsing `parity/wire` (owned by [`parity-single-pin`](/quest/m9/parity-single-pin.md)).

## Plan

Culprit PR: [PR #267](https://github.com/kixel-ai/rattle2/pull/267) (`parity/wire/tests/session/ranges.rs`).

Decided 2026-12-25:
- ✅ Keep the `kio::Waiter` stored in `Side` across polls until replaced on the next poll, re-check all named harness exceptions against both the pinned `wire` commit and current `moq` `main`, delete stale exceptions that vanish, and cite exact `moq-dev/moq` issue URLs (`#13861`–`#13865`) on the remaining confirmed exceptions (rejected: leaving the dropped-waiter bug masked behind a bogus `moq-net` difference entry).

Implementation:

- **Fix `Side::wait` in [`parity/wire/tests/session/ranges.rs`](/parity/wire/tests/session/ranges.rs):**
  - Store the active `kio::Waiter` on `Side` instead of constructing and dropping a fresh waiter on every poll, so `kio` delivers wakes triggered between polls (matching the fix verified in `moq` at `8844d4db4a`).
- **Audit and link harness difference exceptions:**
  - Re-run `parity/wire`'s `ranges` suite against the pinned `wire` `moq` commit and against current `moq` `main`.
  - Remove the false difference where a dropped time-start fill delayed `SUBSCRIBE_START` until the next track change.
  - Re-check the two additional differences noted in [#306](https://github.com/kixel-ai/rattle2/issues/306) that no longer reproduce on `moq` `main`:
    - Groups arriving late after an update that only retunes a live join.
    - A live join with max age 0 receiving `SUBSCRIBE_DROP` for a group that was too old.
  - Link each remaining genuine upstream difference in comments to its corresponding upstream issue ([moq-dev/moq#13861](https://github.com/moq-dev/moq/issues/13861), [#13862](https://github.com/moq-dev/moq/issues/13862), [#13863](https://github.com/moq-dev/moq/issues/13863), [#13864](https://github.com/moq-dev/moq/issues/13864), [#13865](https://github.com/moq-dev/moq/issues/13865)).
- **Verification (proven vs tested):**
  - **Proven:** nothing new (no Rattle sources or MIR proofs change). **Tested only:** [`parity/wire/tests/session/ranges.rs`](/parity/wire/tests/session/ranges.rs) differential harness against `moq-net`.
  - Run `just parity wire` (and verify the ranges test passes cleanly with the pruned exception list) and `just ci`.

## Closes

- [parity/wire: the ranges test loses a wake of moq-net, and takes it for a difference](https://github.com/kixel-ai/rattle2/issues/306)

## Related

- [Catch up with moq](/quest/m9/moq-drift-and-cleanup.md) - advances the `wire` pin and merges `parity/wire` into `parity/net`
- [Unify oracle upstream pins and collapse parity/* into parity/moq and parity/kodecs](/quest/m9/parity-single-pin.md) - later collapses `parity/*` into `parity/moq`
- [Report SKIP and wake START when an open group ends past a range's start](/quest/m11/moq-lite-session/serve-open-group-ranges.md) - also adds cases to `parity/wire/tests/session/ranges.rs`

## Hosts

- linux - runs from fetched MIR on `azure-arm`, `fedora`, or `desktop`
- macos - `mini`, for the same checks
