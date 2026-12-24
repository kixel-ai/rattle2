# [S] Make mixed varints and wasm32's SATD as fast as by hand

## Goal

On ARM64 and wasm32, a run of QUIC varints of mixed lengths takes no longer in [`wire_simd`](/rattle/wire_simd) than by the usual `match`, as on x86-64 already. On wasm32, `satd16x16` of [`h264_transform`](/rattle/h264_transform) keeps up with `kodecs-h264`'s, as on ARM64 and AVX2 already.

## Plan

- **Where it stands:** if half of the varints are of one byte, ours takes 1.27 times as long on ARM64 (1,134 against 893 ns), though it runs 14% fewer instructions, and 1.8 times on wasm32 (10,448 against 5,834 cycles). SATD of a macroblock takes 1.5 times as long on wasm32 (339 against 229 cycles). `just rs-bench wire_simd --wall` measures the one on ARM64.
- **wasm32:** all of it is the arithmetic that `mir2rs` checks on 32 bits. Without the checks, the varints took 3,753 cycles and SATD 225. Write both so that they need fewer, such as one check of the last row before all others, and drop none that isn't proven.
- **ARM64:** compare the machine code of both loops in the benchmark itself, since the same loop by hand was slower when something else called it. Ours runs about four instructions in a cycle, so look for what each varint waits for from the last.
- **Tried:** a loop that keeps the slice of what is left, and a `next` that returns it, runs 15% fewer instructions on wasm32, but 29% more on x86-64, and took 1.6 times as long on ARM64. LLVM passes the optional slice on through more branches.
- Contracts don't change, nor may another target get slower.

## Closes

- [Read varints of mixed lengths as fast as by hand](https://github.com/kixel-ai/rattle2/issues/72)

## Hosts

- linux - Rattle only runs on x86-64 Linux, and the times on ARM64 come from `azure-arm`
- x86_64
