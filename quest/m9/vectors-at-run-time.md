# [M] Pick AVX2 and FMA as a program runs

## Goal

The Rust that `mir2rs` writes uses AVX2 and FMA wherever the CPU has them, in a build for any x86-64. Its kernels are then as fast as in a build for AVX2, but for the choice itself, and a caller changes nothing.

## Plan

- [`simd.rs`](/mir2rs/src/simd.rs) picks registers by `cfg!`, from the build's `target-feature`s. Make the set of registers a type that its functions take: SSE2, or AVX2 with FMA. ARM64, WebAssembly and `--cfg mir2rs_scalar` have one set each, as now.
- **What is compiled twice:** each function that an export calls and that reaches a vector operation, once for each set, with `#[target_feature(enable = "avx2,fma")]` on the second. The export picks one by `is_x86_feature_detected!`, once for each call. An export that reaches none stays as it is.
- **What isn't:** a function that takes a callback or is generic in Rust keeps the build's own set. A build that has AVX2 already gets no choice and no second copy.
- **One answer:** both sets have to give the same bits. Where Rattle allows several, such as a NaN's payload, the tests compare as they do between targets now.
- `unsafe` stays in `simd.rs` and in the choice, each with its reason. Refuse, by name, whatever can't be compiled for a set.

**Checks**

- Run each crate's recorded inputs with both sets in one build, in debug, release and ASan. A test picks the set through a function that no export shows.
- Run a build under an emulated CPU without AVX2, which stops at any instruction of it.
- Plant a second copy without its `target_feature`, a choice that ignores FMA, and an inner function that is compiled for the wrong set. See each caught, by the tests or by the instructions in the binary.
- Measure `h264_transform`, `loudness` and the search for start codes against a build for AVX2 and against the hand-written code, and also a call on a few bytes, where the choice costs most. Say how much larger each library gets.

## Required

- [Vector kernels as fast as by hand](/quest/m9/simd-kernels-and-regressions.md) - changes the same functions of `simd.rs`

## Closes

- [Pick AVX2 and FMA as a program runs, not only when it compiles](https://github.com/kixel-ai/rattle2/issues/205)

## Related

- [Find start codes 32 places at a time](/quest/m9/start-code-search.md) - gains from this in every default build

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
