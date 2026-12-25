# [S] Bring moq_session debug range tests and release model tests under snek's CPU budget

## Goal

Cut debug CPU time of [`generated/moq_session/tests/ranges.rs`](/generated/moq_session/tests/ranges.rs) (currently ~125 CPU-s across five tests in unoptimized builds) using the existing `SNEK_SMOKE` convention while preserving full coverage in `release` and `asan`, and measure and trim or split [`generated/moq_session/tests/model.rs`](/generated/moq_session/tests/model.rs) so `release` runs stay well under `MOST_CPU` (200 s in [`snek/src/tester/process.rs`](/snek/src/tester/process.rs)) even on contended hosts without raising the global hang limit.

Non-goals: raising `MOST_CPU` globally in `snek`, changing `moq_session`'s Rattle implementation or proofs, or modifying `snek test` caching (owned by [`snek-test-caching-and-rt`](/quest/m9/ci-speedup/snek-test-caching-and-rt.md)).

## Plan

Culprit PR for `#323`: [PR #310](https://github.com/kixel-ai/rattle2/pull/310) added `SNEK_SMOKE` to nine test files but missed `generated/moq_session/tests/ranges.rs`.

Decided 2026-12-25:
- ✅ Keep `MOST_CPU = 200` unchanged in [`snek/src/tester/process.rs`](/snek/src/tester/process.rs) so genuine infinite loops are still caught promptly; gate `ranges.rs` with `const IS_SMOKE: bool = cfg!(miri) || option_env!("SNEK_SMOKE").is_some();` (preserving full input counts in `release` and `asan`) and measure + split or prune redundant schedules in `model.rs` so each test binary stays comfortably below `MOST_CPU` under high host load (rejected: raising `MOST_CPU` for all test binaries; rejected: skipping `ranges.rs` or `model.rs` completely in `debug` or `release`).

Implementation:

- **Smoke-gate [`generated/moq_session/tests/ranges.rs`](/generated/moq_session/tests/ranges.rs):**
  - Add `const IS_SMOKE: bool = cfg!(miri) || option_env!("SNEK_SMOKE").is_some();` matching [`generated/moq_session/tests/datagrams.rs`](/generated/moq_session/tests/datagrams.rs) and [`generated/moq_session/tests/listing.rs`](/generated/moq_session/tests/listing.rs).
  - Scale down the sample/script counts under `IS_SMOKE` for the five slowest tests (`every_short_script_with_room`, `every_short_script_with_few_groups`, `every_short_script_with_few_streams`, `any_script_is_served`, `any_script_with_times_is_served`) while keeping the full schedule/script counts unchanged when `!IS_SMOKE` (`release` and `asan`).
- **Measure and budget [`generated/moq_session/tests/model.rs`](/generated/moq_session/tests/model.rs):**
  - Measure per-test and total CPU-seconds of `cargo test --release -p moq_session --test model` on an idle host (since `ulimit -S -t 200` bounds total CPU of the entire `model` binary across all parallel test threads).
  - Split `model.rs` into smaller integration test binaries (sharing any common helper module) and/or drop redundant overlapping schedules without dropping any distinct protocol invariant or edge case, targeting comfortable headroom (e.g. `<50` CPU-s per binary on an idle host) so contended 64-thread hosts never trip `SIGXCPU`.
- **Verification (proven vs tested):**
  - **Proven:** nothing new (Rattle proofs remain at 64-bit MIR; no `.rt` or `.antt` files change). **Tested only:** Rust test harnesses in `generated/moq_session/tests/`.
  - Record before/after CPU and wall times for `rattle/snek.sh test moq_session --target debug` and `rattle/snek.sh test moq_session --target host` (and `--target asan` on Linux) in the PR body, verifying zero dropped assertions in `release`/`asan`.
  - Run `just ci`.

## Closes

- [moq_session's range tests take two minutes of CPU in debug](https://github.com/kixel-ai/rattle2/issues/323)
- [moq_session's release model tests pass snek's CPU limit on a busy host](https://github.com/kixel-ai/rattle2/issues/339)

## Related

- [Eliminate snek test translation, cross-compile, and cache-bust overhead](/quest/m9/ci-speedup/snek-test-caching-and-rt.md) - complementary `snek test` overhead speedup
- [Ask for what readers want, as it changes](/quest/m11/moq-lite-session/ranges-asked.md) - open PR #269 adds session range tests; coordinate if touching `generated/moq_session/tests/`

## Hosts

- linux - runs from fetched MIR on `azure-arm`, `fedora`, or `desktop`
- macos - `mini`, for the same checks
