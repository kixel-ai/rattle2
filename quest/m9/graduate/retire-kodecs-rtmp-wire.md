# [S] Retire kodecs_rtmp_wire shadow port after kodecs graduation

## Goal

Once `moq-dev/kodecs` owns `kodecs-rtmp`'s wire layer as native Rattle on `main` ([moq-dev/kodecs#691](https://github.com/moq-dev/kodecs/pull/691)), delete `rattle/kodecs_rtmp_wire`, `generated/kodecs_rtmp_wire`, and the RTMP parity harness, docs, and drift references from `rattle2` so `moq-dev/kodecs` is the single source of truth.

Non-goals: adding an `[external.*]` pin (no `rattle2` crate depends on `kodecs_rtmp_wire`), keeping a post-graduation parity harness or oracle, or modifying `rattle/sha256` or `kodecs-rtmp` sessions.

## Plan

Decided 2026-12-27 (afk, /quest-afk):
- ✅ Delete `rattle/kodecs_rtmp_wire`, `generated/kodecs_rtmp_wire`, its `parity/kodecs` RTMP harness, and its `[oracle]` drift pin in one cutover once [moq-dev/kodecs#691](https://github.com/moq-dev/kodecs/pull/691) lands on `main`, per [quest/m9/graduate/README.md](/quest/m9/graduate/README.md) (rejected: retiring immediately while `#691` is still open; folding into [retire-kodecs-h265.md](/quest/m9/graduate/retire-kodecs-h265.md) because H.265 and RTMP graduation PRs land independently; keeping a post-graduation parity harness or oracle).

Steps once [moq-dev/kodecs#691](https://github.com/moq-dev/kodecs/pull/691) lands on `moq-dev/kodecs` `main`:

1. **Verify merged `moq-dev/kodecs` `main` preserves all unique vectors:** confirm `kodecs-rtmp/mir/cases.txt` (186 records), `kodecs-rtmp/src/test.rs`, `kodecs-rtmp/src/fuzz/test.rs` (`parity_captures_accept_whole_and_split_reads`, `parity_chunk_edges_preserve_limits_and_headers`), and `kodecs-rtmp/src/chunk_io/serializer/test.rs` landed intact. Also check whether the two unit assertions from [`generated/kodecs_rtmp_wire/tests/serializer.rs`](/generated/kodecs_rtmp_wire/tests/serializer.rs) (`a_half_cycle_requires_an_extended_absolute_timestamp` and `the_first_nonzero_delta_is_explicit_per_chunk_stream`) are covered on `moq-dev/kodecs` `main`; if either is missing, file a small follow-up issue in `moq-dev/kodecs` before deleting `generated/kodecs_rtmp_wire/`.
2. **Delete shadow port and generated crate:** remove `rattle/kodecs_rtmp_wire/` and `generated/kodecs_rtmp_wire/`, and update root [`Cargo.lock`](/Cargo.lock) (root [`Cargo.toml`](/Cargo.toml) uses the `"generated/*"` glob and [`quest.toml`](/quest.toml) has no `kodecs_rtmp_wire` path; zero reverse dependents exist in `rattle/`, so no `[external.*]` pin or x86-64 Linux re-proving is needed; top-level `rattle/sha256/` stays untouched).
3. **Order-aware cleanup of `parity/kodecs/` and `[upstream.kodecs.pins].parsers` (relative to [Retire kodecs_h265 and rbsp](/quest/m9/graduate/retire-kodecs-h265.md)):**
   - *If `rattle/kodecs_h265` is still in tree:* delete [`parity/kodecs/src/rtmp.rs`](/parity/kodecs/src/rtmp.rs), [`parity/kodecs/kodecs-rtmp/wire.rs`](/parity/kodecs/kodecs-rtmp/wire.rs), and [`parity/kodecs/patch.sh`](/parity/kodecs/patch.sh) (all RTMP-only); remove `kodecs-rtmp` and `kodecs_rtmp_wire` from [`parity/kodecs/Cargo.toml`](/parity/kodecs/Cargo.toml) and `parity/kodecs/Cargo.lock`; remove the `rtmp` module and RTMP dispatch arms from [`parity/kodecs/src/lib.rs`](/parity/kodecs/src/lib.rs) and RTMP bench entries from [`parity/kodecs/benches/cases.rs`](/parity/kodecs/benches/cases.rs); keep `[upstream.kodecs.pins].parsers` in root [`snek.toml`](/snek.toml) for `kodecs_h265`.
   - *If `retire-kodecs-h265` already landed:* first move [`parity/kodecs/src/run.rs`](/parity/kodecs/src/run.rs) to `parity/run.rs` (beside [`parity/words.rs`](/parity/words.rs)) and repoint both [`parity/kodecs_syntax/src/lib.rs`](/parity/kodecs_syntax/src/lib.rs) and [`parity/h264_decoder/src/lib.rs`](/parity/h264_decoder/src/lib.rs) to `#[path = "../../run.rs"]` so `just parity kodecs_h264 opus_range` and `just parity h264_mc_spike h264_cabac_spike` keep compiling; then delete all of `parity/kodecs/` and remove `parsers` from `[upstream.kodecs.pins]` in root [`snek.toml`](/snek.toml).
4. **Docs and catalog:**
   - *If `rattle/kodecs_h265` is still in tree:* edit [`rattle/kodecs_h265/README.md`](/rattle/kodecs_h265/README.md) to change `<!-- proven: kodecs_rtmp_wire -->` to `<!-- proven -->`, remove RTMP rows, bullets, and links (noting `kodecs-rtmp` graduated to `moq-dev/kodecs`), and update the prose in [`README.md`](/README.md).
   - *If `retire-kodecs-h265` already landed:* remove whichever surviving RTMP README page remained and update [`README.md`](/README.md) and [`quest/README.md`](/quest/README.md) if their link target changed.
   - Remove `kodecs_rtmp_wire` from [`docs/snek-ffi.md`](/docs/snek-ffi.md) (updating the crate count prose).
   - Run `just docs` to regenerate the [`README.md`](/README.md) index and [`docs/catalog.md`](/docs/catalog.md) catalog, then verify all internal links (`docs/catalog.py --check`).
5. **Verify:** run `just ci`, verify `snek/src/repo/test.rs::every_oracle_has_its_harness_and_answers` passes, and verify `just drift` no longer lists `kodecs_rtmp_wire`.

## Waiting

- moq-dev/kodecs: https://github.com/moq-dev/kodecs/pull/691 is merged on main with kodecs-rtmp proven via snek, .crate verified offline without snek, and unique regression vectors present on main (check via gh pr view 691 -R moq-dev/kodecs --json state,mergedAt)

## Closes

- https://github.com/kixel-ai/rattle2/issues/540

## Related

- [Retire kodecs_h265 and rbsp shadow ports after kodecs graduation](/quest/m9/graduate/retire-kodecs-h265.md) - shares `parity/kodecs/`, `[upstream.kodecs.pins].parsers`, and `rattle/kodecs_h265/README.md`
