# [M] Audit and retire already-graduated moq-dev/moq shadow crates and map Wave 2 evacuation

## Goal

Eliminate duplicate shadow ports in `snek` for the nine exact-name crates that `moq-dev/moq` already owns canonically on `main` (`kio`, `paths`, `rangemap`, `slab_store`, `kixel_net`, `kixel_node`, `kixel_relay`, `kixel_route`, `moq_coding`) wherever their public API matches ungraduated `snek` dependents (replacing local `rattle/<crate>` copies with one shared `[external.*]` pin in [`snek.toml`](/snek.toml) and deleting `generated/rangemap` / stale drift pins), and record a concrete Wave 2 evacuation table in [`quest/m14/README.md`](/quest/m14/README.md) for the remaining ~130+ frozen shadow crates (`moq_wire`, `moq_route`, `moq_track`, `moq_model`, `moq_session`, `moq_archive`, `moq_webrtc`, `moq_mux_core`, `moq_mux_fmp4`, `mux_*`, `qmux`, `qmux_{wire,half,order,streams,connection}`, `kuic_*`, `av1_sequence`, `flate`, `doorbell`, `fanout`, etc.) so `snek` actively retires its shadow monorepo per [`VISION.md`](/VISION.md).

Non-goals: patching frozen shadow ports to chase upstream `moq-dev/moq` API drift (decided 2026-12-27 in [`quest/m9/README.md`](/quest/m9/README.md)), retiring crates owned by open Wave 1 quests ([`retire-moq-auth.md`](/quest/m14/retire-moq-auth.md), [`retire-moq-msf.md`](/quest/m14/retire-wave1/retire-moq-msf.md), [`retire-moq-json.md`](/quest/m14/retire-wave1/retire-moq-json.md), [`retire-moq-mux.md`](/quest/m14/retire-wave1/retire-moq-mux.md)), or deleting `rattle/kongest` (handled separately).

## Plan

