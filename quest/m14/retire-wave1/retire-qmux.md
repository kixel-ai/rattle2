# [S] Retire qmux shadow port after moq graduation

## Goal

Once `moq-dev/moq` owns `qmux` (and its `qmux_*` and `kuic_{varint,fields,frame}` foundations) as native Rattle for both `rs/qmux` and `js/qmux` ([moq-dev/moq#14294](https://github.com/moq-dev/moq/issues/14294)), delete `rattle/qmux*`, `generated/qmux`, `parity/qmux`, and `qmux`'s drift pin from `rattle2`, repointing remaining `kuic_*` crates onto `moq-dev/moq` via pinned `[external.*]` entries.

## Plan

Steps once [moq-dev/moq#14294](https://github.com/moq-dev/moq/issues/14294) lands on `moq-dev/moq` `main`:

- Verify unique regression vectors from [`parity/qmux`](/parity/qmux) are covered by `moq-dev/moq`'s permanent Rust and JS QMux tests.
- Add pinned `[external.*]` entries in root [`snek.toml`](/snek.toml) for `kuic_varint`, `kuic_fields`, `kuic_frame` (and `qmux_*` if any ungraduated crate depends on them), and delete `rattle/qmux*`, `rattle/kuic_{varint,fields,frame}`, `generated/qmux`, `parity/qmux`, and `[upstream.moq.pins].qmux`.
- Update [`Cargo.toml`](/Cargo.toml), [`quest.toml`](/quest.toml), `mir2wasmgc` tests, and [`README.md`](/README.md), re-prove affected `kuic_*` dependents, upload updated MIR, and verify `just ci` and `just drift` pass.

## Waiting

- moq-dev/moq: [Graduate qmux from rattle2 as native Rattle (rs/qmux + js/qmux via snek js)](https://github.com/moq-dev/moq/issues/14294) lands on `moq-dev/moq` `main`. Check that issue `#14294` is closed on `moq-dev/moq`.

## Related

- [Eliminate silent WasmGC host-to-GC slice copies, strip test exports, and add WebCodecs RegionPool](/quest/m14/wasmgc-zero-copy-diagnostics.md) - removes the host→GC copy on `qmux::edge::Endpoint::handle_record` ahead of `js/qmux` cutover

## Hosts

- linux - re-proving remaining `kuic_*` dependents requires `x86_64` Linux
- x86_64
