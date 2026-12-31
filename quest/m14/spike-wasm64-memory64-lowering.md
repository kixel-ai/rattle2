# [M] Spike mir2llvm wasm64 + Binaryen memory64-lowering vs shipped wasm32

## Goal

Empirically measure a throwaway `mir2llvm` (`wasm64-unknown-unknown`) + Binaryen 133 (`wasm-opt --enable-memory64 --memory64-lowering --table64-lowering`) prototype against the shipped `wasm32` backend on pinned real cores (`moq_auth`, `moq_wire`, `moq_route`, `moq_track`, `qmux`, `fir`, and a SIMD kernel) for gzipped package size, Node/Bun/Chromium execution speed, JS ABI overhead, runtime complexity, and verification-tier trade-offs, and record a Go/No-Go verdict in [`/quest/m14/README.md`](/quest/m14/README.md) without modifying the shipped `wasm32` backend.

Non-goals: modifying or weakening the shipped `wasm32` backend ([`mir2llvm/src/validity.rs`](/mir2llvm/src/validity.rs), `check_width` at [`mir2llvm/src/emit.rs#L539-L563`](/mir2llvm/src/emit.rs#L539-L563), or `needs_64bit` at [`mir2llvm/src/web/source.rs#L55-L59`](/mir2llvm/src/web/source.rs#L55-L59)), shipping `wasm64` in `snek js` inside this spike, emulating Linux `pipe2` on macOS (kept fail-closed at [`mir2llvm/src/hosted.rs#L362-L364`](/mir2llvm/src/hosted.rs#L362-L364)), adding CPython `3.13t`/`3.14t` targets (which lack PEP 803 `abi3t`), or conflating pre-`opt` `wasm64` `mir2llvm-tv` validation with proof of Binaryen's `--memory64-lowering` pass.

## Plan

Decided 2026-12-31 (orchestrator triage, `/quest-import` for [`#841`](https://github.com/kixel-ai/snek/issues/841)):
- ✅ Run a bounded throwaway empirical spike comparing `mir2llvm` (`wasm64-unknown-unknown`) + Binaryen 133 `--memory64-lowering --table64-lowering` against the shipped `wasm32` backend on real pinned cores and record Go/No-Go in `/quest/m14/README.md`, splitting ARM64 float min/max edge testing into [`/quest/m12/test-arm64-float-minmax-edges.md`](/quest/m12/test-arm64-float-minmax-edges.md) and dropping macOS `pipe2` emulation and CPython `3.13t`/`3.14t` targets (the real fail-open bug in [`snek/src/ffi/pack/setup.py.in#L18`](/snek/src/ffi/pack/setup.py.in#L18) is fixed separately in an `[XS]` PR) (rejected: committing to `wasm64` lowering without measurements; relaxing `wasm32` 64-bit soundness guards; emulating `pipe2` on macOS; targeting CPython `3.13t`/`3.14t` without PEP 803 `abi3t`).

Verified baseline on `main`:
- Shipped `wasm32` refuses 64-bit-only MIR constructs fail-closed via `check_width` ([`mir2llvm/src/emit.rs#L539-L563`](/mir2llvm/src/emit.rs#L539-L563)) and `needs_64bit` ([`mir2llvm/src/web/source.rs#L55-L59`](/mir2llvm/src/web/source.rs#L55-L59)), with [`rattle/mir2llvm_wasm_rt`](/rattle/mir2llvm_wasm_rt), [`mir2llvm/src/wasm32.c`](/mir2llvm/src/wasm32.c), and [`mir2llvm/web.mjs`](/mir2llvm/web.mjs).
- [`docs/mir2llvm.md#L639`](/docs/mir2llvm.md) records `moq_wire`'s 40 kB gzipped lite-07 target (currently 39,906 bytes across the 4 loaded files at `-Oz` for its 14 per-message exports).
- [`docs/mir2llvm.md#L106`](/docs/mir2llvm.md) records 33 crates and 4 MIR files currently SMT-validated directly on `wasm32` by `mir2llvm-tv`.

Implementation steps:

1. **Build a throwaway `wasm64` + Binaryen 133 prototype (isolated from shipped `wasm32`):**
   - In a throwaway worktree/branch (never weakening shipped `wasm32` guards in `mir2llvm/src/validity.rs`, `emit.rs`, or `web/source.rs`), target `wasm64-unknown-unknown` in `mir2llvm` and lower the output back to 32-bit WebAssembly with Binaryen 133 (`wasm-opt --enable-memory64 --memory64-lowering --table64-lowering` at `-Oz` and `-O3`).
   - Prototype the minimal JS ABI bridge (`BigInt`/`i64` vs `u32` handles in `web.mjs`) and note exact changes needed in [`rattle/mir2llvm_wasm_rt`](/rattle/mir2llvm_wasm_rt) / [`mir2llvm/src/wasm32.c`](/mir2llvm/src/wasm32.c).

2. **Measure pinned real cores under identical workloads:**
   - Benchmark and measure `moq_auth`, `moq_wire` (both default exports and 14 per-message exports against the 40 kB gzipped budget at [`docs/mir2llvm.md#L639`](/docs/mir2llvm.md)), `moq_route`, `moq_track`, `qmux`, `fir`, and a SIMD kernel (`wire_simd` or `h264_transform`), reporting side by side with shipped `wasm32`:
     - Gzipped `.wasm` size and total 4-file JS+Wasm package size (`-Oz` and `-O3`).
     - Execution speed on Node, Bun, and Chromium under identical workloads.
     - JS ABI overhead (`i64`/`BigInt` bridging vs `u32` `web.mjs` handles, verifying zero hidden copies).
     - Runtime complexity delta in `rattle/mir2llvm_wasm_rt` and `mir2llvm/src/wasm32.c`.
     - Semantics & edge behavior: atomics, `memory.grow`, out-of-4GiB address-narrowing traps (`repr.valid` / `NonZero`), and interpreter parity on every core's recorded `calls.txt` (must have **zero** mismatches).

3. **Record Go/No-Go verdict and explicit verification-tier trade-off in `/quest/m14/README.md`:**
   - Evaluate strictly against the Go criteria:
     - `moq_wire` per-message package stays `<= 40 kB` gzipped;
     - `<= 10%` speed or size regression on MoQ and SIMD cores;
     - Clean JS ABI without hidden copies;
     - Zero `calls.txt` interpreter mismatches;
     - Clear net engineering and verification win over waiting on 32-bit `core`/`alloc`/`std` proofs ([`kixel-ai/rattle#11`](https://github.com/kixel-ai/rattle/issues/11)).
   - **Mandatory verification-tier honesty:** explicitly document in [`/quest/m14/README.md`](/quest/m14/README.md) that pre-`opt` `mir2llvm-tv` on `wasm64` SMT-validates only 64-bit LLVM IR; Binaryen's `--memory64-lowering` / `--table64-lowering` address narrowing, traps, and table lowering remain **tested only** — contrasting this directly against the 33 crates + 4 MIR files currently SMT-validated directly on `wasm32` ([`docs/mir2llvm.md#L106`](/docs/mir2llvm.md)).
   - Delete throwaway prototype code (leaving shipped `wasm32` untouched) and land the measurement table + Go/No-Go decision (plus a follow-up quest only if Go).
   - **Proven / SMT-validated / Tested:** Rattle 64-bit MIR proofs are unchanged; prototype builds, Binaryen lowering, benchmarks, `calls.txt` replay, and `just ci` are **tested only**.

## Closes

- [Investigate wasm64 memory64-lowering, ARM64 float edge cases, and platform parity items](https://github.com/kixel-ai/snek/issues/841)

## Related

- [`kixel-ai/rattle#11`](https://github.com/kixel-ai/rattle/issues/11) - 32-bit `core`/`alloc`/`std` proofs alternative to `wasm64` lowering
- [Add differential tests and mir2llvm-tv modeling for ARM64 float min/max edge cases](/quest/m12/test-arm64-float-minmax-edges.md) - sibling ARM64 float edge-case test quest split from `#841`

## Hosts

- linux
- x86_64 - builds `wasm64` + Binaryen 133 prototypes, runs Node/Bun/Chromium measurements, and runs `just ci`
