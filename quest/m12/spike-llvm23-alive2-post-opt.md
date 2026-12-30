# [S] Spike upstream LLVM-23 Alive2 for targeted post-opt validation

## Goal

Run a time-boxed spike pinning upstream Alive2 HEAD (built against our pinned LLVM 23.1.6) in [`nix/shells/tv.nix`](/nix/shells/tv.nix) to revisit the `17ec06edbe` Alive2 drop (which failed only because nixpkgs pinned Alive2 `21.0` against LLVM `23.1.6`), measure whether LLVM-23 Alive2 validates `opt -O3` on targeted high-risk `mir2llvm` IR — `Facts::ALL` (`nuw`/`nsw`/`!range`/`!nonnull`/`llvm.assume`), `bits.mir`, `pointers.mir`, `small.mir`, `h264_transform`, `wire_simd`, and future proved `noalias`/`inbounds` metadata — and record a measured Go/No-Go verdict in [`quest/m12/README.md`](/quest/m12/README.md).

Non-goals: gating whole-crate `moq_wire`/`moq_route` `-O3` IPO passes on Alive2 if interprocedural optimization still times out, replacing `mir2llvm-tv` pre-`opt` validation, or adding Alive2 to default `nix develop` (keep it scoped strictly to `.#tv` or an optional `.#alive2` shell).

## Plan

Decided 2026-12-29 (maintainer, `/quest-plan` vision/agents audit):
- ✅ Re-evaluate Alive2 against our pinned LLVM 23.1.6 via a bounded spike on leaf/SIMD/facts fixtures instead of treating nixpkgs' stale Alive2 `21.0` failure (`17ec06edbe`) as a permanent barrier to post-`opt` validation (rejected: keeping post-`opt` LLVM lowering permanently tested-only without testing LLVM-23-compatible Alive2 HEAD).

Verified baseline on `main`:
- [`quest/m12/README.md`](/quest/m12/README.md) dropped Alive2 after `17ec06edbe` because nixpkgs pinned Alive2 `21.0`, which could not parse LLVM `23.1.6` IR.
- Today `mir2llvm-tv` validates `MIR -> -O0 LLVM IR` before `opt`, leaving `opt -O3` under `Facts::ALL` (including `!range`, `!nonnull`, `nuw`/`nsw`, `llvm.assume`, `no-builtin-*`, and upcoming proved `noalias`/`inbounds` metadata in [`mir2llvm-consume-mir-opt-metadata.md`](/quest/m21/mir2llvm-consume-mir-opt-metadata.md)) tested only.

Spike plan (time-boxed):

1. **Build upstream Alive2 HEAD against pinned LLVM 23.1.6:**
   - Pin an upstream `AliveToolkit/alive2` commit compatible with LLVM 23.1.6 in Nix (in an optional `.#alive2` shell or inside [`nix/shells/tv.nix`](/nix/shells/tv.nix) without regressing default dev-shell build/cache times).
   - Verify `alive-tv` parses `mir2llvm`'s `-O0` and `opt -O3` LLVM 23 IR cleanly (including opaque pointers, `ptrtoaddr`, `no-builtin-*`, and `llvm.x86.*`/`llvm.aarch64.*` intrinsics where supported).
2. **Benchmark targeted post-`opt` validation on high-value fixtures:**
   - Run `alive-tv` comparing pre-`opt` vs post-`opt` (`-O2` / `-O3`, per-function / leaf-pass mode `--disable-undef-input` disabled so UB is checked!) on:
     - [`mir2llvm/tests/small.mir`](/mir2llvm/tests/small.mir), [`pointers.mir`](/mir2llvm/tests/pointers.mir), [`local.mir`](/mir2llvm/tests/local.mir), [`wide.mir`](/mir2llvm/tests/wide.mir), [`bits.mir`](/mir2llvm/tests/bits.mir), and [`stops.mir`](/mir2llvm/tests/stops.mir) (specifically checking `no-builtin-malloc` / `fallible_allocations` preservation!).
     - Leaf functions of `spike`, `varint`, `h264_transform`, and `wire_simd` (with `Facts::ALL` and synthetic `noalias`/`inbounds` test IR).
   - Run fault-injected negative controls (e.g. dropping `no-builtin-malloc` or injecting a bogus `nuw`/`!range` that lets `opt -O3` miscompile) to confirm `alive-tv` refutes real bugs.
3. **Record quantitative Go/No-Go verdict:**
   - Record pass rate, unsupported-instruction/intrinsic counts, timeout/OOM rate, wall/CPU time, and negative-control results in [`quest/m12/README.md`](/quest/m12/README.md).
   - **Go criteria for follow-up gate quest:** `alive-tv` builds cleanly against pinned LLVM 23.1.6, parses `mir2llvm` IR without syntax rejections, validates >=80% of leaf functions across the targeted fixtures within 60s wall time with zero false positives, and catches all planted `Facts::ALL` / `no-builtin` negative controls.
   - **Proven vs validated vs tested:** Rattle proves 64-bit MIR; `mir2llvm-tv` validates pre-`opt` IR; Alive2 (if Go) validates `opt` IR-to-IR refinement on covered functions (trusting Alive2 + Z3, still not `llc`/linking).

## Related

- [Consume proved kixel-ai/rattle MIR optimization metadata in mir2llvm](/quest/m21/mir2llvm-consume-mir-opt-metadata.md) - primary beneficiary of post-`opt` `noalias`/`inbounds` refinement checks

## Hosts

- linux - builds upstream Alive2 against pinned LLVM 23.1.6 and runs spike measurements
- x86_64
