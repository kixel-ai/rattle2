# [S] Retire moq_mux_core and moq_jitter shadow ports after moq graduation

## Goal

Once `moq-dev/moq` owns `moq_mux_core`, `rangemap`, `moq_jitter`, and `jitter_{clock,engine,steer,store}` as native Rattle for `rs/moq-mux` (re-filed after `moq-dev/moq#14295` closed `NOT_PLANNED`, consuming `rbsp` externally from `moq-dev/kodecs`; `js/hang` decoupled behind [the web backend cutover](/docs/mir2llvm.md#for-the-web)), delete those shadow ports, `generated/moq_mux_core`, `generated/rangemap`, `generated/moq_jitter`, `mux/` (`rattle-mux`), and duplicate `ffi/` `mux` scaffolding from `snek`, repointing remaining `moq_mux_core` and `rangemap` dependents (`moq_mux_fmp4`, `mux_*`, `kuic_*`, `qmux_half`, `moq_archive*`, `moq_drain`, `moq_model`, `moq_origin`, `moq_record`, `session_*`, `track_*`) onto `moq-dev/moq` via pinned `[external.*]` entries. `moq_mux_fmp4`, `mux_*`, `av1_sequence`, `parity/av1`, `[upstream.moq.pins].mux`, and the fMP4 half of `parity/mux` stay in `snek` until `kodecs_h264` graduates to `moq-dev/kodecs` in Wave 2.

## Plan

Steps once native-Rattle `rs/moq-mux` (`moq_mux_core`, `rangemap`, `moq_jitter`) lands on `moq-dev/moq` `main`:

- Verify unique `moq_mux_core` and `moq_jitter` regression vectors from [`parity/mux`](/parity/mux) are covered by `moq-dev/moq`'s permanent Rust tests, and keep any `just ffi-js` / `parity/js` inputs needed for later `js/hang` cutover intact (or migrated to `moq-dev/moq`).
- Add `[external.moq_mux_core]` and `[external.rangemap]` in root [`snek.toml`](/snek.toml) and advance **all** `moq-dev/moq` `[external.*]` entries together to one shared landed `moq-dev/moq` commit SHA (matching the `moq-dev/kodecs` commit SHA pinned for `rbsp` across both repos so `snek` never sees duplicate crates across commits). Delete `rattle/moq_mux_core`, `rattle/rangemap`, `rattle/moq_jitter`, `rattle/jitter_{clock,engine,steer,store}`, `generated/moq_mux_core`, `generated/rangemap`, `generated/moq_jitter`, and `mux/` (`rattle-mux`).
- Trim `moq_mux_core` and `moq_jitter` out of [`parity/mux`](/parity/mux) (including `patch.sh` hooks) while keeping `parity/mux`, `parity/av1`, and `[upstream.moq.pins].mux` for `moq_mux_fmp4`, `mux_*`, and `av1_sequence`. Remove the `mux-tests` jitter lockstep recipe from [`just/parity.just`](/just/parity.just).
- Retire the duplicate `mux` scaffolding from [`ffi/`](/ffi) once `moq-dev/moq` owns `moq_mux_core` (updating [`ffi/library.toml`](/ffi/library.toml), `ffi/Cargo.toml`, `ffi/src/lib.rs`, `ffi/replay/mod.rs`, and `ffi/examples/vectors.rs`), repoint `package_of("moq_jitter")` in `rattle-ir/tests/pkg.rs` to a staying crate, remove `rattle/moq_mux_core/src/cases.rt` from `nix/fmt.nix` and [`quest.toml`](/quest.toml), and update [`parity/size`](/parity/size) (`translated-rangemap`), [`Cargo.toml`](/Cargo.toml), `snek/src/testing/targets/test.rs`, [`mir2llvm/tests/web.rs`](/mir2llvm/tests/web.rs), and [`README.md`](/README.md).
- Re-prove remaining `moq_mux_core` and `rangemap` dependents (`moq_mux_fmp4`, `mux_*`, `kuic_*`, `qmux_half`, `moq_archive*`, `moq_drain`, `moq_model`, `moq_origin`, `moq_record`, `session_*`, `track_*`), upload updated MIR, and verify `just ci` and `just parity moq_mux_fmp4` pass and `just drift` no longer lists `moq_mux_core` or `moq_jitter`.

## Waiting

- moq-dev/moq: native-Rattle `rs/moq-mux` (`moq_mux_core`, `moq_jitter`) graduation ([moq-dev/moq#14983](https://github.com/moq-dev/moq/issues/14983), replacing closed-`NOT_PLANNED` [moq-dev/moq#14295](https://github.com/moq-dev/moq/issues/14295)) lands on `moq-dev/moq` `main`. Check `gh issue view 14983 --repo moq-dev/moq --json state` and `moq-dev/moq` `main` for native-Rattle `rs/moq-mux` and migrated `parity/mux` vectors.


## Hosts

- linux - re-proving remaining `moq_mux_core` and `rangemap` dependents requires `x86_64` Linux
- x86_64
