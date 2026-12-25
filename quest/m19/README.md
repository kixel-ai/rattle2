# AVX-512 super-kernels and mir2wgsl compute shaders

## Goal

Ship proven AVX-512 acceleration (`Simd<T, 64>` 3-tier runtime dispatch in `mir2rs` and `mir2llvm`, plus zero-frame verified `asm fn` leaves extracted via `asm2obj` for ops `Simd` cannot express such as `vpcompressb` RBSP unescaping) and a strict pure-integer `mir2wgsl` compute-shader backend for VRAM-resident video kernels (`nv12_resize`, ME SATD lookahead), verified differentially against Rattle's interpreter, so `moq`, `moq-video`, and `kodecs` get 2×–20× faster hot kernels from one proved Rattle source without regressing non-AVX-512 or non-GPU targets.

Non-goals: GPU audio (`comb`, `moq-audio`), per-macroblock GPU H.264 transforms or CPU-decoder deblocking, `pext`/`pdep` QUIC varints or Exp-Golomb/CABAC `asm fn`, `flate` `put_wide` (`put_tokens` is <3% of write instructions on MoQ's short frames), H.264 MC `asm fn` (`kodecs-h264` already ships hand-written AVX2 `naked_asm!` luma and AVX2 chroma), WGSL floats (`f32`/`f64`) or texture/sampler foreign shader intrinsics, CUDA PTX emission, forking pinned Rattle (`3237c149`), or modifying `moq`/`kodecs` directly from this repository.

## Plan

Three independent tracks fan out in two parallel waves (3 foundation quests concurrently, then 4 kernel quests concurrently):

- **Track 1 — AVX-512 `Simd<T, 64>` dispatch:** add opt-in 3-tier x86-64 runtime dispatch (`SSE2` / `AVX2+FMA` / `x86-64-v4`) in `mir2rs` and `mir2llvm` (with a dedicated `cache = false` `[tests.avx512]` gate in `quest.toml`), then widen `h264_transform` (8-block `i16x32`), `wire_simd` (`u8x64`), and `rbsp::start_code::find` (`u8x64`) with zero assembly proofs.
- **Track 2 — Verified AVX-512 `asm fn` + `asm2obj` leaf bridge:** because pinned Rattle refuses `asm fn` in `--mir` files and in foreign-code `conditional_verdict`s, prove each zero-frame SysV AMD64 `asm fn` in a zero-foreign Rattle crate under `--processor x86-64-v4+vbmi2+vnni+vpopcntdq` against a shared functional AnTT spec of its portable twin, mechanically verify zero relocations, zero negative-`rsp` stack accesses (signal-safe), and contract parity, and propagate the verified leaf bytes transitively across Rattle dependencies behind runtime CPUID dispatch in `mir2rs` and `mir2llvm` on SysV x86-64 targets (with proved MIR fallback on `windows-x64`, ARM64, WASM, and older x86-64 CPUs). First super-kernel: `vpcompressb` RBSP `00 00 03` unescaping for `kodecs_h264` and `kodecs_h265`.
- **Track 3 — Strict `mir2wgsl` compute backend:** compile strictly confined (`total`, `Abort`-free, alloc-free, `u32`-bounded, pure-integer return-by-value) Rattle MIR to `@compute` WGSL plus minimal typed Rust/TS binding descriptors via `snek wgsl`, validated with `naga` reflection and headless Mesa Lavapipe `wgpu` execution in `just ci`. Prove and benchmark two VRAM-resident video kernels: packed-`u32` NV12 box-average downscaling (`nv12_resize`) and a full-frame 16×16 ME SATD lookahead grid.

**Explicit trust base:** Rattle proves the MIR (and for `asm fn`, the x86-64 machine-code bytes against its formal x86 model). `mir2rs`, `mir2llvm`, `asm2obj` leaf extraction and CPUID dispatch, `mir2wgsl`, generated binding descriptors, `naga`, and GPU drivers are **tested** (differential parity against Rattle's interpreter plus planted bugs, synthetic CPUID/XCR0 unit tests, and QEMU fallback checks), never claimed proved.
