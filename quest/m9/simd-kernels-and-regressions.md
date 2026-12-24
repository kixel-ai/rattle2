# [M] Make the vector kernels as fast as the hand-written ones

## Goal

Our H.264 kernels do four blocks at once and keep up with `kodecs-h264`, no kernel is slower with our instructions than as a plain loop, and varints of mixed lengths are read as fast as by hand.

## Plan

- **Four blocks:** add SATD, transform and quantization on `Simd<i16, 16>` to [`h264_transform`](/rattle/h264_transform), under the same matrices in its specs. Compare them with `kodecs-h264`'s own in `just rs-bench h264_transform`.
- **Slower than a loop:** find the cause of each of the three in [issue 71](https://github.com/kixel-ai/rattle2/issues/71): `forward_port` on AVX2 and on `simd128`, and `varints_port[100]` on NEON. For AVX2, first try to return the result in one piece, so that no wide load waits for two narrow stores. Fix what `mir2rs` writes, not one kernel. Where a loop stays faster, use the loop and say so.
- **Mixed varints:** load 2, 4 or 8 bytes at once in `kuic_base`'s decoder where that many are left, and use it in [`wire_simd`](/rattle/wire_simd). Its contracts don't change. Measure `kuic_base`'s other callers too.
- Report instructions and time on x86-64, ARM64 and `wasm32`, since two of these regressions run fewer instructions but take longer. Take times on a quiet host, and give the range.
- Plant a swapped lane and a load past the end, and see each refused or found by the tests.

## Closes

- [Port kodecs-h264's four-block kernels to rattle/h264_transform](https://github.com/kixel-ai/rattle2/issues/70)
- [Find why some vector kernels lose to LLVM's loops](https://github.com/kixel-ai/rattle2/issues/71)
- [Read varints of mixed lengths as fast as by hand](https://github.com/kixel-ai/rattle2/issues/72)

## Hosts

- linux - Rattle only runs on x86-64 Linux, and the times on ARM64 come from `azure-arm`
- x86_64
