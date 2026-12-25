# [XS] Fix u128/i128 is_exact classification in snek-ffi

## Goal

Fix `snek-ffi/src/collect.rs`'s live `is_exact` divergence on `u128`/`i128` so `Function::rebuilds` accurately marks `Vec<u128>` and `Vec<i128>` as rebuilt (matching `mir2rs/src/surface.rs`) without waiting behind `m9/graduate` and `mir2rs-on-rattle-ir.md`.

Non-goals: refactoring `snek-ffi/src/ir.rs` or `snek-ffi/src/call.rs` (the latter is retired by [`ffi-glue-direct.md`](/quest/m13/ffi-glue-direct.md) and `ir.rs` is actively touched by [`ffi-glue-c.md`](/quest/m13/ffi-glue-c.md)), or deleting the duplicate `is_exact` helper (owned by [`mir2rs-on-rattle-ir.md`](/quest/m13/mir2rs-on-rattle-ir.md)).

## Plan

Culprit PR: [PR #253](https://github.com/kixel-ai/rattle2/pull/253).

Decided 2026-12-25:
- ✅ Keep this surgical to the live `u128`/`i128` `is_exact` bug and its regression test, dropping the broader `ReturnSpec`/`SliceId`/`call.rs` rewrite that added cross-emitter churn on code being deleted or actively edited by `ffi-glue-c.md` and `ffi-glue-direct.md` (rejected: rewriting `snek-ffi::ir` across all emitters).

Implementation:

- In [`snek-ffi/src/collect.rs`](/snek-ffi/src/collect.rs) (`Collector::is_exact`), change `Surface::Scalar(_) => true` to `Surface::Scalar(name) => !name.ends_with("128")`, matching [`mir2rs/src/surface.rs`](/mir2rs/src/surface.rs).
- **Proven vs tested & verification:**
  - **Proven:** only input Rattle MIR (64-bit). **Tested only:** `snek-ffi`.
  - Add a unit test in `snek-ffi` verifying `Vec<u128>` and `Vec<i128>` set `Function::rebuilds = true` while `Vec<u64>` keeps `rebuilds = false`, verify `snek-ffi/tests/committed.rs`, and run `just ci` on `linux` or `macos`.

## Related

- [Migrate mir2rs onto rattle-ir's shared middle-end and sever snek-ffi from mir2rs](/quest/m13/mir2rs-on-rattle-ir.md) - deletes the duplicated `is_exact` helper once `snek-ffi` reads `rattle_ir::ExportSchema`

## Hosts

- linux - runs from fetched MIR on `azure-arm`, `fedora`, or `desktop`
- macos - `mini`, for the same checks
