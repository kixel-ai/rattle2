# [M] Prove full-frame 16x16 ME SATD lookahead grid kernel for WebGPU and measure CPU crossover

## Goal

Write and prove a pure return-by-value packed-`u32` full-frame 16×16 motion-estimation SATD grid kernel (`rattle/me_satd_grid`, `#![total]`, `#![never_panics]`, `specs/Allows.antt` `no_more`) against [`rattle/h264_transform`](/rattle/h264_transform)'s Hadamard/SATD specification, compile it to WebGPU via `snek wgsl`, verify bit-exact parity on Lavapipe and Radeon 610M against `h264_transform::satd16x16` (with full 32-bit costs — zero truncation on worst-case 130,560 SATD), and empirically measure the exact search-candidate crossover `K` where GPU compute (VRAM-resident luma + 64 KB best-MV readback) beats 1-core and 8-core AVX2/AVX-512 CPU SIMD on Ryzen 9 9950X.

Non-goals: building a full GPU H.264 encoder, per-macroblock CPU↔GPU round-trips, or modifying `moq-dev/kodecs` directly.

## Plan

Settled decisions:
- ✅ Include full-frame ME SATD lookahead alongside `nv12_resize` as the one codec kernel with realistic 10×+ GPU upside (rejected: per-MB 4×4/8×8 transform/quant, deblocking, and audio — GPU dispatch latency is 100×–5,000× slower than CPU SIMD on those, whereas full-frame ME reads VRAM-resident luma and reads back only 64 KB of best cost+MV pairs for 8,160 macroblocks).

Implementation:
- **Proved Rattle crate (`rattle/me_satd_grid`):**
  - Reuse [`rattle/h264_transform/specs/Lib.antt`](/rattle/h264_transform/specs/Lib.antt) (or factor the shared 4×4 Hadamard/SATD spec into a tiny shared spec crate if needed) so GPU `me_satd_grid` and CPU `h264_transform::strips` are **proved mathematically equal to the exact same specification** while keeping GPU-optimal scalar `i32`/`u32` per-invocation codegen (no VGPR-bloating `i16x16` arrays per GPU thread).
  - Return **two full `u32` words per macroblock** (`#[repr(C)] #[derive(Clone, Copy)] pub struct BestCandidate { pub cost: u32, pub cand_idx: u32 }`, 65,280 bytes ≈ 64 KB for 1080p) so worst-case 16×16 SATD (16 × 8,160 = 130,560 before MV penalty, which would overflow 16 bits) is never truncated and stays bit-exact with `satd16x16`.
  - Pure return-by-value entry kernel `eval_mb(mb_id: u32, cfg: &MeConfig, src_luma: &[u32], ref_luma: &[u32]) -> BestCandidate`: one invocation per 16×16 macroblock evaluates `K` integer-pel candidate offsets `(dx, dy)` over packed `u32` luma words, computes exact 16×16 SATD (16 4×4 Hadamard blocks) + MV bit-cost penalty, and returns `BestCandidate` for `mir2wgsl`'s generated wrapper to store at `best_out[mb_id]` (no `&mut` storage slices, zero data races).
  - Enforce `specs/Allows.antt` `no_more` and `u32`-bounded frame/stride invariants in `MeConfig`.
- **Parity & crossover benchmark:**
  - Verify bit-exact parity across Rattle's interpreter, `mir2rs`, `h264_transform::satd16x16`, and `wgpu` Lavapipe (in `just ci`) on random frames, zero frames, edge macroblocks, and worst-case bent-pattern max-contrast frames (hitting SATD = 130,560).
  - Benchmark (`just wgsl-bench me_satd_grid`) on `desktop` (Ryzen 9 9950X + Radeon 610M) for a 1080p frame (`120 × 68 = 8,160` macroblocks) across `K ∈ {4, 16, 64, 256}` candidates/MB:
    - GPU VRAM-resident compute pass time (timestamp query) + 64 KB (`65,280`-byte) MV buffer readback time.
    - Full host luma upload + compute + 64 KB readback time.
    - 1-core and 8-core CPU `h264_transform` AVX2 (and `x86-64-v4` AVX-512 once [avx512-simd-kernels](/quest/m19/avx512-simd-kernels.md) lands) baselines.
  - Publish the exact crossover `K` and proven-vs-tested boundaries in [`README.md`](/README.md) to inform any future `kodecs-h264` lookahead work.

## Required

- [Build strict mir2wgsl compute-shader backend and snek wgsl CLI with naga + Lavapipe CI](/quest/m19/mir2wgsl-backend.md) - supplies `mir2wgsl`, `snek wgsl`, pure return-by-value codegen, and Lavapipe CI

## Related

- [Widen h264_transform and rbsp::find to 512-bit Simd kernels](/quest/m19/avx512-simd-kernels.md) - provides the AVX-512 CPU baseline beside AVX2

## Hosts

- linux - requires x86-64 Linux for Rattle proof and `desktop` (Ryzen 9 9950X + Radeon 610M) crossover benchmark
- x86_64
