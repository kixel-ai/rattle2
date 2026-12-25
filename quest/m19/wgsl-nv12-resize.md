# [M] Prove packed-u32 NV12 box-average resize kernel in Rattle for CPU and WebGPU

## Goal

Write and prove `rattle/nv12_resize` (`#![total]`, `#![never_panics]`, `specs/Allows.antt` `no_more`, `u32`-bounded dimensions) implementing pure return-by-value packed-`u32` luma (4 pixels/invocation) and interleaved-UV (2 UV pairs/invocation) box-average downscaling matching `moq-video`'s `nv12_resize.cu` integer algorithm bit-for-bit, compile the single proved Rattle source to both CPU (`mir2rs`/`mir2llvm`) and WebGPU (`snek wgsl`), verify bit-exact parity on Lavapipe and Radeon 610M, and measure VRAM-resident vs upload/readback GPU latency against CPU SIMD and hand-written WGSL.

Non-goals: editing `moq-dev/moq` directly in this PR, emitting CUDA PTX (so this does not replace `moq-video`'s `frame/cuda.rs` PTX scaler directly), replacing `moq-video`'s CPU planar I420 bilinear resizer (`frame.rs:1200`), or replacing textured RGB→NV12 conversion (`encode/backend/vulkan/nv12.wgsl`).

## Plan

Settled decisions:
- ✅ Keep `nv12_resize` as the primary `mir2wgsl` pixel kernel scoped honestly to packed-NV12 WebGPU/`wgpu` + CPU box-average downscaling (rejected: claiming to unify `moq-video`'s three distinct existing paths — CPU planar I420 bilinear `fast_image_resize`, Vulkan RGB `texture_2d`→NV12 `nv12.wgsl`, and CUDA PTX `nv12_resize.cu` — without separate texture-sampling and PTX backend work).

Implementation:
- **Proved Rattle crate (`rattle/nv12_resize`):**
  - Define a `#[repr(C)]` uniform `ResizeConfig` (source/destination width, height, word-aligned pitches, and total invocation count, with ghost invariants enforcing `width > 0`, `height > 0`, 4-byte aligned pitches, and `< 2^31` buffer bounds so every `u32` index is proved in-bounds and overflow-free).
  - Prove pure return-by-value functions `resize_luma_word(id: u32, cfg: &ResizeConfig, src: &[u32]) -> u32` (computing 4 horizontally adjacent luma bytes and returning them packed in one `u32`) and `resize_chroma_word(id: u32, cfg: &ResizeConfig, src: &[u32]) -> u32` (2 interleaved UV pairs packed in one `u32`) equal to the exact half-open box-average formula `(sum + n / 2) / n` of `moq-video/src/frame/nv12_resize.cu` in `specs/Lib.antt`. `mir2wgsl` emits the `@compute` store to `dst[id]` so concurrent invocations cannot data-race.
  - Enforce `specs/Allows.antt` `no_more` across both kernels so Rattle proves zero allocation and zero panics.
- **Dual CPU + WebGPU compilation & parity:**
  - Compile via `snek wgsl` (emitting `.wgsl` + typed Rust/TS descriptors) and via `mir2rs` / `mir2llvm`.
  - Run differential parity across Rattle's interpreter, `mir2rs` CPU, `wgpu` Lavapipe (in `just ci`), and a reference port of `nv12_resize.cu`'s formula across odd/even simulcast ladder rungs (`1920x1080 → 1280x720`, `960x540`, `640x360`, `320x180`, 1:1 copy, and edge dimensions).
- **Real-GPU benchmark & follow-up:**
  - Add a benchmark recipe (`just wgsl-bench nv12_resize`) measuring 1080p→720p and 1080p→360p on local Radeon 610M (`desktop`): (a) VRAM-resident GPU compute pass time (GPU timestamp query), (b) full host upload + dispatch + readback wall time, (c) CPU `mir2rs` SIMD time, and (d) a hand-written WGSL copy of `nv12_resize` to isolate any `mir2wgsl` codegen overhead.
  - Record numbers and proven-vs-tested boundaries in [`README.md`](/README.md). If VRAM-resident performance lands within 1.25× of hand-written WGSL, file a follow-up issue in `moq-dev/moq` scoping adoption specifically for a packed-NV12 WebGPU/`wgpu` downscale path (explicitly noting what extra texture or PTX work would be needed to touch `nv12.wgsl` or CUDA).

## Required

- [Build strict mir2wgsl compute-shader backend and snek wgsl CLI with naga + Lavapipe CI](/quest/m19/mir2wgsl-backend.md) - supplies `mir2wgsl`, `snek wgsl`, pure return-by-value codegen, and Lavapipe CI

## Hosts

- linux - requires x86-64 Linux for Rattle proof and `desktop` Radeon 610M GPU benchmark
- x86_64
