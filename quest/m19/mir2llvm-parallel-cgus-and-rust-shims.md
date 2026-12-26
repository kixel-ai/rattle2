# [M] Parallel LLVM codegen units and extern "Rust" shim linking in mir2llvm

## Goal

Enable [`mir2llvm`](/mir2llvm) (and the MIR packer / [`rattle-ir`](/rattle-ir)) to lower `extern "Rust"` foreign calls against `rattle shims`-generated C-ABI wrappers and emit large programs (200k+ monomorphized functions, like `compiler/cli/rattle`) as `N` parallel LLVM codegen units so compilation scales across `azure-arm`'s 128 cores.

Non-goals: changing `.rpkg` `schema_version = 1` for ordinary library crates, or proving `extern "Rust"` code.

## Plan

The 2026-12-26 spike showed `rattle_ir::pkg::program` (1.21s) and `rattle_lower::mono::lower` (2.32s, 208,911 functions, 2.0 GB RSS) already handle the full 209-crate `compiler/cli/rattle` MIR easily, leaving two concrete gaps:

- **`extern "Rust"` foreign declarations (`antt.shims`):**
  - `rattle mir` writes `(Unit, Foreign)` where `Foreign` holds the 136 reachable `antt::facade::*` `extern "Rust"` declarations (which `mirtext`'s `Unit`-only walk currently prints as `"missing"` `#<hash>` items).
  - Add a clean hosted/compiler MIR packing path (extending [`rattle/mirtext`](/rattle/mirtext) or a dedicated `program` mode) that records `Foreign` entries with their exact `rattle_shim_<path>_<hash>` C symbol names and signatures matching `compiler/backend/abi/ffi/foreign/src/shims.rt`.
  - Wire [`rattle-ir`](/rattle-ir) / [`rattle-lower`](/rattle-lower) / [`mir2llvm`](/mir2llvm) so calls to `extern "Rust"` functions emit direct C-ABI calls to those `rattle_shim_*` symbols (pointers for opaque `Box<T>`, `(ptr, len)` / `#[repr(C)] struct Slice<T>` for `&str`/`&[u8]`, scalars by value), linkable directly against Cargo-built `libantt_facade.a` + `antt.shims`.
- **Parallel LLVM codegen units (CGUs):**
  - Add an `emit_units(count: usize)` (or partitioned module emission) API in [`mir2llvm`](/mir2llvm) that deterministically partitions a `MonoProgram`'s functions across `N` `.ll` modules (sharing external declarations for cross-CGU calls, statics, and thread-locals; promoting cross-CGU-referenced internal symbols to `hidden` external linkage), then compiles all `N` `.ll` files to `.o` in parallel via `clang`/`llc` and links with `ld.lld`.
  - Keep single-module `mir2llvm::translate` unchanged for ordinary FFI libraries and `mir2llvm-tv`.
- **Verification (proven vs tested):**
  - **Proven:** nothing new. **Tested only:** add an integration test in [`mir2llvm/tests`](/mir2llvm/tests) compiling a multi-CGU (`N = 4`) Rattle program that calls a small Rust `staticlib` through `rattle_shim_*` (`Box<T>` opaque handles, `&str`/`&[u8]` slices, scalars, drops), verifying identical output to single-CGU emission on both `x86_64-linux` and `aarch64-linux` (real 208k-function scale is verified directly on `compiler/cli/rattle` in [`arm64-rattle-build-and-parity.md`](/quest/m19/arm64-rattle-build-and-parity.md), without a synthetic `N = 64` CGU test).

## Related

- [Add hosted Linux runtime intrinsics to `mir2llvm`](/quest/m19/mir2llvm-hosted-runtime.md) - parallel prerequisite for running `compiler/cli/rattle`
- [Build native `aarch64-linux` `rattle` via `mir2llvm` and verify MIR parity](/quest/m19/arm64-rattle-build-and-parity.md) - uses parallel CGUs and `antt.shims` linking

## Hosts

- linux
- aarch64
- x86_64
