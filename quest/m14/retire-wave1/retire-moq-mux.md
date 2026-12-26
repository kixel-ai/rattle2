# [S] Retire moq_mux (core, fmp4, jitter) shadow ports after moq graduation

## Goal

Once `moq-dev/moq` owns `moq_mux_core`, `moq_mux_fmp4`, `moq_jitter`, `av1_sequence`, `rangemap`, `mux_*`, and `jitter_*` as native Rattle for `rs/moq-mux` and `js/hang` ([moq-dev/moq#14295](https://github.com/moq-dev/moq/issues/14295)), delete their shadow ports, `generated/moq_mux_*`, `generated/moq_jitter`, `generated/av1_sequence`, `mux/`, `parity/mux`, `parity/av1`, and `mux` drift pins from `rattle2`, repointing remaining dependents (`kuic_*`, `moq_track`, `ffi`) onto `moq-dev/moq` via pinned `[external.*]` entries.

## Plan

Steps once [moq-dev/moq#14295](https://github.com/moq-dev/moq/issues/14295) lands on `moq-dev/moq` `main`:

- Verify unique regression vectors from [`parity/mux`](/parity/mux) and [`parity/av1`](/parity/av1) are covered by `moq-dev/moq`'s permanent Rust and JS tests.
- Add pinned `[external.*]` entries in root [`snek.toml`](/snek.toml) for `rangemap` (and any other moved foundation crate still depended on by ungraduated `rattle2` crates), and delete the graduated `rattle/` copies, `generated/` crates, `mux/`, `parity/mux`, `parity/av1`, and `[upstream.moq.pins].mux`.
- Update [`Cargo.toml`](/Cargo.toml), [`quest.toml`](/quest.toml), [`ffi/library.toml`](/ffi/library.toml), `mir2wasmgc` tests, and [`README.md`](/README.md), re-prove affected dependents, upload updated MIR, and verify `just ci` and `just drift` pass.

## Waiting

- moq-dev/moq: [Graduate moq_mux (core, fmp4, jitter) from rattle2 as native Rattle (rs/moq-mux + js/hang via snek js)](https://github.com/moq-dev/moq/issues/14295) lands on `moq-dev/moq` `main`. Check that issue `#14295` is closed on `moq-dev/moq`.

## Related

- [Retire kodecs_h265 and rbsp shadow ports after kodecs graduation](/quest/m9/graduate/retire-kodecs-h265.md) - moves `rbsp` to `moq-dev/kodecs`, which `moq_mux_core` depends on externally

## Hosts

- linux - re-proving remaining `rangemap` dependents requires `x86_64` Linux
- x86_64
