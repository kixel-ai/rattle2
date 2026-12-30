# [S] Retire opus_range and comb shadow ports after kodecs-opus graduation

## Goal

Delete the graduated `opus_range` and `comb` shadow ports from `snek` now that [`moq-dev/kodecs#764`](https://github.com/moq-dev/kodecs/pull/764) merged native-Rattle `kodecs-opus` on `moq-dev/kodecs` `main` (closing [`#607`](https://github.com/kixel-ai/snek/issues/607)): remove `rattle/opus_range`, `generated/opus_range`, `opus_range`'s half of `parity/kodecs_syntax`, `rattle/comb`, `generated/comb`, `just/parity.just`'s `comb`/`opus-range` recipes, and `[upstream.kodecs.pins].comb`, migrating [`mir2llvm/bench`](/mir2llvm/bench) and [`mir2llvm/tests/web.rs`](/mir2llvm/tests/web.rs) onto a tiny permanent self-contained float fixture crate (or `loudness`/`boundary`) so zero `kodecs-opus` shadow code remains here.

Non-goals: retiring `kodecs_h264`, `h264_transform`, or `parity/kodecs_syntax`'s H.264 half (still tracked until `moq-dev/kodecs`'s `kodecs-h264` Rattle port completes), or changing `kodecs-opus` in `moq-dev/kodecs`.

## Plan

Decided 2026-12-29 (maintainer, `/quest-plan` vision/agents audit):
- ✅ Close `#607` cleanly by deleting both `opus_range` and `comb` shadow ports and migrating `mir2llvm`'s float web test/bench off `rattle/comb` onto a small permanent fixture rather than keeping `comb` as a shadow `kodecs` port with a frozen upstream pin (rejected: keeping `rattle/comb` frozen in-tree; keeping `opus_range` around after `kodecs#764` merged).

Verified baseline on `main`:
- [`moq-dev/kodecs#764`](https://github.com/moq-dev/kodecs/pull/764) merged on `2026-12-28`, and `moq-dev/kodecs` already retains both interpreter corpora (`kodecs-opus/mir/cases.txt` and `kodecs-opus/src/safe/test/comb.txt`).
- `rattle/opus_range` has zero non-shadow consumers in `snek` (only `generated/opus_range`, `parity/kodecs_syntax/src/opus.rs`, `just/parity.just`, `quest.toml`, and docs).
- `rattle/comb` is referenced by `generated/comb`, `just/parity.just`, `snek.toml` (`[upstream.kodecs.pins].comb`), `quest.toml`, [`mir2llvm/tests/web.rs`](/mir2llvm/tests/web.rs) (lines 77, 112, 138, 767), and [`mir2llvm/bench/{bench.mjs,run.py,Cargo.toml,src/lib.rs}`](/mir2llvm/bench/run.py). (`mir2wasmgc/bench` mentioned in `#607` was already deleted.)

Implementation steps:

1. **Delete `opus_range` completely:**
   - Remove `rattle/opus_range/`, `generated/opus_range/`, `parity/kodecs_syntax/src/opus.rs` (keeping `parity/kodecs_syntax`'s H.264 syntax harness intact), and the `opus-range` recipe in [`just/parity.just`](/just/parity.just).
2. **Migrate `mir2llvm` float web/bench coverage and delete `comb`:**
   - Replace `comb`'s float-slice + opaque-struct workload in [`mir2llvm/tests/web.rs`](/mir2llvm/tests/web.rs) and [`mir2llvm/bench/`](/mir2llvm/bench) with a tiny permanent self-contained float fixture (or extend `rattle/boundary` / `rattle/loudness` with a compact `f32` filter loop + recorded `calls.txt`), preserving the exact `makesOpaque` web test and float-kernel wasm32 benchmark coverage with zero `moq-dev/kodecs` upstream coupling.
   - Delete `rattle/comb/`, `generated/comb/`, `[upstream.kodecs.pins].comb` in [`snek.toml`](/snek.toml), and the `comb` recipe in [`just/parity.just`](/just/parity.just).
3. **Clean up workspace, `quest.toml`, and docs:**
   - Update [`Cargo.toml`](/Cargo.toml), [`quest.toml`](/quest.toml), [`docs/development.md`](/docs/development.md), [`docs/snek-ffi.md`](/docs/snek-ffi.md), [`docs/mir2llvm.md`](/docs/mir2llvm.md), [`rattle/GUIDE.md`](/rattle/GUIDE.md), and [`rattle/kodecs_h264/README.md`](/rattle/kodecs_h264/README.md).
   - Run `just docs` to regenerate `README.md` and `docs/catalog.md`.
4. **Verification (proven vs tested):**
   - **Proven:** Any new/updated permanent float fixture crate is proved with pinned Rattle (`just mir --upload`).
   - **Tested only:** `just llvm-web`, `mir2llvm/bench` smoke, `just docs`, `quest check`, and `just ci`. Confirm `git grep -E 'opus_range|\bcomb\b'` finds no stale references in active manifests or scripts.

## Closes

- [Retire opus_range and comb shadow ports after kodecs-opus is fully native Rattle](https://github.com/kixel-ai/snek/issues/607)

## Hosts

- linux - proves replacement float fixture if added and runs `just llvm-web` and `just ci`
