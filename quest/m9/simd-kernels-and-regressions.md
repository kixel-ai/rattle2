# [S] Read varints of mixed lengths as fast as by hand on ARM64 and wasm32

## Goal

A run of QUIC varints of mixed lengths takes no longer in [`wire_simd`](/rattle/wire_simd) than by the usual `match` on ARM64 and wasm32, as it already does on x86-64.

## Plan

- **Where it stands:** if half of the varints are of one byte, ours takes 1.27 times as long on ARM64 (1,134 against 893 ns), though it runs 14% fewer instructions, and 1.8 times on wasm32 (10,448 against 5,834 cycles). `just rs-bench wire_simd --wall` measures the first.
- **ARM64:** compare the machine code of both loops in the benchmark itself, since the same loop by hand was slower when something else called it. Ours runs about four instructions in a cycle, so look for what each varint waits for from the last.
- **wasm32:** all of it is the arithmetic that `mir2rs` checks on 32 bits. Without the checks, the run took 3,753 cycles. Write the loop so that it needs fewer, and don't drop any that isn't proven.
- **Tried:** a loop that keeps the slice of what is left, and a `next` that returns it, runs 15% fewer instructions on wasm32, but 29% more on x86-64, and took 1.6 times as long on ARM64. LLVM passes the optional slice on through more branches.
- Its contracts don't change, nor may x86-64 get slower.

## Closes

- [Read varints of mixed lengths as fast as by hand](https://github.com/kixel-ai/rattle2/issues/72)

## Hosts

- linux - Rattle only runs on x86-64 Linux, and the times on ARM64 come from `azure-arm`
- x86_64
