# [S] Fix mir2rs 32-bit pointer provenance in Blob and width-dependent transmute

## Goal

Preserve Rust pointer provenance inside `mir2rs-rt`'s `rt::Blob` for every alignment containing pointers (32-bit `align == 8`, and all targets `align >= 16`), fix 32-bit x86 `align == 8` alignment where `align_of::<u64>() == 4`, and prevent `Intrinsic::Transmute` from emitting an unconditional compile-time `size_of` assertion failure on 32-bit targets when a size-guarded MIR branch transmutes between `usize`/`isize` and `u64`/`i64`.

Non-goals: proving Rattle's stdlib for 32-bit targets (Rattle's proof remains 64-bit only), adding `i686` as a CI target, or migrating `mir2rs` onto `rattle-ir` (owned by [`mir2rs-on-rattle-ir.md`](/quest/m13/mir2rs-on-rattle-ir.md)).

## Plan

### Verified defects

1. **`rt::Blob` strips pointer provenance on 32-bit `align == 8` and on ALL targets for `align >= 16`:**
   - [`mir2rs/src/emit.rs`](/mir2rs/src/emit.rs) (line 1031) emits `rt::Blob<{align}, {count}, {has_pointer}>` for enums and `MaybeUninit` aggregates.
   - [`mir2rs-rt/src/rt.rs`](/mir2rs-rt/src/rt.rs) (lines 365–404) only maps `Align<ALIGN, true>` to `*mut u8` via `pointer_units!` for `ALIGN == 8` on 64-bit and `ALIGN == 4` on 32-bit:
     - **32-bit (`wasm32`, `armv7`), `ALIGN == 8, HAS_POINTER == true`:** falls into `#[cfg(not(target_pointer_width = "64"))] units! { 8 u64 }` (line 374). Any enum or `MaybeUninit` with alignment 8 holding a pointer (e.g., `Result<Vec<u8>, u64>`, `Option<(NonNull<u8>, u64)>`) is stored as `[MaybeUninit<u64>; COUNT]`, stripping pointer provenance on every by-value copy. Miri missed this because [`snek/src/testing/targets.rs`](/snek/src/testing/targets.rs) (line 20) hardcodes `INTERPRETED = "x86_64-unknown-linux-gnu"`.
     - **All targets (64-bit and 32-bit), `ALIGN >= 16, HAS_POINTER == true`:** falls into `units! { 16 Aligned16<u128> }` (line 370) or `large_units!` `Unit32([u8; 32])` .. `Unit4096([u8; 4096])` (lines 393–400). Any enum or `MaybeUninit` with `align >= 16` holding a pointer (e.g., `Option<(Vec<u8>, u128)>`, `Option<(NonNull<u8>, Simd<u8, 16>)>`, or `#[repr(align(32))]` enums) copies pointers through integer/byte arrays, stripping provenance and failing Miri `-Zmiri-strict-provenance` even on `x86_64`.
     - **32-bit `i686` alignment hazard:** `units! { 8 u64 }` also relies on `align_of::<u64>() == 8`, which holds on `wasm32`/`armv7` but is `4` on `i686`.
2. **Width-dependent `Intrinsic::Transmute` fails to compile on 32-bit:**
   - [`mir2rs/src/body.rs`](/mir2rs/src/body.rs) (lines 1449–1459) checks `if a.size != c.size && b.size != d.size` (both 64-bit and 32-bit sizes differ) to emit `rt::abort()`, and otherwise unconditionally emits `rt::transmute::<From, To>(value)`.
   - [`mir2rs-rt/src/rt.rs`](/mir2rs-rt/src/rt.rs) (lines 319–324) enforces `const { assert!(size_of::<From>() == size_of::<To>()) };` inside `rt::transmute`.
   - Any valid MIR that branches on `size_of::<usize>()` and transmutes `usize <-> u64` (or `*const u8 <-> u64`) in the 64-bit branch has `a.size == c.size` (on 64-bit) and `b.size != d.size` (on 32-bit), causing a compile-time `const` panic when compiling generated Rust for `wasm32` or `armv7`.

