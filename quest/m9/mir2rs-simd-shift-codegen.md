# [S] Lower uniform SIMD shifts to scalar shift in mir2rs

## Goal

Eliminate out-of-line 16- and 32-lane SIMD shift calls and runtime per-lane uniformity checks (`amounts.iter().all(...)`) in `mir2rs` for uniform/splat shifts across `wasm32 +simd128`, x86-64 SSE2/AVX2, and AArch64 NEON (under both `Goal::Speed` and `Goal::Size`) without regressing variable per-lane shift semantics or `wasm32` bundle size.

Non-goals: changing Rattle's stdlib (`core/src/simd/integers.rt`), relaxing modulo-lane-width wrapping or variable per-lane shift semantics, marking `shift_each_in` `#[inline(never)]` (unsound with `Avx2` `target_feature`), breaking [`a_small_crate_always_inlines_nothing`](/mir2rs/tests/runs.rs#L408-L431) under `Goal::Size`, or gating [`release-snek-v0-2-0.md`](/quest/m19/release-snek-v0-2-0.md).

## Plan

Decided 2026-12-27 (triage, `/quest-plan`):
- ✅ Standalone `[S]` quest in `quest/m9/` matching `m9`'s ownership of `kodecs` `mir2rs` SIMD seams, unblocked by [`mir2rs-on-rattle-ir.md`](/quest/m13/mir2rs-on-rattle-ir.md) and without hard-gating [`release-snek-v0-2-0.md`](/quest/m19/release-snek-v0-2-0.md).
- Rejected alternatives:
  - `#[inline(always)]`-only on operator wrappers (broken under `Goal::Size` / [`a_small_crate_always_inlines_nothing`](/mir2rs/tests/runs.rs#L408-L431), and still depends on LLVM folding away `amounts.iter().all(...)`).
  - Straight-line [`mir2rs/src/fuse.rs`](/mir2rs/src/fuse.rs)-only without hoisted-splat tracking (misses loop-hoisted and cross-block splats because [`mir2rs/src/body.rs`](/mir2rs/src/body.rs#L199-L295) clears `self.steps` on inner blocks, loops, branches, and calls).
  - Marking `shift_each_in` `#[cold] #[inline(never)]` (unsound with `Avx2` `target_feature` inside `mod avx2`).
  - Changing Rattle stdlib `core/src/simd/integers.rt` (wrong layer; the codegen issue is in `mir2rs` lowering and `mir2rs-rt`).
  - Folding into [`per-function-simd-dispatch.md`](/quest/m13/per-function-simd-dispatch.md) (blocked behind `mir2rs-on-rattle-ir` and `retire-kodecs-h265`).

Steps:

1. **Add `simd::shift_scalar` in [`mir2rs-rt/src/simd.rs`](/mir2rs-rt/src/simd.rs#L1303-L1333):**
   - Add `pub fn shift_scalar<S: Set, T: Lane, const N: usize>(_: S, is_left: bool, a: [T; N], amount: u32, in_lane: impl Fn(T) -> T) -> [T; N]` (or passing the scalar lane/amount into `in_lane`) that masks `amount % bits` (`bits = 8 * size_of::<T>() as u32`) and calls `in_registers!(S, size, shift_in::<T, N>(is_left, &a, amount % bits))` directly.
   - No `amounts.iter().all(...)`, no `shift_each_in`, and no 16-lane fallback on targets where `R::shift` returns `Some` (`wasm32 +simd128` 8/16/32/64-bit, x86-64 SSE2/AVX2 16/32/64-bit, AArch64 NEON 8/16/32/64-bit), while preserving exact modulo-lane-width wrapping semantics and scalar fallback for unsupported widths (such as x86-64 8-bit shifts or `--cfg mir2rs_scalar`).

2. **Lower splat shifts to `simd::shift_scalar` in [`mir2rs/src/fuse.rs`](/mir2rs/src/fuse.rs) and [`mir2rs/src/body.rs`](/mir2rs/src/body.rs#L820-L833):**
   - [`fuse::Reader`](/mir2rs/src/fuse.rs#L172-L216) already resolves `Simd::splat(x)` to `Action::Same` (`[arg]`) and `Shl`/`Shr` calls to `Action::Binary(Binary::Shl(Mode::Wrapping) | Binary::Shr(Mode::Wrapping), ty)`.
   - Recognize uniform/splat right-hand shift amounts (both constant splats and runtime scalar splats, whether via `fuse::Steps` on `Statement::Call` or directly on `Statement::Vector` / `body::in_registers`) and emit `simd::shift_scalar` instead of `simd::shift`.
   - This applies under both `Goal::Speed` and `Goal::Size` without breaking [`mir2rs/tests/runs.rs`](/mir2rs/tests/runs.rs#L408-L431) (`a_small_crate_always_inlines_nothing`).

3. **Cover loop-hoisted / cross-block splats and `Goal::Speed` wrapper inlining ([`mir2rs/src/body.rs`](/mir2rs/src/body.rs#L199-L295), [`mir2rs/src/emit.rs`](/mir2rs/src/emit.rs#L251-L261)):**
   - Because [`mir2rs/src/body.rs`](/mir2rs/src/body.rs#L202) (and lines 281, 292) clears `self.steps` on loops, branches, and calls, track single-assignment splat locals across inner blocks and loops (when neither the vector local nor its scalar source local is reassigned inside the function/loop) so loop-hoisted splats also lower to `simd::shift_scalar` under both `Goal::Speed` and `Goal::Size`.
   - Pair with `#[inline(always)]` in `Goal::Speed` for single-statement `simd::shift` operator wrappers in [`mir2rs/src/emit.rs`](/mir2rs/src/emit.rs#L251-L261) (which [`mir2rs/src/fold.rs`](/mir2rs/src/fold.rs#L347-L356) also preserves as `#[inline(always)]` inside `mod avx2` for non-entry callees). Do **not** emit `#[inline(always)]` under `Goal::Size` (keeping `a_small_crate_always_inlines_nothing` green), and do **not** mark `shift_each_in` `#[inline(never)]`.

4. **Minimize churn against [`mir2rs-on-rattle-ir.md`](/quest/m13/mir2rs-on-rattle-ir.md):**
   - Keep code changes localized to [`mir2rs-rt/src/simd.rs`](/mir2rs-rt/src/simd.rs), [`mir2rs/src/fuse.rs`](/mir2rs/src/fuse.rs), [`mir2rs/src/body.rs`](/mir2rs/src/body.rs), and [`mir2rs/src/emit.rs`](/mir2rs/src/emit.rs) (plus unit and codegen tests).

5. **Verification (proven vs tested):**
   - **Proven** by Rattle: only 64-bit Rattle MIR (`core`/`alloc` and input crates).
   - **Tested only:** `mir2rs` lowering, `mir2rs-rt/src/simd.rs`, and generated Rust/native/`wasm32` code.
   - Extend [`mir2rs/tests/sets.rs`](/mir2rs/tests/sets.rs) with native assembly and `wasm32 +simd128` codegen regression tests covering 16-lane (`u16x16` / `i16x16`) and 32-lane (`u8x32`) constant-splat, runtime-splat, loop-hoisted splat, and variable per-lane shifts under both `Goal::Speed` and `Goal::Size`.
   - Extend [`mir2rs-rt/src/test/simd.rs`](/mir2rs-rt/src/test/simd.rs#L202-L238) with `simd::shift_scalar` parity tests across all sets, lane types, and widths (including out-of-range shift amounts modulo lane width).
   - Run `just size`, `just rs-bench` (`h264_transform`, `wire_simd`, and `h264_mc_spike` if still present), and `just ci`.

## Closes

- https://github.com/kixel-ai/rattle2/issues/574

## Related

- [Migrate mir2rs onto rattle-ir's shared middle-end and sever snek-ffi from mir2rs](/quest/m13/mir2rs-on-rattle-ir.md) - minimize churn across `fuse.rs`, `body.rs`, and `emit.rs`
- [Release snek-v0.2.0 with bwrap-free ARM64 Linux proving](/quest/m19/release-snek-v0-2-0.md) - not hard-gated on this quest
- [`moq-dev/kodecs#713`](https://github.com/moq-dev/kodecs/pull/713) - `kodecs-yuv` 4-5x `wasm32 +simd128` regression motivating this fix

## Hosts

- linux - runs `mir2rs-rt` parity tests, `mir2rs/tests/sets.rs` (`x86_64`/`wasm32 +simd128`), `just size`, `just rs-bench`, and `just ci`
- macos - runs AArch64 NEON assembly checks and `just ci`
