# [M] Upgrade mir2rs codegen performance and generalize 32-bit (armv7) support

## Goal

Eliminate `mir2rs`'s main codegen bottlenecks (inline hints, redundant zero-initialization, `rt::Blob` copies/alignment, `gep inbounds` / `NonNull` hints, branchless `select_unpredictable`, and SIMD `ToBitmask`) and generalize 32-bit little-endian target support beyond `wasm32` to include `armv7`, verified across `spike`, `boundary`, `comb`, `wait`, and `kongest` with debug `ub_checks`, release, ASan, Miri, `wasm32`, `armv7` cross-build, and planted bugs.

## Plan

- Propagate `#[inline]`, `#[inline(always)]`, `#[inline(never)]`, and `#[cold]` attributes from [`rattle/mirtext`](/rattle/mirtext) into generated `mir.rs`, and emit `#[inline]` on thin wrapper functions in `api.rs`.
- Replace unconditional `rt::zeroed()` local initialization in [`mir2rs/src/body.rs`](/mir2rs/src/body.rs) with definite-assignment tracking or `MaybeUninit` where locals are written before read.
- Optimize `rt::Blob` and enum representations: use integer storage units for pointer-free `rt::Blob` types (preserving pointer-typed units where pointers exist so LLVM retains provenance) with aligned `read`/`write`, or `#[repr(C)] union` enums so LLVM eliminates byte-wise copies and sees field alignment.
- Emit `gep inbounds` (`add`/`offset` instead of `wrapping_add` where Rattle proved in-bounds) and `NonNull` `assert_unchecked` hints on 64-bit targets (preserving safe checked behavior on 32-bit until 32-bit `core`/`alloc` verdicts exist), plus `select_unpredictable` and SIMD `ToBitmask` lowering where MIR uses them.
- Generalize 32-bit little-endian target support in [`mir2rs/src/layout.rs`](/mir2rs/src/layout.rs) and [`mir2rs/src/emit.rs`](/mir2rs/src/emit.rs) beyond `wasm32` to include `armv7`, fixing `u128` 16-byte alignment assumptions so `kongest` compiles cleanly for `armv7-unknown-linux-gnueabihf` (or `armv7` target).
- Verify across `spike`, `boundary`, `comb`, `wait`, and `kongest` in debug (`ub_checks`), release, ASan, Miri, `wasm32`, and `armv7` cross-build; add planted translator bugs confirming each optimization's safety checks fail when broken, and record before/after `swole` instruction counts explaining the change.

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
