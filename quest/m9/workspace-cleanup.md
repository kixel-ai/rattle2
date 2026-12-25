# [S] Fold pure test-fixture generated/* crates and fix mir2rs manifest scanning

## Goal

Remove unnecessary workspace package sprawl and `build.rs` manifest scanning without relocating `rattle/` ports: fold the 10 pure compiler/test-fixture `generated/*` Cargo packages into one consolidated fixture test crate, and replace `mir2rs/src/config.rs::find()`'s 201-file recursive `rattle/**/snek.toml` scan with explicit manifest paths (or direct `rattle/<crate>` lookup before fallback).

Non-goals: moving `rattle/` crate folders into a new directory tree, folding shipping domain crates (`kongest`, `kuic_*`, `moq_*`, `kodecs_*`, etc.) which stay independent Cargo crates to preserve incremental builds and Miri isolation, or duplicating `README.md` splitting, `stdlib32/catalog.txt` removal, and `quest.toml` tightening (owned by [`quest/m9/velocity/`](/quest/m9/velocity/README.md)).

## Plan

Decided 2026-12-25: ✅ run targeted low-churn workspace fixture cleanup without moving `rattle/` paths or duplicating `quest/m9/velocity/`'s `README.md`/`catalog.txt`/`quest.toml` quests (rejected: full vertical `compiler/` + `ports/` repo reorganization; deferring fixture cleanup until every crate graduates).

- **Fold pure test-fixture `generated/*` crates:**
  - Keep shipping domain crates (`kongest`, `kuic_*`, `moq_*`, `kodecs_*`, `hls_export`, `slab`, `wait`, `worker`, `flate`, `av1_sequence`, `opus_range`, `qmux`, `h264_transform`, `wire_simd`) as independent Cargo crates so incremental rebuilds and Miri isolation stay fast.
  - Fold pure internal/compiler-fixture packages (`spike`, `boundary`, `varint`, `loudness`, `doorbell`, `fanout`, `lock_free`, `rangemap`, `hls`, `comb`) out of 10 separate `generated/*/Cargo.toml` packages into one consolidated fixture test crate (with modules emitted by `mir2rs` in `build.rs`, preserving every existing test, Miri case, and refusal check).
- **Stop `mir2rs::build()` from walking 201 manifests:**
  - Replace the recursive 201-file `rattle/**/snek.toml` directory walk in [`mir2rs/src/config.rs`](/mir2rs/src/config.rs) (`find()`) with direct explicit manifest paths passed from each crate's `build.rs` (or a direct `rattle/<crate>/snek.toml` lookup before fallback).
- **Verification (tested, not proven):**
  - Run `just ci` across all targets and verify zero tests, Miri suites, or refusal checks were dropped when folding fixture crates.

## Related

- [Split README.md into per-crate docs and generate the proven catalog](/quest/m9/velocity/split-readme-and-catalog.md) - owns splitting root `README.md` and generating the proven/tested ledger
- [Streamline just mir, drop committed stdlib32 program list, tighten CI, and finish Miri case lists](/quest/m9/velocity/mir-ci-and-stdlib32.md) - owns dropping the committed per-program section of `stdlib32/catalog.txt` and tightening `quest.toml` globs
- [Trim m12 native Rattle TCB to the 6 proven kernel crates](/quest/m12/snek-kernel-trim.md) - retires 4 `generated/snek_*` crates too
- [Unify oracle upstream pins and collapse parity/* into parity/moq and parity/kodecs](/quest/m9/parity-single-pin.md) - cleans up the remaining standalone oracle `parity/*` workspaces
