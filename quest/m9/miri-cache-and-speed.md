# [S] Cache per-crate Miri passes and shorten its two slowest tests

## Goal

`just miri` skips crates whose generated Rust, tests, and nightly Miri toolchain did not change, and no longer blocks for 10+ minutes on `rattle-track::tracks::never_costs_more_than_its_limit` and `boundary::interpreter::vectors`.

## Plan

- **Per-crate caching ([#119](https://github.com/kixel-ai/rattle2/issues/119)):** wire Miri as a cached target in whichever runner is current ([`mir2rs/tests/gate.py`](/mir2rs/tests/gate.py) or `snek test` once [snek test](/quest/m7/snek-test.md) lands), outside the `gate` tier, including the nightly toolchain, `MIRIFLAGS`, and `RUSTFLAGS` in the cache key. Keep `cargo miri nextest run`, the scalar pass of `h264_transform` and `wire_simd`, and `mir2rs --lib`.
- **Shorten the two stragglers ([#120](https://github.com/kixel-ai/rattle2/issues/120)):** reduce redundant group repetitions in `rattle-track::tracks::never_costs_more_than_its_limit` under `cfg!(miri)`, and split `boundary::interpreter::vectors` into parallel tests so nextest fans them out across cores. Document what (if anything) each `cfg!(miri)` reduction no longer covers.
- Measure before and after wall time and CPU time on a full run and an unchanged re-run.

## Closes

- [Skip Miri for crates whose generated Rust didn't change](https://github.com/kixel-ai/rattle2/issues/119)
- [Shorten the two tests that just miri waits for](https://github.com/kixel-ai/rattle2/issues/120)

## Related

- [snek test across targets](/quest/m7/snek-test.md) - absorbs `gate.py`'s targets including Miri
