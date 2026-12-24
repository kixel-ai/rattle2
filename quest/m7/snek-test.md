# [S] snek test across targets

## Goal

One command (`snek test`) runs a crate's tests on any target with per-crate pass caching, replacing `mir2rs/tests/gate.py` and the target scripts in `mir2rs/tests`.

Non-goals: Rattle proof mutant runners (`rattle/mutants.py`, `rattle/*/bugs.py`, `snek bugs`, `snek mutate`), which [drop planted-bug runners](/quest/m7/drop-planted-bug-runners.md) deletes. Translator negative tests stay in `mir2rs/tests/planted.py`.

## Plan

- **`snek test [--target host,asan,tsan,wasm32,armv7,miri,interp]`**
  - Replaces [`gate.py`](/mir2rs/tests/gate.py) and the scripts in [`mir2rs/tests`](/mir2rs/tests), apart from `simd_bench.sh` (which moves to [`snek rs bench`](/quest/m7/snek-bench-parity.md)) and `planted.py` (which stays as the translator negative test). `host` also covers the vector registers.
  - Keep what they check besides passing, such as that `spike` is refused on 32 bits.
  - Keep `miri` and `miri-scalar` out of what `just ci` runs, with `cargo miri nextest` for a process per test, and the report by which each crate's pass counts.
  - Keep `gate.py`'s cache of passes: the key of a crate has its generated Rust, its tests and what they read, the tools and the flags, and rustc's own lists show that nothing is missing.
  - An unsupported target, or one that ran no test, is an error. Without `--target`, name each one that the host can't run, and why, as [on a Mac](/README.md#on-a-mac).
  - Set `ASAN_OPTIONS=detect_leaks=1`. Without it a Mac finds no leaks, and says nothing.

**Decisions**

- Decided 2026-12-23: ✅ drop `snek bugs` and `snek mutate` (reversing the earlier report-only `snek mutate` pick) per [#124](https://github.com/kixel-ai/rattle2/issues/124) — Rattle's proofs replace proof-contract mutants; keep only `mir2rs/tests/planted.py` for translator bugs and fast unit tests inside `snek` (rejected: porting 27 `bugs.py` suites into `snek.toml` or keeping `snek mutate`).

## Related

- [Drop planted-bug and mutant runners](/quest/m7/drop-planted-bug-runners.md) - deletes `rattle/mutants.py` and `rattle/*/bugs.py` and supersedes `#67`

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
