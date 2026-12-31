# [S] Retire non-graduating hls shadow ports and parity/hls harness

## Goal

Delete the ten non-graduating `moq-hls` shadow crates (`rattle/hls`, `rattle/hls_escape`, `rattle/hls_export`, `rattle/hls_grid`, `rattle/hls_include`, `rattle/hls_mpd`, `rattle/hls_parts`, `rattle/hls_playlist`, `rattle/hls_rendition`, `rattle/hls_window`), their materialized crates (`generated/hls`, `generated/hls_export`), and `parity/hls` (~33,532 LOC total), shrinking `mir2llvm-tv`'s `FROZEN` shadow-exempt list and removing dead `just` recipes and `[upstream.moq.pins]` entries.

Non-goals: touching `moq-dev/moq`'s `rs/moq-hls` or retiring any other `moq_*` shadow port (tracked under [`retire-moq-auth.md`](/quest/m14/retire-moq-auth.md) and [`retire-wave1`](/quest/m14/retire-wave1/README.md)).

## Plan

Decided 2026-12-30 (maintainer, `/quest-plan` 24h PR audit):
- ✅ Retire the non-graduating `rattle/hls*` shadow closure, `generated/hls*`, and `parity/hls` (~33.5k LOC) directly, because zero non-`hls*` crates in `rattle/` depend on them, `moq-hls`'s driver port was already dropped as diminishing returns ([`quest/README.md`](/quest/README.md)), and no `moq-dev/moq` graduation issue exists for `moq-hls` (rejected: keeping ~33.5k LOC of dead `hls*` shadow ports and `parity/hls` frozen indefinitely).

Verified baseline on `main`:
- Zero crates outside `rattle/hls*` depend on any of the 10 `rattle/hls*` crates (`rattle/hls` including `rattle/hls/players`, `hls_escape`, `hls_export`, `hls_grid`, `hls_include`, `hls_mpd`, `hls_parts`, `hls_playlist`, `hls_rendition`, `hls_window`).
- `rattle/hls` and `rattle/hls_export` are listed in `FROZEN` in [`mir2llvm-tv/src/coverage/complete.rs:22-23`](/mir2llvm-tv/src/coverage/complete.rs#L22-L23) and `shadow-exempt` in [`mir2llvm-tv/coverage.toml:18-19`](/mir2llvm-tv/coverage.toml#L18-L19).
- Remaining references:
  - [`snek.toml`](/snek.toml): `[upstream.moq.pins].hls` and `[upstream.moq.pins]."hls-export"`
  - [`just/parity.just:80-83`](/just/parity.just#L80-L83) (`hls-export-tests`) and [`just/spikes.just:37-40`](/just/spikes.just#L37-L40) (`hls`)
  - [`Cargo.toml`](/Cargo.toml), [`Cargo.lock`](/Cargo.lock), [`quest.toml`](/quest.toml), [`docs/development.md`](/docs/development.md), [`docs/catalog.md`](/docs/catalog.md), [`README.md`](/README.md) (check `git grep -n "hls"` for any remaining doc/test links).

Implementation steps:

1. **Delete the `hls` shadow closure and parity harness:**
   - Remove `rattle/hls`, `rattle/hls_escape`, `rattle/hls_export`, `rattle/hls_grid`, `rattle/hls_include`, `rattle/hls_mpd`, `rattle/hls_parts`, `rattle/hls_playlist`, `rattle/hls_rendition`, `rattle/hls_window`, `generated/hls`, `generated/hls_export`, and `parity/hls`.
2. **Clean up coverage, recipes, pins, and docs:**
   - Remove `"rattle/hls"` and `"rattle/hls_export"` from `FROZEN` in [`mir2llvm-tv/src/coverage/complete.rs`](/mir2llvm-tv/src/coverage/complete.rs) (shrinking the array length from 36 to 34) and from [`mir2llvm-tv/coverage.toml`](/mir2llvm-tv/coverage.toml).
   - Remove `hls` and `hls-export` from `[upstream.moq.pins]` in [`snek.toml`](/snek.toml), remove `hls-export-tests` from [`just/parity.just`](/just/parity.just) and `hls` from [`just/spikes.just`](/just/spikes.just), and remove workspace members from [`Cargo.toml`](/Cargo.toml).
   - Remove stale `hls` / `hls_export` prose links in [`docs/development.md`](/docs/development.md) and any other docs referencing deleted `rattle/hls*` files, then run `just quest-paths` and `just docs`.
3. **Verification (proven vs SMT-validated vs tested):**
   - **Proven (64-bit Rattle MIR):** No staying crate depends on `hls*`; `just prove --check` confirms remaining MIR proofs are unaffected.
   - **SMT-validated (`mir2llvm-tv`):** `mir2llvm-tv --check-coverage` passes with `FROZEN` shortened by 2 entries.
   - **Tested only:** `just quest-paths --check`, `just docs` (zero broken links), `cargo check --workspace`, and `just ci`.

## Hosts

- linux - runs `mir2llvm-tv --check-coverage`, `just quest-paths`, `just docs`, and `just ci`
