# [S] Keep always-inline SIMD leaves inline inside AVX2 callers

## Goal

When an always-inline leaf is both a runtime dispatch entry and a direct callee
within an AVX2 root, preserve the fast caller's ability to specialize it.
Keep public Rust safe, the existing runtime CPU check and all proved bounds.
The [decode measurements](https://github.com/kixel-ai/snek/blob/42dcef6a459dcd30bf13bc69b34c60e420e044da/docs/mir2rs-h264-decode.md#3-generated-code) isolate this cost in
leaf mode. It cannot explain the earlier whole-export regression.

## Plan

- Add a small permanent synthetic test crate under `rattle/` for the
  interpreter comparisons and Swole benchmarks. Set `avx2 = "leaves"`,
  name the loop in `avx2-roots` and use the [wire_simd manifest](/rattle/wire_simd/snek.toml)
  as a model for `calls`, `interpreted` and `[[rs.benches]]`.
  Two exports share a nonrecursive, non-address-taken
  `#[inline(always)]` helper over eight-byte rows. A scalar caller reaches the
  helper as its first SIMD use. An explicit `avx2-roots` loop also calls it
  with a constant flag selecting one of two lane permutations. Use asymmetric
  inputs that distinguish both branches. Keep H.264 out of the fixture.
- Include a plain `#[inline]` on the qualified entry as a control. It left
  all three tile calls in the measured decoder. Make sure the fixture exposes
  the same missed specialization before changing [fold.rs](/mir2rs/src/fold.rs).
  Separate the feature-qualified dispatch entry from the inline body for
  this overlap in speed builds. Direct AVX2 edges can use the body.
  The ordinary caller must still check AVX2 and FMA
  and enter through the qualified function. Never put `#[inline(always)]`
  and `#[target_feature]` on the same function. Keep the conservative
  recursive and address-taken rules, function identity and line maps.
  Avoid creating an extra body where no internal call benefits.
- Extend [sets.rs](/mir2rs/tests/sets.rs) to check the call graph and
  optimized assembly. The specialized loop should have no per-iteration
  dispatch or helper call. Cover the other caller, address escape and
  recursion as negative controls.
- Compare every fixture export bit for bit
  with Rattle's interpreter via recorded calls or interpreted scripts, including
  scalar and forced SIMD tests. Preserve Rattle proofs, exact footprint checks
  and `Area` invariants. No handwritten unsafe SIMD.
- Measure each kernel before and after with Swole and report speed and linked
  code size on x86-64 SSE2 and AVX2/FMA, ARM64 NEON and wasm32 SIMD128.
  Include both dispatch paths and the size goal as controls. Keep the split
  only if the measured specialization benefit justifies the extra text.
  Run translator differential fuzzing, sanitizer regressions, applicable
  translation validation and `just ci`. Generated Rust remains tested only.

## Related

- [Compile time](/quest/m9/mir2rs-shrink-and-profile-compile-time.md) - keep feature inheritance sound when changing debug inline attributes in `fold.rs`
- [Submodule partitioning](/quest/m9/mir2rs-submodule-cgu-partitioning.md) - preserve direct calls and dispatch entries across modules
- [Decode attribution](https://github.com/kixel-ai/snek/pull/894) - measured example
- [AVX2 helper safety](https://github.com/kixel-ai/snek/pull/858) - recursion and address-taking rules

## Hosts

- linux
- x86_64 - SSE2 and AVX2/FMA, plus wasm32 measurements
- aarch64 - NEON measurements
