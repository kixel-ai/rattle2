# [M] Eliminate snek test translation, cross-compile, and cache-bust overhead

## Goal

Cut warm `snek test` overhead from 12.8 s wall / 48.7 CPU-s to `<1.5 s`, single-crate `just test CRATE --target debug` from 8.6 s to `<1 s`, and cold/profile-edit `[tests.crates]` rebuilds by 5×+ by translating lazily via `snek`'s Rust cache, sharing one build across `no-avx2` and `no-fma`, extracting a zero-dependency `mir2rs-rt` crate, scoping `passes.rs` profile invalidation, and persisting locked per-target Cargo dirs.

Non-goals: changing which targets or crates `snek test` covers, weakening `check_read`/`check_written` soundness checks, or fixing `moq_session`-specific slow tests ([#323](https://github.com/kixel-ai/rattle2/issues/323), [#339](https://github.com/kixel-ai/rattle2/issues/339)).

## Plan

Decided 2026-12-25:
- ✅ Extract `mir2rs/src/{rt.rs,simd.rs,test/*}` into a zero-dependency workspace crate `mir2rs-rt` so SIMD and 32-bit runtime targets stop cross-compiling `rattle-ir` (`-O3`), `serde`, `toml`, `tempfile`, `rattle-fixtures`, and the `mir2rs` translator for `wasm32-wasip1`, `aarch64-musl`, `armv7-musl`, and x86-64 SIMD variants (rejected: keeping runtime tests inside `mir2rs` with the `workspace::check_runtime` workaround).
- ✅ Reuse [`snek/src/rs.rs`](/snek/src/rs.rs)'s existing `cache::Cache` for `Checkout::translate` rather than introducing a second Rust-emission cache, and translate only the crates in the requested `packages` closure.
- ✅ Persist locked per-target Cargo directories under `.tmp/targets/crates/<target>` instead of deleting all 14 target directories in `Scratch::drop`, keeping `tsan`'s `-Zbuild-std` and `generated/*/build.rs` fingerprints warm across runs (rejected: ephemeral per-run target dirs).

Implementation:

- **Lazy, cached translation in `snek test` ([`snek/src/tester.rs`](/snek/src/tester.rs), [`snek/src/tester/checkout.rs`](/snek/src/tester/checkout.rs), [`snek/src/rs.rs`](/snek/src/rs.rs)):**
  - Collect only the generated crates reachable in `packages`'s dependency closure (instead of unconditionally translating all 54 generated crates × 2 for `is_for_size = false, true`).
  - Route `snek::rs::write` (or a dedicated `rs::digest_and_write`) through [`snek/src/rs.rs`](/snek/src/rs.rs)'s existing `cache::Cache`, computing `own_bytes()` once per `snek test` run rather than per crate, so cache-hit crates compute `(written_digest, is_documented)` without running `mir2rs` and without writing scratch files unless `check_written` needs them after a Cargo build.
- **Share one build across `no-avx2` and `no-fma` ([`snek/src/testing/targets.rs`](/snek/src/testing/targets.rs), [`snek/src/tester/attempt.rs`](/snek/src/tester/attempt.rs), [`snek/src/tester.rs`](/snek/src/tester.rs)):**
  - `no-avx2` and `no-fma` compile with identical compiler flags (`opt-level=2`, no `RUSTFLAGS`, host triple) and differ only in `QEMU_CPU` (`qemu64` vs `Haswell-noTSX,-fma`). Build once into a shared target dir (`no-avx2-fma` or `host-simd-qemu`) and run the resulting test binaries under each `QEMU_CPU` without double-compiling.
- **Extract zero-dependency `mir2rs-rt` ([`Cargo.toml`](/Cargo.toml), [`mir2rs/Cargo.toml`](/mir2rs/Cargo.toml), [`mir2rs/src/lib.rs`](/mir2rs/src/lib.rs), [`snek/src/testing/workspace.rs`](/snek/src/testing/workspace.rs), [`snek/src/tester/attempt.rs`](/snek/src/tester/attempt.rs), [`snek/src/testing/targets.rs`](/snek/src/testing/targets.rs), [`quest.toml`](/quest.toml), [`rattle/first_programs.sh`](/rattle/first_programs.sh), [`rattle/corpus.py`](/rattle/corpus.py), [`rattle/corpus/third_party.sh`](/rattle/corpus/third_party.sh), [`rattle/corpus/run.py`](/rattle/corpus/run.py), [`rattle/corpus/bench.py`](/rattle/corpus/bench.py)):**
  - Move `mir2rs/src/rt.rs`, `mir2rs/src/simd.rs`, and `mir2rs/src/test/*` into a zero-dependency workspace member `mir2rs-rt` (listed in `TOOLS` and kept out of `mir2rs`'s `-O3` translator dependency graph; `mir2rs::runtime()` reads `mir2rs-rt`'s `rt.rs` and `simd.rs` via `include_str!`).
  - Point `snek test`'s `Part::Runtime` at `mir2rs-rt` (`cargo test --lib -p mir2rs-rt`), simplify `Workspace::runtime()`, and remove `workspace::check_runtime` (the crate boundary now enforces runtime-only isolation structurally).
  - Add `-p mir2rs-rt` to `[tests.tools]`'s `run` command in [`quest.toml`](/quest.toml) so non-SIMD runtime unit tests (futex waits, saturating casts, `compare_bytes`) continue running natively on x86-64/macOS hosts, and add `mir2rs-rt/**` wherever any path under `mir2rs/` is listed in [`quest.toml`](/quest.toml) (including `[tests.mir2llvm]`'s `mir2rs/src/**` and `[setup.snek]`'s `inputs` if present).
  - Update the five ungated scripts that directly copy or mount `mir2rs/src/{rt,simd}.rs` ([`rattle/first_programs.sh`](/rattle/first_programs.sh), [`rattle/corpus.py`](/rattle/corpus.py), [`rattle/corpus/third_party.sh`](/rattle/corpus/third_party.sh), [`rattle/corpus/run.py`](/rattle/corpus/run.py), [`rattle/corpus/bench.py`](/rattle/corpus/bench.py)) to read from `mir2rs-rt/src/`.
- **Scope `passes.rs` profile invalidation and rate-limit `forget()` ([`snek/src/tester/passes.rs`](/snek/src/tester/passes.rs)):**
  - In `passes::manifest()`, strip `[profile.*.package.*]` from `self.host` (keeping global `[profile.{dev,release}]` settings in `self.host`), and include in each crate's `of_crate()` key only the `[profile.*.package.<pkg>]` entries whose `<pkg>` appears in that crate's Cargo dependency closure — preventing unrelated `[profile.dev.package.<tool>]` additions (like PR #321's `mir2llvm-tv`) from invalidating all ~840 passes in `~/.cache/rattle2-ci`.
  - Rate-limit `passes.forget()`'s full-directory scan of `~/.cache/rattle2-ci` (27k+ files) to at most once per 24 hours via a timestamp stamp file.
- **Persist locked per-target Cargo directories ([`snek/src/tester/scratch.rs`](/snek/src/tester/scratch.rs), [`snek/src/tester/attempt.rs`](/snek/src/tester/attempt.rs)):**
  - Store each target's Cargo `--target-dir` under `.tmp/targets/crates/<target>` guarded by a per-target `flock` (falling back to a temp dir only if another process in the same checkout already holds that target's lock), keeping `tsan`'s `-Zbuild-std` and `generated/*/build.rs` artifacts warm across runs while keeping `TMPDIR` and the jobserver FIFO in `Scratch`.
- **Verification (tested, not proven):**
  - Benchmark warm `snek test slab --target debug`, warm full-target `snek test`, cold `no-avx2,no-fma`, and cold `simd128`/`neon`/`armv7` runtime tests via `quest gate` before and after.
  - Add unit tests in `snek/src/tester/test.rs` verifying that editing an unrelated `[profile.dev.package.other]` does NOT change `slab`'s pass key while editing `[profile.dev.package.slab]` or `[profile.dev]` DOES change it.
  - Run `just ci`, `rattle/first_programs.sh`, and verify the updated `mir2rs-rt/src/` mounts in `rattle/corpus.py` / `rattle/corpus/third_party.sh`.

## Hosts

- linux - verifies `no-avx2`/`no-fma` QEMU, `tsan`, `armv7`, `neon`, and `wasm32` targets
- x86_64

## Related

- [moq_session's range tests take two minutes of CPU in debug](https://github.com/kixel-ai/rattle2/issues/323) - orthogonal `moq_session` debug test runtime
- [moq_session's release model tests pass snek's CPU limit on a busy host](https://github.com/kixel-ai/rattle2/issues/339) - orthogonal `moq_session` release test runtime
