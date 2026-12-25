# [S] Shrink and resolve the two remaining parity/wire range mismatches (seeds 231579 and 384214)

## Goal

Shrink and diagnose the two remaining differential mismatches (`SEED=231579` and `SEED=384214` out of 400,000 random cases on `wire` pin `e0c7a57f`) in [`parity/wire/tests/session/ranges.rs`](/parity/wire/tests/session/ranges.rs), allow `SEED=231579`'s [moq-dev/moq#13861](https://github.com/moq-dev/moq/issues/13861) range-start fallout narrowly in `Said::agree` / `Said::is_like`, root-cause `SEED=384214` (filing a `moq-dev/moq` issue and scoped allowance if `moq-net` is wrong, or fixing and proving `rattle/session_serve` if our port is wrong), add both shrunk deterministic cases, and verify 400,000 random range cases pass cleanly.

Non-goals: keeping `Side::wait`'s `kio::Waiter` alive or auditing the earlier exception list (owned by [`parity-wire-ranges-waiter`](/quest/m9/parity-wire-ranges-waiter.md), [PR #375](https://github.com/kixel-ai/rattle2/pull/375)), fixing open-group range holes (owned by [`serve-open-group-ranges`](/quest/m11/moq-lite-session/serve-open-group-ranges.md)), advancing the `wire` pin (owned by [`moq-drift-and-cleanup`](/quest/m9/moq-drift-and-cleanup.md)), or collapsing `parity/wire` (owned by [`parity-single-pin`](/quest/m9/parity-single-pin.md)).

## Plan

Implementation:

- **Reproduce and shrink both seeds ([`parity/wire/tests/session/ranges.rs`](/parity/wire/tests/session/ranges.rs)):**
  - Prepare the upstream pin (`rattle/snek.sh upstream parity/wire`) and reproduce both failures via `SEED=231579 SCRIPTS=1 cargo test --profile fuzz --manifest-path parity/wire/Cargo.toml --test session we_answer_anything` and `SEED=384214 SCRIPTS=1 ...` (after [PR #375](https://github.com/kixel-ai/rattle2/pull/375) lands, or rebased on it so `Said::agree` / `Said::is_like` changes do not collide).
  - Shrink each seed to a minimal deterministic test case that isolates the exact event sequence.
- **Resolve `SEED=231579` (delivered group named in `SUBSCRIBE_DROP` shifts range start):**
  - Verify whether the start-position divergence is solely a consequence of `moq-net` naming delivered group 2 in `SUBSCRIBE_DROP` ([moq-dev/moq#13861](https://github.com/moq-dev/moq/issues/13861)).
  - Extend `Said::agree` and `Said::is_like` in [`parity/wire/tests/session/ranges.rs`](/parity/wire/tests/session/ranges.rs) with the narrowest condition covering that `#13861` start fallout (linking [moq-dev/moq#13861](https://github.com/moq-dev/moq/issues/13861)), and add the shrunk deterministic case.
- **Root-cause and resolve `SEED=384214` (superseded open group finishes without `moq-net` ending its stream):**
  - Trace why `moq-net` leaves group 5's stream open after a range is added while group 5 is open and superseded 36 s earlier, while `rattle/session_serve` ends it; re-test the shrunk case against both pin `e0c7a57f` and current `moq` `main`.
  - If `moq-net` is at fault: check open `moq-dev/moq` issues for a duplicate, file an upstream issue in `moq-dev/moq` if it still reproduces on `moq` `main`, link it on a narrowly scoped allowance in `Said::agree` / `Said::is_like`, and lock in the shrunk deterministic case.
  - If `rattle/session_serve` is at fault: fix `rattle/session_serve`, prove all affected crates and refresh/upload MIR via `just mir --upload` on x86-64 Linux, and add deterministic regression tests in `generated/moq_session/tests/ranges.rs` and [`parity/wire/tests/session/ranges.rs`](/parity/wire/tests/session/ranges.rs).
- **Verification (proven vs tested):**
  - **Proven:** nothing new if both seeds are `moq-net` differences; if `SEED=384214` requires a `rattle/session_serve` fix, Rattle proves the updated 64-bit MIR crates. **Tested only:** [`parity/wire/tests/session/ranges.rs`](/parity/wire/tests/session/ranges.rs) differential harness and shrunk deterministic cases.
  - Run `SCRIPTS=400000 cargo test --profile fuzz --manifest-path parity/wire/Cargo.toml --test session we_answer_anything` via `quest gate` against the pinned `wire` commit (verifying 0 mismatches), run `just parity moq_session moq_ietf_session`, and run `just ci`.

## Closes

- [#380](https://github.com/kixel-ai/rattle2/issues/380)

## Related

- [Keep kio::Waiter alive in parity/wire ranges test and prune stale exceptions](/quest/m9/parity-wire-ranges-waiter.md) - also edits `Said::agree` / `Said::is_like` in `parity/wire/tests/session/ranges.rs` ([PR #375](https://github.com/kixel-ai/rattle2/pull/375))
- [Report SKIP and wake START when an open group ends past a range's start](/quest/m11/moq-lite-session/serve-open-group-ranges.md) - also adds deterministic cases to `parity/wire/tests/session/ranges.rs`
- [Catch up with moq](/quest/m9/moq-drift-and-cleanup.md) - advances the `wire` pin and merges `parity/wire` into `parity/net`
- [Unify oracle upstream pins and collapse parity/* into parity/moq and parity/kodecs](/quest/m9/parity-single-pin.md) - later collapses `parity/*` into `parity/moq`

## Hosts

- linux - runs from fetched MIR on `azure-arm`, `fedora`, or `desktop` (use x86-64 Linux via `just on` if `SEED=384214` requires a `rattle/session_serve` proof change)
- macos - `mini`, for parity/harness checks
