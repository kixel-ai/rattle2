# [S] Make mir2rs fail closed on 32-bit targets and eliminate global allow_avx2 feature leakage

## Goal

Close [`#653`](https://github.com/kixel-ai/snek/issues/653) and eliminate two silent soundness/API footguns in [`mir2rs`](/mir2rs) and [`mir2rs-rt`](/mir2rs-rt):

1. **Eliminate 32-bit `rt::unreachable()` UB and silent dead 64-bit `Switch` arms:** make `rt::unreachable()` abort on 32-bit targets (matching `rt::must` and preserving the settled safe 32-bit fallback in [`quest/README.md`](/quest/README.md) and [`docs/testing.md`](/docs/testing.md)), emit compile-time 32-bit range checks (`rt::word`/`rt::signed_word`) for `Statement::Switch` arms on `usize`/`isize` (matching `mir2rs/src/ops.rs:321-333`'s existing literal check, leaving 64-bit atomics to the existing `at_atomic` alignment check), and fix `target_check()`'s triple parsing and coverage.
2. **Close `#653` and stop Cargo feature unification from leaking global mutable `allow_avx2`:** fix the late-probe atomic race in [`mir2rs-rt/src/simd.rs`](/mir2rs-rt/src/simd.rs), remove `#[cfg(feature = "sets")] pub use crate::simd::allow_avx2;` from generated public APIs (moving test-only set switching behind an internal checked `cfg`), fix `two_sets!()`'s `+avx2`-without-`+fma` guard, and replace blanket `#[allow(unexpected_cfgs)]` with `cargo::rustc-check-cfg`.

Non-goals: proving 32-bit `core`/`alloc`/`std` in Rattle (tracked in [`kixel-ai/rattle#11`](https://github.com/kixel-ai/rattle/issues/11)), changing 64-bit unchecked fast paths (`rt::must` / `rt::unreachable` stay unchecked on 64-bit where Rattle's proof holds), or modifying `rpkg` schema (v2 `usize::BITS`/`to_*_bytes` flags integrate in [`rpkg-v2-interface-and-mir2rs-soundness.md`](/quest/m12/rpkg-v2-interface-and-mir2rs-soundness.md)).

## Plan

Decided 2026-12-28 (maintainer, `/quest-plan`, PR `#659`):
- ✅ Preserve [`quest/README.md`](/quest/README.md)'s settled safe 32-bit fallback (so all crates — including 32-bit-tested crates with stand-ins, callbacks, or aligned `AtomicU64` like `rattle/boundary` — continue to build and run on `wasm32`/`armv7`/`i686` with checked overflow aborts and zero new manifest key), while making `rt::unreachable()` abort via a `const extern "C" fn` on `#[cfg(not(target_pointer_width = "64"))]` (matching `rt::must` / `overflow()`) and checking `Statement::Switch` `usize`/`isize` arm constants with `rt::word`/`rt::signed_word` (instead of keying a `compile_error!` on conservative `EffectFlags::NEEDS_64BIT`, which sets `EffectFlags::ALL` on stand-ins/indirect calls and 64-bit atomics) (rejected: breaking the settled 32-bit fallback with a default `compile_error!` or keying `compile_error!` on `EffectFlags::NEEDS_64BIT`; leaving `unreachable_unchecked()` active on 32-bit).
- ✅ Fix `#653`'s `CHOSEN` atomic race AND delete the public `sets` Cargo feature (`#[cfg(feature = "sets")] pub use crate::simd::allow_avx2`), gating dual-set test dispatch behind an internal `#[cfg(mir2rs_test_sets)]` checked via `cargo::rustc-check-cfg` so `--all-features` or transitive feature unification in `kodecs`/`moq` can never leak a process-wide mutable toggle into public Rust APIs (rejected: keeping `pub fn allow_avx2` behind a public Cargo feature).

Implementation steps:

1. **Harden 32-bit safety in [`mir2rs-rt/src/rt.rs`](/mir2rs-rt/src/rt.rs) and [`mir2rs/src/boundary.rs`](/mir2rs/src/boundary.rs):**
   - Guard `rt::unreachable()` (`mir2rs-rt/src/rt.rs:42-48`) so `#[cfg(target_pointer_width = "64")]` uses `core::hint::unreachable_unchecked()` while `#[cfg(not(target_pointer_width = "64"))]` calls a `#[cold] #[inline(never)] const extern "C" fn` abort (preserving `const fn` usability and matching `rt::must`).
   - In `Statement::Switch` (`mir2rs/src/body.rs:609-630`), when switching on `usize` or `isize`, validate arm constants against 32-bit pointer width via `rt::word`/`rt::signed_word` (matching `ops::literal` at `mir2rs/src/ops.rs:321-333`, failing compilation on 32-bit only when an arm constant actually exceeds 32 bits, while leaving `AtomicU64` to the existing `at_atomic` alignment check and leaving stand-in/callback crates like `boundary` unaffected).
   - Fix `target_check()` (`mir2rs/src/boundary.rs:789-807`): parse actual target triples in `#![targets(...)]` (refusing unknown target strings instead of hardcoding `64-bit little-endian`), collect crate names from all reached items/interfaces (not only `function_text()`), and run `target_check()` even when `request.modules.is_empty()`.

2. **Fix `#653` and eliminate global `allow_avx2` feature leakage ([`mir2rs-rt/src/simd.rs`](/mir2rs-rt/src/simd.rs), [`mir2rs/src/config.rs`](/mir2rs/src/config.rs), [`mir2rs/src/fold.rs`](/mir2rs/src/fold.rs), [`mir2rs/src/lib.rs`](/mir2rs/src/lib.rs), [`snek/tests/consumer/Cargo.toml`](/snek/tests/consumer/Cargo.toml)):**
   - In [`mir2rs-rt/src/simd.rs:1820-1871`](/mir2rs-rt/src/simd.rs#L1820-L1871), use `compare_exchange` (or an explicit `FORCED_BUILD` / `AUTO_UNKNOWN` / `AUTO_AVX2` / `AUTO_BUILD` state machine) in `look()` so a late CPU probe that read `AUTO_UNKNOWN` before an explicit `allow_avx2(false)` override can **never** overwrite `FORCED_BUILD` with `AUTO_AVX2`. Add the deterministic concurrency regression test requested in `#653` (pausing a probe after its unknown read, forcing `BUILD`, then resuming the probe).
   - Remove `#[cfg(feature = "sets")] pub use crate::simd::allow_avx2;` (`mir2rs/src/config.rs:171-174`) and remove `[features] sets = []` from consumer crates (`snek/tests/consumer/Cargo.toml`, `generated/*/Cargo.toml`, `snek/src/testing/targets.rs`), switching internal `no-avx2` test harnesses to `#[cfg(mir2rs_test_sets)]` (declared via `cargo::rustc-check-cfg=cfg(mir2rs_test_sets)`). File a note/issue for `moq-dev/kodecs` (`kodecs-h264`) if its `sets` test harness uses `allow_avx2` when this lands.
   - Fix `two_sets!()` (`mir2rs/src/fold.rs:17`) to check `not(all(target_feature = "avx2", target_feature = "fma"))` so `-C target-feature=+avx2` without `+fma` does not silently disable runtime FMA dispatch.
   - Emit `cargo::rustc-check-cfg=cfg(mir2rs_scalar)` from `mir2rs::build()` / consumer `build.rs` and remove blanket `#[allow(unexpected_cfgs)]` (`mir2rs/src/config.rs:157-160`, `mir2rs/src/lib.rs:41`) so `--cfg mir2rs_scalars` typos fail/warn loudly.

3. **Verification (proven vs tested):**
   - **Proven:** Rattle's 64-bit MIR proofs are unchanged; 32-bit execution remains **tested only**.
   - **Tested only:** Add unit tests covering: (a) deterministic `#653` probe-vs-override interleaving in `mir2rs-rt`, (b) `rt::unreachable()` aborting cleanly on 32-bit (`wasm32`/`armv7`/Miri `i686`) instead of UB, (c) 64-bit `usize` `Switch` arm failing 32-bit compilation and unknown `#![targets(...)]` refused in [`mir2rs/tests/refuse.rs`](/mir2rs/tests/refuse.rs) while 32-bit-tested crates like `boundary` keep building and passing on `wasm32`/`armv7`, (d) `two_sets!()` under `+avx2` without `+fma`, and (e) consumer crate compiled with `--all-features` exposing no `allow_avx2` item. Run `just ci` and `just miri`.

## Closes

- [mir2rs: a late CPU probe can undo allow_avx2(false) in parallel tests](https://github.com/kixel-ai/snek/issues/653) - fixes the `CHOSEN` atomic race and removes public `sets` feature leakage

## Related

- [Bump rpkg schema v2 to fix From/TryFrom UB, callback silent aborts, and interface blind spots](/quest/m12/rpkg-v2-interface-and-mir2rs-soundness.md) - adds compiler-derived `usize::BITS` / `to_*_bytes` layout-sensitivity flags for 32-bit refusal

## Hosts

- linux - runs `mir2rs-rt`, `wasm32`, `armv7`, `avx2`/`no-avx2`/`no-fma`, Miri, and `just ci`
