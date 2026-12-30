# [S] Retire qmux shadow port after moq graduation

## Goal

Once `moq-dev/moq` owns `qmux` and its full transitive closure (`qmux`, `qmux_{wire,half,order,streams,connection}`, `kuic_{varint,base,ack,fields,frame,params,buffer}`, and `slab_store`, reusing `kio` from `#13783` and `rangemap` from `retire-moq-mux`) as native Rattle for `rs/qmux` (re-filed after `moq-dev/moq#14294` closed `NOT_PLANNED`; `js/qmux` decoupled behind [the web backend cutover](/docs/mir2llvm.md#for-the-web)), delete those shadow ports, `generated/qmux`, `generated/kuic_base`, `generated/kuic_buffer`, `kuic_buffer/` (`rattle-kuic-buffer`), `parity/qmux`, `parity/kuic`, and `[upstream.moq.pins].qmux` from `snek`, repointing remaining dependents (`kuic_*`, `wire_simd`, `native_crypto`, `native_kuic_provider`, `slab`, `cancellation`, `track_*`, `worker`) onto `moq-dev/moq` via pinned `[external.*]` entries.

## Plan

Steps once native-Rattle `rs/qmux` lands on `moq-dev/moq` `main`:

- Verify unique regression vectors from [`parity/qmux`](/parity/qmux) and [`parity/kuic`](/parity/kuic) (`kuic_base`/`kuic_buffer`) are covered by `moq-dev/moq`'s permanent Rust tests, and update [`just/ffi.just`](/just/ffi.just) (`cp rattle/qmux/mir/calls.txt`) / migrate JS varint vectors before deleting `rattle/qmux`.
- Add pinned `[external.*]` entries in root [`snek.toml`](/snek.toml) for every moved crate still depended on by ungraduated `snek` crates (`kuic_varint`, `kuic_base`, `kuic_ack`, `kuic_fields`, `kuic_frame`, `kuic_params`, `kuic_buffer`, `slab_store`, `qmux_half`, `qmux_order`, `qmux_streams`) and advance **all** `moq-dev/moq` `[external.*]` entries in root `snek.toml` together to one shared landed `moq-dev/moq` commit SHA so `snek` never sees duplicate crates across commits.
- Before deleting `parity/kuic` and `parity/qmux`, move the shared files still compiled by staying `kuic_*` harnesses: move `parity/kuic/src/harness.rs` to a shared location under `parity/` (repointing `#[path]` in `parity/kuic_ids/src/lib.rs`, `parity/kuic_recovery/src/lib.rs`, `parity/kuic_streams/src/lib.rs`, and `parity/kuic_wire/src/lib.rs`) and move `parity/qmux/src/{edge,explain}.rs` into `parity/kuic_streams/src/` (repointing `parity/kuic_streams/src/lib.rs`).
- Delete `rattle/qmux`, `rattle/qmux_{wire,half,order,streams,connection}`, `rattle/kuic_{varint,base,ack,fields,frame,params,buffer}`, `rattle/slab_store`, `generated/qmux`, `generated/kuic_base`, `generated/kuic_buffer`, `kuic_buffer/`, `parity/qmux`, `parity/kuic`, and `[upstream.moq.pins].qmux` (keeping `[upstream.moq.pins]."quic-base"` and `"quic-assembler"` until `kuic_ids`, `kuic_recovery`, and `kuic_wire` graduate).
- Update [`Cargo.toml`](/Cargo.toml), [`quest.toml`](/quest.toml), `snek/src/testing/targets/test.rs`, `mir2llvm/tests/web.rs`, and [`README.md`](/README.md), re-prove remaining dependents (`kuic_*`, `wire_simd`, `native_crypto`, `native_kuic_provider`, `slab`, `cancellation`, `track_*`, `worker`), upload updated MIR, and verify `just ci` and `just parity kuic_ids kuic_recovery kuic_streams kuic_wire` pass and `just drift` no longer lists `qmux`.

## Waiting

- moq-dev/moq: native-Rattle `rs/qmux` graduation ([moq-dev/moq#14984](https://github.com/moq-dev/moq/issues/14984), replacing closed-`NOT_PLANNED` [moq-dev/moq#14294](https://github.com/moq-dev/moq/issues/14294)) lands on `moq-dev/moq` `main`. Check `gh issue view 14984 --repo moq-dev/moq --json state` and `moq-dev/moq` `main` for native-Rattle `rs/qmux` and migrated `parity/qmux` + `parity/kuic` vectors.

## Required

- [Retire moq_auth shadow port after moq graduation](/quest/m14/retire-moq-auth.md) - replaces local `rattle/kio` with `[external.kio]` first so `qmux_{order,streams}`'s transitive `kio` dependency does not hit `Error::Clash`
- [Retire moq_mux_core and moq_jitter shadow ports after moq graduation](/quest/m14/retire-wave1/retire-moq-mux.md) - moves `rangemap` into `moq-dev/moq` first so `qmux_half` and `kuic_base` reuse one canonical external copy

## Related

- [Eliminate silent WasmGC host-to-GC slice copies (done, and that backend is deleted), strip test exports, and add WebCodecs RegionPool](/docs/mir2llvm.md#for-the-web) - the wasm32 backend lends `qmux::edge::Endpoint::handle_record` its bytes without a copy, ahead of `js/qmux` cutover

## Hosts

- linux - re-proving remaining `kuic_*`, `slab_store`, and `qmux_*` dependents requires `x86_64` Linux
- x86_64
