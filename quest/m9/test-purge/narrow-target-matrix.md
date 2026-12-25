# [M] Narrow wasm32/armv7 emulator execution, release-only heavy loops, and doctest checks

## Goal

Cut `[tests.crates]` CI CPU and wall time substantially without losing 32-bit translator coverage or protocol/SIMD/ASan fuzz coverage: execute `wasm32` (`wasmtime`) and `armv7` (`qemu-arm`) tests only on ~11 representative translator-coverage and 32-bit-shipping crates while compile-checking all remaining crates on both targets; run heavy random/`klaw` simulation loops at compact smoke counts on unoptimized `debug` and emulated `wasm32`/`armv7` via an explicit `snek` env var while keeping full counts on `release`, ASan, and all SIMD targets; drop duplicate `release` doctests; and fix `has_example` to ignore non-Rust fences.

Non-goals: dropping 32-bit compilation checks (`wasm32-wasip1`, `wasm32-unknown-unknown`, `armv7-unknown-linux-musleabihf`, `armv7-unknown-linux-gnueabihf`), weakening `debug`/`release`/`asan`/`tsan`/`miri` or SIMD (`scalar`/`avx2`/`no-avx2`/`no-fma`/`simd128`/`neon`) coverage, or duplicating open PR [`#296`](https://github.com/kixel-ai/rattle2/pull/296) (`moq_session::interpreter` debug script count).

## Plan

Decided 2026-12-25: ✅ run `wasm32` (`wasmtime`) and `armv7` (`qemu-arm`) execution only on ~11 translator-coverage and 32-bit-shipping crates (compile-checking the rest), use an explicit `SNEK_SMOKE=1` env var for compact smoke counts on unoptimized `debug` and emulated `wasm32`/`armv7` (keeping full counts on `release`, SIMD, and ASan), drop duplicate `release` doctests, and fix `verdict.rs::has_example` to ignore non-Rust fences (rejected: keeping emulator execution on all 45 crates; keeping the target matrix unchanged).

- **Narrow `wasm32` and `armv7` emulator execution vs. build-check ([`snek/src/testing/targets.rs`](/snek/src/testing/targets.rs), `snek/src/testing/`, [`README.md`](/README.md)):**
  - Restrict `wasm32` (`wasmtime`) and `armv7` (`qemu-arm`) test **execution** to the ~11 representative translator-coverage and 32-bit-shipping crates: `boundary`, `kongest`, `moq_wire`, `moq_auth`, `moq_mux_core`, `moq_mux_fmp4`, `slab` (shipped to `wasm32-wasip1` in [`ffi/src/lib.rs`](/ffi/src/lib.rs)), `kuic_base`, `h264_transform`, `wire_simd`, and `rbsp`.
  - Keep `is_only_built = true` compilation checks for all remaining 32-bit-eligible crates on `wasm32-wasip1`, `wasm32-unknown-unknown` (`web`), `armv7-unknown-linux-musleabihf`, and `armv7-unknown-linux-gnueabihf` (`armv7-gnu`), and preserve `refuses = Some("spike")` so 64-bit-only refusal stays verified on both 32-bit targets.
  - Keep `snek test wasm32 <crate>` / `snek test armv7 <crate>` usable on demand when explicitly requested for any crate.
  - Update [`README.md`](/README.md) rows for crates switched from executed to compile-checked on `wasm32`/`armv7` (such as `comb`, `kuic_*`, `qmux`, `wait`, `hls`, `fanout`) so documentation states accurately what is executed vs. compile-checked on 32-bit targets.
- **Use an explicit smoke-count env var on `debug` and 32-bit emulators (keeping full counts on `release`, SIMD, and ASan):**
  - Because `Target::optimized()` in [`snek/src/testing/targets.rs`](/snek/src/testing/targets.rs) only sets `CARGO_PROFILE_{DEV,TEST}_OPT_LEVEL` and leaves `debug_assertions` enabled for `scalar`, `avx2`, `simd128`, `neon`, and `asan`, do **not** gate counts on `#[cfg(not(debug_assertions))]` (which would shrink SIMD and ASan coverage).
  - Instead, set an explicit compile-time environment variable (e.g., `SNEK_SMOKE=1`, hashed into `Target::settings()` via `self.environment`, which Cargo receives during compilation) ONLY on unoptimized `debug` and emulated `wasm32`/`armv7` targets in [`snek/src/testing/targets.rs`](/snek/src/testing/targets.rs), while keeping `cfg!(miri)` for Miri. Read it at compile time via `option_env!("SNEK_SMOKE").is_some()` (not `std::env::var`, since `snek`'s `run_test` clears runtime env and `wasmtime` does not forward host env).
  - Across the heavy randomized/property test suites outside `moq_session::interpreter` (already trimmed by PR [`#296`](https://github.com/kixel-ai/rattle2/pull/296)): [`generated/qmux/tests/endpoints.rs`](/generated/qmux/tests/endpoints.rs), [`generated/moq_ietf_session/tests/endpoints.rs`](/generated/moq_ietf_session/tests/endpoints.rs) & [`generated/moq_ietf_session/tests/interpreter.rs`](/generated/moq_ietf_session/tests/interpreter.rs), [`generated/h264_transform/tests/original.rs`](/generated/h264_transform/tests/original.rs), [`generated/rbsp/tests/reference.rs`](/generated/rbsp/tests/reference.rs), [`generated/wire_simd/tests/reference.rs`](/generated/wire_simd/tests/reference.rs), [`generated/comb/tests/original.rs`](/generated/comb/tests/original.rs), and [`generated/moq_session/tests/datagrams.rs`](/generated/moq_session/tests/datagrams.rs) & [`generated/moq_session/tests/listing.rs`](/generated/moq_session/tests/listing.rs), run compact deterministic smoke counts (`~10–25` iterations/scripts) when `option_env!("SNEK_SMOKE").is_some()` or `cfg!(miri)` is true, while `release`, `asan`, all SIMD targets (`scalar`, `avx2`, `simd128`, `neon`), and direct `cargo test` continue running the full randomized corpus with `ub_checks` intact.
- **Drop duplicate `release` doctests and fix `has_example` ([`snek/src/testing/targets.rs`](/snek/src/testing/targets.rs), [`snek/src/testing/verdict.rs`](/snek/src/testing/verdict.rs)):**
  - Set `has_docs: false` on `release` in [`snek/src/testing/targets.rs`](/snek/src/testing/targets.rs), keeping `has_docs: true` on `debug` only.
  - Fix `has_example` in [`snek/src/testing/verdict.rs`](/snek/src/testing/verdict.rs) to track fence open/close and ignore non-Rust fenced blocks (such as ````text`, ````plain`, ````sh`, ````toml`, ````json`, ````ignore`) so comment diagrams no longer trigger pointless `cargo test --doc` builds; add unit tests in [`snek/src/testing/verdict/test.rs`](/snek/src/testing/verdict/test.rs) and update [`snek/src/testing/targets/test.rs`](/snek/src/testing/targets/test.rs).
- **Verification & explicit trust base:**
  - Measure `[tests.crates]` before/after wall and CPU time via `quest gate` on x86-64 Linux and verify `just ci` passes.
  - Rattle proves all MIR on 64-bit; target matrix compilation, emulator execution, and randomized property tests are **tested** only.

## Related

- [Test moq_session with fewer random scripts under debug checks](https://github.com/kixel-ai/rattle2/pull/296) - trims `moq_session::interpreter` debug script count separately
- [Zero-patch AnTT 32-bit verdict linker (verdict32)](/quest/m12/verdict32/linker.md) - 32-bit shipping crates remain covered by `wasm32`/`armv7` execution

## Hosts

- linux - `armv7` (`qemu-arm`), `neon` (`qemu-aarch64`), `no-avx2`/`no-fma` (`qemu-x86_64`), and `wasm32` (`wasmtime`) run on x86-64 Linux
- x86_64