Decided 2027-01-01 (maintainer, `/quest-plan` vision backlog audit):
- ✅ Immediately audit and retire every exact-name shadow crate already owned on `moq-dev/moq` `main` (`kio`, `paths`, `rangemap`, `slab_store`, `kixel_net`, `kixel_node`, `kixel_relay`, `kixel_route`, `moq_coding`) whose API matches staying dependents, and produce a concrete Wave 2 evacuation plan in [`quest/m14/README.md`](/quest/m14/README.md) rather than leaving 266 `rattle/` crates and 41 `parity/` harnesses untracked (rejected: keeping duplicate foundation crates frozen behind `0.24`'s `moq-auth` or leaving Wave 2 shadow ports untracked indefinitely).

Verified baseline on `main`:
- `moq-dev/moq` `main` already owns 39 native Rattle crates under `rattle/`, including nine exact-name overlaps with `snek/rattle/`:
  - `kio` (68 local reverse deps in `snek`)
  - `paths` (4 local `deps` reverse deps: `kixel_net`, `moq_auth`, `moq_session`, `origin_route`)
  - `rangemap` (21 local reverse deps; also has `generated/rangemap`)
  - `slab_store` (7 local reverse deps)
  - `kixel_net` (29 local reverse deps)
  - `kixel_node` (6 local reverse deps)
  - `kixel_relay` (2 local reverse deps)
  - `kixel_route` (15 local reverse deps)
  - `moq_coding` (44 local reverse deps)
- `snek` enforces one shared commit SHA across all `[external.*]` entries pointing at the same Git repository (`Manifest::add` `Error::Clash` on duplicate crates across commits).

Implementation steps:

1. **Audit exact API compatibility against one pinned `moq-dev/moq` `main` commit:**
   - Pick a single green `moq-dev/moq` `main` commit SHA and compare each of the 9 overlapping crates (`kio`, `paths`, `rangemap`, `slab_store`, `kixel_net`, `kixel_node`, `kixel_relay`, `kixel_route`, `moq_coding`) against `snek`'s local copy and its reverse dependents.
   - Partition them cleanly into:
     - **Retire now:** crates whose canonical `moq-dev/moq` version compiles and proves all staying `snek` dependents unchanged (or whose local dependents are dead/unreferenced shadow crates that can be deleted together without losing unique test coverage).
     - **Defer to Wave 2 parent retirement:** any crate where `moq-dev/moq` `main` evolved breaking API changes relative to frozen shadow dependents in `snek` (e.g. `moq_wire`, `moq_route`, `moq_track`, `moq_session`) — do **not** chase drift in frozen shadow ports; instead record the exact blocker and owning Wave 2 crate.

2. **Retire every compatible duplicate shadow crate via shared `[external.*]` pins:**
   - Add `[external.<crate>]` entries in root [`snek.toml`](/snek.toml) pinned to that single `moq-dev/moq` commit SHA (ensuring transitive `moq-dev/moq` dependencies never collide with remaining local `rattle/` copies; if `kio`/`paths`/`rangemap` are retired here, update [`retire-moq-auth.md`](/quest/m14/retire-moq-auth.md) to remove now-done foundation steps).
   - Before deleting `rattle/slab_store`, `rattle/kio`, `rattle/paths`, or `rattle/kixel_net`, repoint every in-repo test and release fixture that reads them directly onto a permanent staying fixture: [`snek/tests/artifacts.py:84`](/snek/tests/artifacts.py#L84), [`snek/tests/standalone.sh:30`](/snek/tests/standalone.sh#L30) (also run by `.github/workflows/release.yml`), [`snek/tests/consumer.rs:487,648`](/snek/tests/consumer.rs#L487), [`scripts/quest_paths_test.py`](/scripts/quest_paths_test.py), and [`rattle/stand_ins.sh:9`](/rattle/stand_ins.sh#L9).
   - Delete the retired `rattle/<crate>` directories, any corresponding `generated/<crate>` (e.g. `generated/rangemap`), obsolete `[upstream.moq.pins]` entries (e.g. `paths`), and dead `parity/size` / `Cargo.toml` / `quest.toml` references.
   - Run `just quest-paths`, re-prove affected dependents, upload refreshed MIR via `just mir --upload`, run `just docs`, and pass `just ci` on Linux.

3. **Record the Wave 2 shadow-port evacuation table in [`quest/m14/README.md`](/quest/m14/README.md):**
   - Inventory all remaining non-permanent `rattle/` shadow crates (grouping `moq_wire*`/`moq_lite*`/`moq_ietf*`, `moq_route*`/`origin_*`/`kixel_*`, `moq_track*`/`track_*`/`front_track`, `moq_session*`/`session_*`, `moq_archive*`, `moq_webrtc*`/`webrtc_*`, `moq_mux_core`/`moq_mux_fmp4`/`mux_*`/`av1_sequence`, `qmux`/`qmux_{wire,half,order,streams,connection}`/`kuic_*`, `flate`, `doorbell`, `fanout`, `priority`, `wait`, `worker`) with their canonical owning repo (`moq-dev/moq`, `moq-dev/kodecs`, or direct delete-as-obsolete) and blocking condition so Wave 2 retirements can proceed systematically instead of leaving 266 crates in `rattle/`.
   - Carry over the shared-parity prerequisite for `qmux`/`kuic_*`: before deleting `parity/kuic` or `parity/qmux`, relocate `parity/kuic/src/harness.rs` (included via `#[path]` from `parity/kuic_{ids,recovery,streams,wire}/src/lib.rs`) and `parity/qmux/src/{edge,explain}.rs` (included via `#[path]` from `parity/kuic_streams/src/lib.rs`) so staying `kuic_*` harnesses keep compiling.
   - **Proven vs tested:** Re-proved dependent crates remain **proven** by Rattle/AnTT on 64-bit MIR; `[external.*]` resolution, workspace pruning, `docs/catalog.py`, and `just ci` are **tested only**.

## Related

- [Retire moq_auth shadow port after moq graduation](/quest/m14/retire-moq-auth.md) - overlaps `kio`/`paths`/`kixel_net` cleanup
- [Retire moq_jitter shadow port after moq graduation](/quest/m14/retire-wave1/retire-moq-mux.md) - sibling Wave 1 retirement
- [Retire kodecs_h264 and h264_transform shadow ports after kodecs graduation](/quest/m14/retire-kodecs-h264.md) - sibling `kodecs` shadow-port retirement

## Hosts

- linux - re-proves dependent crates against external `moq-dev/moq` pins and runs `just ci`
- x86_64
- aarch64
