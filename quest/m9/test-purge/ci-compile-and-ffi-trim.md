# [M] Fix mir2rs SIMD O3 compile bomb, cache legacy ffi, narrow snek-ffi matrices, and delete orphaned random_modules.py

## Goal

Eliminate the four remaining standalone CI wall-time and bloat sinks outside mutants, fixtures, and `[tests.crates]`: slim `mir2rs/src/test/simd.rs` in place to slash single-core `-O3` compilation from ~4m20s to ~25–35s without losing cross-target runtime execution, make `[tests.ffi]` hermetically cacheable in [`quest.toml`](/quest.toml) (ending 73.4s uncached reruns on 91% of CI runs), narrow `snek-ffi/python/test.sh` and `snek-ffi/libraries.sh` redundant replay fan-out, and delete orphaned [`rattle/wasm/tests/random_modules.py`](/rattle/wasm/tests/random_modules.py).

Non-goals: deleting legacy `ffi/` early (owned by [`delete-rust2`](/quest/m14/delete-rust2.md)), dropping AddressSanitizer/LeakSanitizer or free-threaded/ABI3 Python thread safety tests, or weakening SIMD register equivalence coverage.

## Plan

Decided 2026-12-25: ✅ include all four CI compile/FFI/orphan cleanups alongside mutants, fixtures, and target-matrix narrowing (rejected: keeping ~6,700 redundant SIMD monomorphizations in `mir2rs/src/test/simd.rs` or leaving `[tests.ffi]` uncached until `m14`).

- **Defuse the `mir2rs/src/test/simd.rs` `-O3` compile bomb in place ([`mir2rs/src/test/simd.rs`](/mir2rs/src/test/simd.rs)):**
  - Keep the SIMD register equivalence tests inside `mir2rs --lib` (`mir2rs/src/test/simd.rs`), because `[profile.dev.package.mir2rs] opt-level = 3` in [`Cargo.toml`](/Cargo.toml) applies to the entire `mir2rs` package anyway, `snek/src/tester/attempt.rs` runs `mir2rs --lib` filtered by `runtime: Some("simd")` on every SIMD target (`scalar`, `avx2`, `no-avx2`, `no-fma`, `simd128`, `neon`, `miri`), `snek/src/testing/workspace.rs::is_runtime` keys pass caches on `mir2rs/src/test/`, and `simd` is a private `#[cfg(test)]` module in `mir2rs/src/lib.rs`.
  - Slim the ~6,700 monomorphizations in place by ~6–8x without losing register, tail, sign, or cast coverage: drop duplicate `isize`/`usize` instantiations (same width/ops as `i64`/`u64` on 64-bit and `i32`/`u32` on 32-bit), narrow `each_length!` from `{1, 2, 3, 4, 8, 16, 17, 32, 64}` to `{1, 8, 17, 32}` (covering sub-register scalar, exact 128-bit, non-multiple tail, and exact 256-bit AVX2), and replace `casts()`'s 10×10 Cartesian type matrix with representative widening, narrowing, sign-flip, and identity pairs. Keep `registers_are_used_where_the_target_has_them`, `a_copy_for_avx2_runs_only_where_the_cpu_has_all_that_it_was_compiled_for`, and `interleaved_lanes` intact.
- **Pin and cache legacy `[tests.ffi]` ([`quest.toml`](/quest.toml), [`ffi/build.sh`](/ffi/build.sh)):**
  - Audit [`ffi/build.sh`](/ffi/build.sh), [`ffi/library.sh`](/ffi/library.sh), and [`ffi/test.sh`](/ffi/test.sh) to ensure the build and tests are 100% hermetic from `quest.toml`'s declared `paths` (pinned `rust2-ffi` from `flake.lock`, workspace `Cargo.lock` / `--locked`, no host-dependent state or network fetches), adding any missing `paths` entries.
  - Remove `cache = false` from `[tests.ffi]` in [`quest.toml`](/quest.toml) (currently 9% cache hit across 1,056 runs; 73.4s on every clean `just ci`; 15.55 task-wall hours / 21.57 CPU-hours per 4 days) so unchanged runs hit the shared cache until [`delete-rust2`](/quest/m14/delete-rust2.md) deletes `ffi/`.
- **Narrow `snek-ffi/python/test.sh` and `snek-ffi/libraries.sh` overlap:**
  - In [`snek-ffi/python/test.sh`](/snek-ffi/python/test.sh), run the full `python` (positional) + `python_names` (keyword) replays across `slab`, `moq_wire`, and `boundary` plus `mypy --strict` and `mypy.stubtest` on `newest` CPython; on `oldest` and `free-threaded`, run `test.py` (threads, borrows, drops), `MALLOC=pymalloc test.py stays` (allocation counts), and a `boundary` positional replay smoke check — cutting 18 redundant ASan replay runs to 8 while preserving ABI3, ABI3T, GIL-free, thread, leak, and stub checks.
  - In [`snek-ffi/libraries.sh`](/snek-ffi/libraries.sh), keep the cross-crate hand-written C/C++/Go tests (`test.c`, `test.cpp`, `library_test.go`), `all_called`/`all_called_cpp` symbol coverage, `sessions` cross-library type test, and Python refusal check, and replace the redundant full-`calls.txt` replay across all crates with a compact cross-crate smoke replay (individual crate `calls.txt` replays stay in `[tests.snek-ffi-c]`).
- **Delete orphaned `rattle/wasm/tests/random_modules.py`:**
  - Delete [`rattle/wasm/tests/random_modules.py`](/rattle/wasm/tests/random_modules.py) (536 lines; zero callers in `justfile` or `quest.toml`, plus its own `--planted` mode) and remove stale references in [`README.md`](/README.md) and [`rattle/wasm/specs/Run.antt`](/rattle/wasm/specs/Run.antt) (re-proving `rattle/wasm` only if comment edits affect a tracked proof input).
- **Verification & explicit trust base:**
  - Time cold `cargo test -p mir2rs --no-run`, warm cache-hit `[tests.ffi]` in `just ci`, `snek-ffi/python/test.sh`, and `snek-ffi/libraries.sh` via `quest gate` before and after.
  - Rattle proves all MIR on 64-bit; `mir2rs` SIMD lowering, `snek-ffi`, and legacy `ffi` bindings are **tested** only.

## Related

- [Remove rust2 from this repository](/quest/m14/delete-rust2.md) - eventually deletes legacy `ffi/` and `[tests.ffi]`

## Hosts

- linux - `mir2rs` AVX2 SIMD tests and `snek-ffi` ASan/CPython matrices run on x86-64 Linux
- x86_64
