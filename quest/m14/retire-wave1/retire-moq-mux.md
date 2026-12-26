# [S] Retire moq_mux_core and moq_jitter shadow ports after moq graduation

## Goal

Once `moq-dev/moq` owns `moq_mux_core`, `rangemap`, `moq_jitter`, and `jitter_{clock,engine,steer,store}` as native Rattle for `rs/moq-mux` and `js/hang` ([moq-dev/moq#14295](https://github.com/moq-dev/moq/issues/14295), consuming `rbsp` externally from `moq-dev/kodecs`), delete those shadow ports, `generated/moq_mux_core`, `generated/rangemap`, `generated/moq_jitter`, `mux/` (`rattle-mux`), and duplicate `ffi/` `mux` scaffolding from `rattle2`, repointing remaining `moq_mux_core` and `rangemap` dependents (`moq_mux_fmp4`, `mux_*`, `kuic_*`, `qmux_half`, `moq_archive*`, `moq_drain`, `moq_model`, `moq_origin`, `moq_record`, `session_*`, `track_*`) onto `moq-dev/moq` via pinned `[external.*]` entries. `moq_mux_fmp4`, `mux_*`, `av1_sequence`, `parity/av1`, `[upstream.moq.pins].mux`, and the fMP4 half of `parity/mux` stay in `rattle2` until `kodecs_h264` graduates to `moq-dev/kodecs` in Wave 2.

## Plan

Steps once [moq-dev/moq#14295](https://github.com/moq-dev/moq/issues/14295) lands on `moq-dev/moq` `main`:

- Verify unique `moq_mux_core` and `moq_jitter` regression vectors from [`parity/mux`](/parity/mux) are covered by `moq-dev/moq`'s permanent Rust and JS tests.
- Add `[external.moq_mux_core]` and `[external.rangemap]` in root [`snek.toml`](/snek.toml) and advance **all** `moq-dev/moq` `[external.*]` entries together to one shared landed `moq-dev/moq` commit SHA (matching the `moq-dev/kodecs` commit SHA pinned for `rbsp` across both repos so `snek` never sees duplicate crates across commits). Delete `rattle/moq_mux_core`, `rattle/rangemap`, `rattle/moq_jitter`, `rattle/jitter_{clock,engine,steer,store}`, `generated/moq_mux_core`, `generated/rangemap`, `generated/moq_jitter`, and `mux/` (`rattle-mux`).
- Trim `moq_mux_core` and `moq_jitter` out of [`parity/mux`](/parity/mux) (including `patch.sh` hooks) while keeping `parity/mux`, `parity/av1`, and `[upstream.moq.pins].mux` for `moq_mux_fmp4`, `mux_*`, and `av1_sequence`. Remove the `mux-tests` jitter lockstep recipe from [`just/parity.just`](/just/parity.just).
- Retire the duplicate `mux` scaffolding from [`ffi/`](/ffi) once `moq-dev/moq` owns `moq_mux_core` (updating [`ffi/library.toml`](/ffi/library.toml), `ffi/Cargo.toml`, `ffi/src/lib.rs`, `ffi/replay/mod.rs`, and `ffi/examples/vectors.rs`), repoint `package_of("moq_jitter")` in `rattle-ir/tests/pkg.rs` to a staying crate, remove `rattle/moq_mux_core/src/cases.rt` from `nix/fmt.nix` and [`quest.toml`](/quest.toml), and update [`parity/size`](/parity/size) (`translated-rangemap`), [`Cargo.toml`](/Cargo.toml), `snek/src/testing/targets/test.rs`, `mir2wasmgc/tests/{crates,web}.rs`, any `mir2rs/tests/sets.rs` AVX2 check if `retire-kodecs-h265` moved it onto `moq_mux_core` (repoint to `wire_simd` or `loudness`), and [`README.md`](/README.md).
- Re-prove remaining `moq_mux_core` and `rangemap` dependents (`moq_mux_fmp4`, `mux_*`, `kuic_*`, `qmux_half`, `moq_archive*`, `moq_drain`, `moq_model`, `moq_origin`, `moq_record`, `session_*`, `track_*`), upload updated MIR, and verify `just ci`, `just drift`, and `just parity moq_mux_fmp4` pass.

## Waiting

- moq-dev/moq: [Graduate moq_mux_core and moq_jitter from rattle2 as native Rattle (rs/moq-mux + js/hang via snek js)](https://github.com/moq-dev/moq/issues/14295) lands on `moq-dev/moq` `main`. Check that issue `#14295` is closed on `moq-dev/moq`.

## Required

- [Retire kodecs_h265 and rbsp shadow ports after kodecs graduation](/quest/m9/graduate/retire-kodecs-h265.md) - moves `rbsp` to `moq-dev/kodecs` so `moq_mux_core` consumes one canonical external copy

## Hosts

- linux - re-proving remaining `moq_mux_core` and `rangemap` dependents requires `x86_64` Linux
- x86_64
