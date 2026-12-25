# [L] Build strict mir2wgsl compute-shader backend and snek wgsl CLI with naga + Lavapipe CI

## Goal

Add `mir2wgsl` (reusing [`rattle-ir`](/rattle-ir)) and `snek wgsl` translating strictly confined pure-integer Rattle MIR (`total`, `Abort`-free, alloc-free, `u32`-bounded, return-by-value outputs) into validated `@compute` WGSL shaders plus minimal typed Rust and TypeScript binding descriptors (uniform layout, storage bindings, workgroup size), refusing every unsupported MIR construct by name, with automated `naga` reflection and headless Mesa Lavapipe `wgpu` differential parity tests in `just ci`.

Non-goals: vertex/fragment shaders, floating-point types (`f32`/`f64`/`MaybeNan`, since WGSL floats allow FTZ and relaxed ULP bounds that break bit-exact parity), `texture_2d`/`sampler` foreign intrinsics, 64-bit integer emulation in WGSL, `&mut` storage slices, `workgroupBarrier` / shared-memory synchronization, or compiling arbitrary non-shader crates.

## Plan

Settled decisions:
- ✅ Pure-buffer pure-integer (`u32`/`i32`/`bool`) compute-shader subset with zero float or texture/sampler axioms, validated by `naga` + Mesa Lavapipe `wgpu` execution in `just ci` plus a real-GPU benchmark recipe (rejected: `f32` in the bit-exact subset, texture/sampler axioms from day one, `naga`-only CI without GPU execution).
- ✅ Emit `.wgsl` plus minimal typed Rust and TypeScript binding descriptors (uniform struct layout, storage binding indices, workgroup size) via `snek wgsl`, checked against `naga` reflection (rejected: raw `.wgsl` text only — prevents host/shader struct-layout drift for `wgpu` and WebGPU browsers).

Architecture & refusal rules:
- **Data-race-free kernel entry convention (`[wgsl]` in `snek.toml`):**
  - Every exported GPU kernel is a **pure** Rattle `#[total]` function taking only immutable inputs — `id: u32`, one `#[repr(C)]` `Copy` uniform `cfg: &Config` (composed solely of host-shareable `u32`/`i32` scalars, fixed arrays, or nested `#[repr(C)]` structs thereof — **no `bool`**, which WGSL forbids in `var<uniform>` buffers; use `u32` flags in uniform structs), and one or more read-only `&[u32]` storage slices — and **returning its per-invocation output by value** (`u32`, `[u32; K]`, or a `#[repr(C)]` struct of `u32`/`i32` fields).
  - `mir2wgsl` emits the `@compute @workgroup_size(64)` entry wrapper that guards `id < cfg.invocations` and writes the returned word(s) to `dst[id]` (or `dst[id * K + j]`). Because kernels cannot take `&mut` storage slices at all, concurrent GPU invocations can never race on shared output elements — transferring Rattle's single-call proof soundly to SIMT dispatch by construction.
- **Strict MIR confinement & refusal-by-name:**
  - Require `total` in `interface.txt` (proving finite termination of the source MIR; note termination does not guarantee execution completes within a GPU driver watchdog deadline).
  - Refuse by name: `&mut` parameters/storage slices, `bool` fields in uniform `Config` or return output structs (keeping `bool` only for locals and expressions), `Statement::Abort` (requires `#![never_panics]` / no reachable panics), heap allocation intrinsics, syscalls, atomics/locks/futexes, `ThreadLocalPointer`, indirect calls/`dyn`, recursion, raw-pointer casts/aliasing, `f32`/`f64`/`MaybeNan`, `u64`/`i64`/`u128`/`i128`, and non-`u32` storage slices (`&[u8]` is refused unless packed into `&[u32]`).
  - **32-bit `usize` soundness rule:** since Rattle proves `core` for 64-bit `usize` while WGSL indices are `u32`, require every uniform/slice length to be bounded below `2^31` (enforced via Rattle `Config` invariant or boundary guard) and narrow `usize` index arithmetic to `u32` only on provably bounded expressions; refuse unbounded 64-bit arithmetic.
- **Structured MIR → WGSL lowering (`mir2wgsl`):**
  - Map `rattle-ir`'s structured statements (`Block`, `Loop`, `Cond`, `Switch`, `Exit(depth)`) directly to WGSL structured control flow (`loop { ... break; }`, `if`, `switch`) with explicit loop-exit flags where multi-level `Exit` occurs.
  - Lower `u32`/`i32`/`bool`, `#[repr(C)]` structs, small fixed arrays (`var<function>`), and `vec{2,3,4}`/`Simd<T, {2,4}>` cleanly to WGSL types; handle uniform std140/WGSL 16-byte alignment rules explicitly and check every offset against `naga::Module` reflection.
  - Emit both `.wgsl` and tiny typed Rust (`bytemuck`-compatible plain `#[repr(C)]` uniform/output structs + bind-group layout constants) and TypeScript (`Uint32Array`/`Int32Array` uniform packer + `GPUBindGroupLayoutDescriptor` constants) descriptors.
- **CI, testing & trust base:**
  - Add `naga` and `wgpu` dev-dependencies to [`Cargo.toml`](/Cargo.toml) and Mesa Lavapipe (`mesa` Vulkan ICD) to [`flake.nix`](/flake.nix) so `just ci` executes emitted shaders headlessly on Linux x86-64 and ARM64 without needing physical GPUs.
  - Prove a small smoke kernel crate (`rattle/wgsl_smoke`: vector add, structured nested-loop clamp, `#[repr(C)]` uniform struct, multi-word struct return) and verify 100% bit-exact parity across Rattle's interpreter, `mir2rs`, and `wgpu` Lavapipe (plus real GPU when present).
  - Test refusal-by-name on ≥14 unsupported constructs (`&mut [u32]`, `f32`, `MaybeNan`, `Abort`, heap `Vec`, `u64`, `&[u8]`, atomics, `dyn`, recursion, etc.) and plant ≥6 translator bugs (swapped operator, wrong shift direction, wrong uniform field offset, dropped loop exit, wrong storage binding index, unsigned/signed div mismatch) — every planted bug must be caught by `just ci`.
  - Document explicitly in [`README.md`](/README.md): Rattle proves MIR termination, bounds, arithmetic, and functional contracts; `mir2wgsl`, generated `@compute` store wrappers, binding descriptors, `naga`, and GPU drivers are **tested**.

## Related

- [Prove packed-u32 NV12 box-average resize kernel in Rattle for CPU and WebGPU](/quest/m19/wgsl-nv12-resize.md) - first production-shaped video kernel
- [Prove full-frame 16x16 ME SATD lookahead grid kernel for WebGPU and measure CPU crossover](/quest/m19/wgsl-me-satd-grid.md) - GPU vs CPU SIMD crossover benchmark

## Hosts

- linux - Mesa Lavapipe headless Vulkan CI on x86-64/ARM64 Linux (`desktop` also provides Radeon 610M for real-GPU verification)