### Implementation

- **Fix `rt::Blob` provenance and alignment ([`mir2rs-rt/src/rt.rs`](/mir2rs-rt/src/rt.rs), lines 354–404):**
  - Add `#[derive(Clone, Copy)] #[repr(C, align(8))] pub struct Aligned8<T>(pub T);` and use `Aligned8<u64>` for `Align<8, false>` on `#[cfg(not(target_pointer_width = "64"))]`.
  - Split `HAS_POINTER == true` vs `HAS_POINTER == false` for every alignment `>= size_of::<*mut u8>()`:
    - On 32-bit `Align<8, true>`: `#[derive(Clone, Copy)] #[repr(C, align(8))] pub struct PtrUnit8([MaybeUninit<*mut u8>; 2]);` (unit array of pointer-sized `MaybeUninit<*mut u8>` so provenance is preserved and uninitialized half-slots remain sound).
    - On all targets `Align<16, true>` and `Align<32, true>` .. `Align<4096, true>`: generate `#[derive(Clone, Copy)] #[repr(C, align($bytes))] pub struct PtrUnit$bytes([MaybeUninit<*mut u8>; $bytes / size_of::<*mut u8>()]);` (and similarly keep `MaybeUninit<u8>` or `Unit$bytes` for `HAS_POINTER == false`).
    - Verify `size_of` and `align_of` of every `Align<N, true/false>::Unit` equals `N` with compile-time `const` assertions on both 64-bit and 32-bit targets.
- **Fix width-dependent `Intrinsic::Transmute` ([`mir2rs/src/body.rs`](/mir2rs/src/body.rs), lines 1449–1459; [`mir2rs-rt/src/rt.rs`](/mir2rs-rt/src/rt.rs), lines 319–324):**
  - When `a.size == c.size && b.size == d.size`, keep emitting `rt::transmute::<From, To>(value)`.
  - When `a.size != c.size && b.size != d.size`, keep emitting `rt::abort()`.
  - When `a.size != c.size` differs from `b.size != d.size` (equal on only one pointer width), emit a width-gated helper `rt::transmute_or_abort::<From, To>(value)` that branches on `size_of::<From>() == size_of::<To>()` (constant-folded per target without a failing `const { assert!(...) }`, calling `abort()` on the mismatched pointer width and `read_unaligned()` on the matching width).
- **Tests:**
  - Add Miri strict-provenance unit tests in `mir2rs-rt` (and `mir2rs` integration tests) constructing, copying by value, and dereferencing pointers stored inside `rt::Blob<16, _, true>` (`Option<(*mut u8, u128)>`), `rt::Blob<32, _, true>` (`#[repr(align(32))]`), and (compiled for `wasm32-wasip1` / `armv7-unknown-linux-gnueabihf` + 32-bit Miri if supported) `rt::Blob<8, _, true>` (`Option<(*mut u8, u64)>`).
  - Add a `mir2rs` MIR fixture with a `size_of::<usize>() == 8`-guarded `transmute::<usize, u64>` and verify it compiles and executes cleanly on both 64-bit host and `wasm32` / `armv7-gnu`.
- **Proven vs tested:** Rattle proves 64-bit MIR; `mir2rs`, `mir2rs-rt`, Miri strict-provenance runs, and 32-bit `wasm32`/`armv7-gnu` builds are **tested** only.

## Related

- [Migrate mir2rs onto rattle-ir](/quest/m13/mir2rs-on-rattle-ir.md) - later `mir2rs` IR migration; this fix is independent and lands directly in `mir2rs` and `mir2rs-rt`

## Hosts

- linux - runs Miri strict-provenance tests, `wasm32` execution via `wasmtime`, `armv7-gnu` cross-compile checks, and `just ci`
- macos - `mini`, for host + `wasm32` / `armv7-gnu` checks
