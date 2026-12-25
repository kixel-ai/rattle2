# [M] Prove packed-u32 NV12 box-average resize kernel in Rattle for CPU and WebGPU

## Goal

Write and prove `rattle/nv12_resize` (`#![total]`, `#![never_panics]`, `specs/Allows.antt` `no_more`, `u32`-bounded dimensions) implementing packed-`u32` luma (4 pixels/invocation) and interleaved-UV (2 UV pairs/invocation) box-average downscaling matching `moq-video`'s `nv12_resize.cu` bit-for-bit, compile the single proved Rattle source to both CPU (`mir2rs`/`mir2llvm`) and WebGPU (`snek wgsl`), verify bit-exact parity on Lavapipe and Radeon 610M, and measure VRAM-resident vs upload/readback GPU latency against CPU SIMD and hand-written WGSL.

Non-goals: editing `moq-dev/moq` directly in this PR, texture-sampler bilinear scaling (`nv12.wgsl`), or upscaling filters.

## Plan

Settled decisions:
- ✅ Target `nv12_resize` as the primary `mir2wgsl` production video kernel because `moq-video` currently maintains 3 separate implementations of pixel conversion/resizing (CPU Rust, `nv12.wgsl`, `nv12_resize.cu`/`rgba_to_nv12.cu`) and `nv12_resize` is pure integer box-average math requiring zero texture/sampler axioms.

Implementation:
- **Proved Rattle crate (`rattle/nv12_resize`):**
  - Define a `#[repr(C)]` uniform `ResizeConfig` (source/destination width, height, and word-aligned pitch, with ghost invariants enforcing `width > 0`, `height > 0`, 4-byte aligned pitches, and `< 2^31` buffer bounds so every `u32` index is proved in-bounds and overflow-free).
  - Prove `resize_luma_word(id: u32, cfg: &ResizeConfig, src: &[u32], dst: &mut [u32])` (computing 4 horizontally adjacent luma bytes and packing into one `u32` — zero sub-word write races) and `resize_chroma_word(id: u32, cfg: &ResizeConfig, src: &[u32], dst: &mut [u32])` (2 interleaved UV pairs per `u32`) equal to the exact half-open box-average formula `(sum + n / 2) / n` of `moq-video/src/frame/nv12_resize.cu` in `specs/Lib.antt`.
  - Enforce `specs/Allows.antt` `no_more` across both kernels so Rattle proves zero allocation and zero panics.
- **Dual CPU + WebGPU compilation & parity:**
  - Compile via `snek wgsl` (emitting `.wgsl` + typed Rust/TS descriptors) and via `mir2rs` / `mir2llvm`.
  - Run differential parity across Rattle's interpreter, `mir2rs` CPU, `wgpu` Lavapipe (in `just ci`), and a reference port of `nv12_resize.cu` across odd/even simulcast ladder rungs (`1920x1080 → 1280x720`, `960x540`, `640x360`, `320x180`, 1:1 copy, and edge dimensions).
- **Real-GPU benchmark & go/no-go record:**
  - Add a benchmark recipe (`just wgsl-bench nv12_resize`) measuring 1080p→720p and 1080p→360p on local Radeon 610M (`desktop`): (a) VRAM-resident GPU compute pass time (GPU timestamp query), (b) full host upload + dispatch + readback wall time, (c) CPU `mir2rs` SIMD time, and (d) a hand-written WGSL copy of `nv12_resize` to isolate any `mir2wgsl` codegen overhead.
  - Record numbers and proven-vs-tested boundaries in [`README.md`](/README.md). If VRAM-resident performance lands within 1.25× of hand-written WGSL, file a follow-up issue in `moq-dev/moq` proposing replacing `moq-video`'s duplicated CPU/CUDA/WGSL resize code with `rattle/nv12_resize`.

## Required

- [Build strict mir2wgsl compute-shader backend and snek wgsl CLI with naga + Lavapipe CI](/quest/m19/mir2wgsl-backend.md) - supplies `mir2wgsl`, `snek wgsl`, and Lavapipe CI

## Hosts

- linux - requires x86-64 Linux for Rattle proof and `desktop` Radeon 610M GPU benchmark
- x86_64
