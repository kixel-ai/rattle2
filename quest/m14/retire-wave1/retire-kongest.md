# [S] Retire kongest shadow port after moq graduation

## Goal

Once `moq-dev/moq` owns `kongest` (and `rand_pcg`) as native Rattle for `rs/kongest` ([moq-dev/moq#14291](https://github.com/moq-dev/moq/issues/14291)), delete `rattle/kongest`, `rattle/rand_pcg`, `generated/kongest`, `parity/kongest`, and `kongest`'s drift pin from `rattle2`, repointing remaining `rattle2` dependents (`kuic_*`, `webrtc_rate`) to `moq-dev/moq` via pinned `[external.*]` entries.

## Plan

Steps once [moq-dev/moq#14291](https://github.com/moq-dev/moq/issues/14291) lands on `moq-dev/moq` `main`:

- Verify unique regression vectors from `rattle/kongest`, `generated/kongest`, and [`parity/kongest`](/parity/kongest) are preserved in `moq-dev/moq`'s permanent `rs/kongest` tests.
- Add `[external.kongest]` in root [`snek.toml`](/snek.toml) (which brings `rand_pcg` and `kio` from that commit) and advance **all** `moq-dev/moq` `[external.*]` entries in root `snek.toml` (`kio`, `paths`, `kixel_net`, plus any earlier Wave 1 pins) together to one shared landed `moq-dev/moq` commit SHA so `snek` never sees duplicate crates across commits. Delete `rattle/kongest`, `rattle/rand_pcg`, `rattle/kongest.sh`, `generated/kongest`, `parity/kongest`, and `[upstream.moq.pins].kongest`.
- Remove the `kongest` and `moq` recipes from [`just/parity.just`](/just/parity.just), remove the `parity/kongest/Cargo.toml` / `moq.kongest` pin check from `snek/src/repo/test.rs`, and update [`Cargo.toml`](/Cargo.toml), [`quest.toml`](/quest.toml), `snek/src/testing/targets/test.rs`, and [`README.md`](/README.md), re-prove affected `kuic_*` and `webrtc_rate` dependents, upload updated MIR, and verify `just ci` and `just drift` pass.

## Waiting

- moq-dev/moq: [Graduate kongest from rattle2 as native Rattle (rs/kongest)](https://github.com/moq-dev/moq/issues/14291) lands on `moq-dev/moq` `main`. Check that issue `#14291` is closed on `moq-dev/moq`.

## Hosts

- linux - re-proving remaining `kuic_*` dependents requires `x86_64` Linux
- x86_64
