# [M] Add hosted Linux runtime intrinsics (24 syscalls, spawn, inputs, TLS drops) to mir2llvm

## Goal

Extend [`mir2llvm`](/mir2llvm) and its C runtime so `mir2llvm` translates and executes full hosted Rattle binaries (not just pure FFI libraries) on `x86_64-linux` and `aarch64-linux`, covering every OS intrinsic and syscall reachable from `compiler/cli/rattle` without modifying `library/std`.

Non-goals: all 318 syscalls in `std::os::linux` (stick to the 24 reachable by `rattle`, plus fail-loud refusal on anything else), macOS/Windows hosted runtime, or verified OS/syscall proofs.

## Plan

The 2026-12-26 spike audited all 56,176 functions reachable from `rattle::main` and enumerated the exact hosted surface missing from [`mir2llvm/src/intrinsic.rs`](/mir2llvm/src/intrinsic.rs) and [`mir2llvm/src/emit.rs`](/mir2llvm/src/emit.rs):

- **24 Linux syscalls in `mir2llvm`'s hosted C runtime** (keeping pure-library FFI builds lean via a hosted runtime flag/object):
  - `clock_gettime`, `close`, `fdatasync`, `fstat`, `fsync`, `ftruncate`, `getdents64`, `lseek`, `lstat`, `mkdir`, `nanosleep`, `newfstatat`, `openat`, `pread64`, `pwrite64`, `read`, `readv`, `renameat2`, `report`, `sched_getaffinity`, `statx`, `unlinkat`, `write`, `writev`.
  - **x86-64 ↔ host ABI shim on `aarch64-linux`:** Rattle's unmodified `library/std` hardcodes x86-64 `O_*` open flags (`O_DIRECT = 0o40000`, `O_DIRECTORY = 0o200000`, `O_NOFOLLOW = 0o400000` — which conflict on `aarch64`) and the 144-byte x86-64 `struct stat` layout (`st_mode` at offset 24, `st_nlink` at 16, etc.). Translate x86-64 `O_*` flags to host Linux flags in `openat` and pack host `struct stat` into the exact 144-byte x86-64 layout in `fstat`/`lstat`/`newfstatat` inside the C shim (note `statx` is already architecture-independent across x86-64 and ARM64).
- **Thread spawning & thread-local destructors:**
  - Lower `Intrinsic::Spawn` to a C runtime helper calling `pthread_create` with `pthread_attr_setstacksize` honoring Rattle's requested `stack_size` (`limits::WORKER_STACK_BYTES`, with `PTHREAD_STACK_MIN`/page rounding).
  - Allow `os::thread_local::REGISTERED` in [`mir2llvm/src/emit.rs`](/mir2llvm/src/emit.rs) strictly for hosted Linux builds (keeping the refusal for library FFI builds and non-Linux targets) and run registered Rattle thread-local destructors on thread exit via `pthread_key_create` (and at main-thread exit / `atexit` as Rattle's runtime does).
- **Startup inputs & heap pages:**
  - Support `#[intrinsic = "inputs"]` (currently emitted as `#7d1` / `core::operations::inputs`) by populating the 6-pointer read-only `Bounds` table (`ARGUMENTS`, `VARIABLES`, `PAST_STRINGS`, `ARGV`, `ENVP`, `PAST_POINTERS`) from `main(argc, argv, envp)` in the hosted C entry shim before calling `rattle::main`.
  - Confirm `FuncKind::Heap` (`mir2llvm_allocate`) intercepts `global::extern-allocate` cleanly for hosted programs; lower `MapPages`/`UnmapPages`/`RemapPages` (`mmap`/`munmap`/`mremap`) only if actually reachable in `compiler/cli/rattle`, and refuse them loudly otherwise.
- **Verification (proven vs tested):**
  - **Proven:** nothing new (Rattle proves MIR only). **Tested only:** add hosted integration fixtures exercising `std::fs` (open/create/read/write/pread/pwrite/renameat2/unlinkat/mkdir/read_dir/`metadata` checking `is_file`/`is_dir`/size/mtime), `std::env::args`/`vars`, `std::thread::Builder::stack_size` + `thread_local!` drops, `std::thread::available_parallelism`, and `std::time::Instant` — running natively on both `x86_64-linux` and `aarch64-linux` and checked differentially against Rattle's native x86-64 binary / interpreter (plus ASan on both arches).

## Related

- [Parallel LLVM codegen units and `extern "Rust"` shim linking in `mir2llvm`](/quest/m19/mir2llvm-parallel-cgus-and-rust-shims.md) - parallel prerequisite for compiling `compiler/cli/rattle`
- [Build native `aarch64-linux` `rattle` via `mir2llvm` and verify MIR parity](/quest/m19/arm64-rattle-build-and-parity.md) - consumes this hosted runtime

## Hosts

- linux - exercises Linux syscall ABI translation and `pthread` hosted runtime
- aarch64 - validates x86-64 ↔ ARM64 `O_*` and `struct stat` translation natively
- x86_64 - differential comparison against native Rattle x86-64 execution
