# AVX-512 super-kernels and mir2wgsl compute shaders

## Goal

Ship proven AVX-512 acceleration (`Simd<T, 64>` 3-tier runtime dispatch in `mir2rs` and `mir2llvm`, plus zero-frame verified `asm fn` leaves extracted via `asm2obj` for ops `Simd` cannot express such as `vpcompressb` RBSP unescaping, `flate` `put_wide`, and `vpmaddubsw` H.264 MC) and a strict `mir2wgsl` compute-shader backend for VRAM-resident pure-integer video kernels (`nv12_resize`, ME SATD lookahead), verified differentially against Rattle's interpreter, so `moq`, `moq-video`, and `kodecs` get 2×–20× faster hot kernels from one proved Rattle source without regressing non-AVX-512 or non-GPU targets.

Non-goals: GPU audio (`comb`, `moq-audio`), per-macroblock GPU H.264 transforms or CPU-decoder deblocking, `pext`/`pdep` QUIC varints or Exp-Golomb/CABAC `asm fn`, texture/sampler foreign shader intrinsics in `mir2wgsl`, forking pinned Rattle (`3237c149`), or modifying `moq`/`kodecs` directly from this repository.

## Plan

Three independent tracks fan out in two parallel waves (foundation quests run concurrently, then kernel quests run concurrently):

- **Track 1 — AVX-512 `Simd<T, 64>` dispatch:** add opt-in 3-tier x86-64 runtime dispatch (`SSE2` / `AVX2+FMA` / `AVX-512F+BW+VL`) in `mir2rs` and `mir2llvm`, then widen `h264_transform` (8-block `i16x32`) and `rbsp`/`wire_simd` (64-byte `u8x64`) with zero assembly proofs.
- **Track 2 — Verified AVX-512 `asm fn` + `asm2obj` leaf bridge:** because pinned Rattle refuses `asm fn` in `--mir` files and in foreign-code `conditional_verdict`s, prove each zero-frame SysV AMD64 `asm fn` in a zero-foreign Rattle crate under `--processor x86-64-v4+vbmi2+vnni+vpopcntdq`, mechanically verify zero relocations and zero negative-`rsp` stack accesses (signal-safe), and dispatch the verified leaf bytes behind runtime CPUID in `mir2rs` and `mir2llvm` on SysV x86-64 targets (with proved MIR fallback on `windows-x64`, ARM64, WASM, and older x86-64 CPUs). Ship three non-`Simd` super-kernels: `vpcompressb` RBSP unescaping + 64-byte `kshiftlq` start-code scanning, Anthropic's already-proved `put_wide` Huffman packer in `flate`, and `vpmaddubsw` H.264 6-tap luma + bilinear chroma MC.
- **Track 3 — Strict `mir2wgsl` compute backend:** compile strictly confined (`total`, `Abort`-free, alloc-free, `u32`-bounded) pure-buffer Rattle MIR to `@compute` WGSL plus minimal typed Rust/TS binding descriptors via `snek wgsl`, validated with `naga` reflection and headless Mesa Lavapipe `wgpu` execution in `just ci`. Prove and benchmark two VRAM-resident video kernels: packed-`u32` `nv12_resize` (matching `moq-video`'s `nv12_resize.cu` bit-for-bit) and a full-frame 16×16 ME SATD lookahead grid.

**Explicit trust base:** Rattle proves the MIR (and for `asm fn`, the x86-64 machine-code bytes against its formal x86 model). `mir2rs`, `mir2llvm`, `asm2obj` leaf extraction and CPUID dispatch, `mir2wgsl`, generated binding descriptors, `naga`, and GPU drivers are **tested** (differential parity against Rattle's interpreter plus planted bugs and QEMU feature-gating checks), never claimed proved.
