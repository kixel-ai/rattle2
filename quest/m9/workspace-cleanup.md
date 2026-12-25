# [M] Clean up workspace fixtures, stdlib32 catalog, README ledger, and quest.toml

## Goal

Eliminate recurring root-file merge conflicts and build-script overhead without relocating `rattle/` ports: drop the committed per-program section of `rattle/stdlib32/catalog.txt` (keeping only the static 31-function stdlib list), fold pure compiler/test-fixture `generated/*` packages into one test-suite crate and stop `mir2rs::build()` from scanning all 201 `snek.toml` files, split the 4,693-line `README.md` into per-domain docs with a generated proven/tested ledger, and simplify `quest.toml`'s 412 hand-maintained path globs.

Non-goals: moving `rattle/` crate folders into a new directory tree, changing which shipping ports live as independent Cargo crates (to preserve incremental compilation and Miri isolation), or retiring `rattle/stdlib32`'s static 31-function list needed by 32-bit verdict work.

## Plan

Decided 2026-12-25: ✅ run targeted low-churn cleanup without moving `rattle/` paths or conflicting with `m9/graduate` retirement (rejected: full vertical `compiler/` + `ports/` repo reorganization; deferring all cleanup until every crate graduates).

- **Drop per-program `rattle/stdlib32/catalog.txt` churn:**
  - Keep the pinned 31-function 64-bit-only `core`/`alloc` stdlib list in `rattle/stdlib32/` as static data (preserving compatibility with 32-bit verdict work), and delete the committed per-program section (`# What our programs have of those, and of their own`) plus the `[tests.catalog]` gate in [`quest.toml`](/quest.toml).
  - Compute per-program 64-bit reachability on demand (`just stdlib32-programs` / `snek`), retiring regex scanning over printed MIR once [ExportSchema and EffectTable](/quest/m13/rattle-ir-export-schema.md) exposes `EffectFlags::NEEDS_64BIT`.
- **Fold pure test-fixture `generated/*` crates & fix `build.rs` scanning:**
  - Keep shipping domain crates (`kongest`, `kuic_*`, `moq_*`, `kodecs_*`, `hls_export`, `slab`, `wait`, `worker`, `flate`, `av1_sequence`, `opus_range`, `qmux`, `h264_transform`, `wire_simd`) as independent Cargo crates so incremental rebuilds and Miri isolation stay fast.
  - Fold pure internal/compiler-fixture packages (`spike`, `boundary`, `varint`, `loudness`, `doorbell`, `fanout`, `lock_free`, `rangemap`, `hls`, `comb`) out of 10 separate `generated/*/Cargo.toml` packages into one consolidated fixture test crate (with modules emitted by `mir2rs` in `build.rs`, preserving every existing test, Miri case, and refusal check).
  - Replace the recursive 201-file `rattle/**/snek.toml` directory walk in [`mir2rs/src/config.rs`](/mir2rs/src/config.rs) (`find()`) with direct explicit manifest paths passed from each crate's `build.rs` (or a direct `rattle/<crate>` lookup before fallback).
- **Split `README.md` & simplify [`quest.toml`](/quest.toml):**
  - Split the 4,693-line root [`README.md`](/README.md) into a concise root overview (~150 lines) + per-domain/topic docs under `docs/` (or per-crate `rattle/<crate>/README.md`), with the root "What is proven, and what is only tested" table generated and checked in CI so port PRs stop colliding on `README.md`.
  - Consolidate [`quest.toml`](/quest.toml)'s 647 lines / 412 hand-maintained `paths` entries by deduplicating shared globs and scoping gate tests to clean subsystem globs without weakening cache invalidation.
- **Verification (tested, not proven):**
  - Run `just ci` across all targets and verify zero tests or Miri suites were dropped when folding fixture crates, confirm `README.md` ledger check catches drift, and check that `quest.toml` invalidation still fires on edits to each gate's real inputs.

## Related

- [Lift ExportSchema and EffectTable into rattle-ir and sever snek-ffi from mir2rs](/quest/m13/rattle-ir-export-schema.md) - replaces `reach.py` regexes with `EffectFlags::NEEDS_64BIT`
- [Trim m12 native Rattle TCB to the 4 proven certificate-checker crates](/quest/m12/snek-kernel-trim.md) - retires 5 `generated/snek_*` crates too
- [Unify upstream pins and collapse parity/* into parity/moq and parity/kodecs](/quest/m9/parity-single-pin.md) - cleans up the remaining 29 standalone `parity/*` workspaces
