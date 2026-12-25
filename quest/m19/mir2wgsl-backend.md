# [L] Build strict mir2wgsl compute-shader backend and snek wgsl CLI with naga + Lavapipe CI

## Goal

Add `mir2wgsl` (reusing [`rattle-ir`](/rattle-ir)) and `snek wgsl` translating strictly confined pure-buffer Rattle MIR (`total`, `Abort`-free, alloc-free, `u32`-bounded) into validated `@compute` WGSL shaders plus minimal typed Rust and TypeScript binding descriptors (uniform layout, storage bindings, workgroup size), refusing every unsupported MIR construct by name, with automated `naga` reflection and headless Mesa Lavapipe `wgpu` differential parity tests in `just ci`.

Non-goals: vertex/fragment shaders, `texture_2d`/`sampler` foreign intrinsics, 64-bit integer emulation in WGSL, `workgroupBarrier` / shared-memory synchronization, or compiling arbitrary non-shader crates.

## Plan

Settled decisions:
- ✅ Pure-buffer `u32`/`i32`/`f32` compute-shader subset with zero texture/sampler foreign intrinsics, validated by `naga` + Mesa Lavapipe `wgpu` execution in `just ci` plus a real-GPU benchmark recipe (rejected: texture/sampler axioms from day one, `naga`-only CI without GPU execution).
- ✅ Emit `.wgsl` plus minimal typed Rust and TypeScript binding descriptors (uniform struct layout, storage binding indices, workgroup size) via `snek wgsl`, checked against `naga` reflection (rejected: raw `.wgsl` text only — prevents host/shader struct-layout drift for `moq-video` and WebGPU browsers).

Architecture & refusal rules:
- **Kernel entry convention (`[wgsl]` in `snek.toml`):** an exported compute kernel is a Rattle `#[total]` function with fixed invocation signature `fn kernel(id: u32, cfg: &Config, src: &[u32], dst: &mut [u32])` (or multiple read-only `&[u32]` / disjoint read-write `&mut [u32]` storage slices plus one `#[repr(C)]` `Copy` uniform `Config` of `u32`/`i32`/`f32`/fixed arrays). Each invocation owns disjoint `u32`-aligned output words so concurrent GPU threads never sub-word data-race.
- **Strict MIR confinement & refusal-by-name:**
  - Require `total` in `interface.txt` (proving loop termination — no GPU TDR/watchdog hangs).
  - Refuse by name: `Statement::Abort` (requires `#![never_panics]` / no reachable panics), heap allocation intrinsics, syscalls, atomics/locks/futexes, `ThreadLocalPointer`, indirect calls/`dyn`, recursion, raw-pointer casts/aliasing across storage buffers, `u64`/`i64`/`u128`/`i128`/`f64`, and non-`u32` storage slices (`&[u8]`/`&mut [u8]` are refused unless packed into `u32` so sub-word races are impossible).
  - **32-bit `usize` soundness rule:** since Rattle proves `core` for 64-bit `usize` while WGSL indices are `u32`, require every uniform/slice length to be bounded below `2^31` (enforced via Rattle `Config` invariant or boundary guard) and narrow `usize` index arithmetic to `u32` only on provably bounded expressions; refuse unbounded 64-bit arithmetic.
- **Structured MIR → WGSL lowering (`mir2wgsl`):**
  - Map `rattle-ir`'s structured statements (`Block`, `Loop`, `Cond`, `Switch`, `Exit(depth)`) directly to WGSL structured control flow (`loop { ... break; }`, `if`, `switch`) with explicit loop-exit flags where multi-level `Exit` occurs.
  - Lower `u32`/`i32`/`f32`/`bool`, `#[repr(C)]` structs, small fixed arrays (`var<function>`), and `vec{2,3,4}`/`Simd<T, {2,4}>` cleanly to WGSL types; handle uniform std140/WGSL 16-byte alignment rules explicitly and check every offset against `naga::Module` reflection.
  - Emit both `.wgsl` and tiny typed Rust (`bytemuck`-compatible plain `#[repr(C)]` uniform struct + bind-group layout constants) and TypeScript (`Uint32Array`/`Float32Array` uniform packer + `GPUBindGroupLayoutDescriptor` constants) descriptors.
- **CI, testing & trust base:**
  - Add `naga` and `wgpu` dev-dependencies to [`Cargo.toml`](/Cargo.toml) and Mesa Lavapipe (`mesa` Vulkan ICD) to [`flake.nix`](/flake.nix) so `just ci` executes emitted shaders headlessly on Linux x86-64 and ARM64 without needing physical GPUs.
  - Prove a small smoke kernel crate (`rattle/wgsl_smoke`: vector add, structured nested-loop prefix/clamp, `#[repr(C)]` uniform struct) and verify 100% bit-exact parity across Rattle's interpreter, `mir2rs`, and `wgpu` Lavapipe (plus real GPU when present).
  - Test refusal-by-name on ≥12 unsupported constructs (`Abort`, heap `Vec`, `u64`, `&mut [u8]`, atomics, `dyn`, recursion, etc.) and plant ≥6 translator bugs (swapped operator, wrong shift direction, wrong uniform field offset, dropped loop exit, wrong storage binding index, unsigned/signed div mismatch) — every planted bug must be caught by `just ci`.
  - Document explicitly in [`README.md`](/README.md): Rattle proves MIR termination, bounds, arithmetic, and functional contracts; `mir2wgsl`, binding descriptors, `naga`, and GPU drivers are **tested**.

## Related

- [Prove packed-u32 NV12 box-average resize kernel in Rattle for CPU and WebGPU](/quest/m19/wgsl-nv12-resize.md) - first production-shaped video kernel
- [Prove full-frame 16x16 ME SATD lookahead grid kernel for WebGPU and measure CPU crossover](/quest/m19/wgsl-me-satd-grid.md) - GPU vs CPU SIMD crossover benchmark

## Hosts

- linux - Mesa Lavapipe headless Vulkan CI on x86-64/ARM64 Linux (`desktop` also provides Radeon 610M for real-GPU verification)
