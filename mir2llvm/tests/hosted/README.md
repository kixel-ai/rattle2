# Hosted programs on Linux and Apple Silicon macOS

`mir2llvm::hosted::translate` takes a program from `rattle_ir::pkg::program` or `rattle_ir::pkg::hosted`, its lowered `fn() -> u8` entry path and the target options.
`hosted::translate_units` splits it, and `hosted::objects` compiles the parts and `mir2llvm::RUNTIME` for a position-independent executable. A single unit is optimized with the runtime as one module.
Include `os::thread_local::destroy_all` when printing a program that drops thread locals.
Link all objects with `mir2llvm::hosted::RUNTIME` (C23 with the host headers), pthreads and any required shims.
The [hosted example](../../examples/hosted.rs) takes a hosted package by default. Pass `--program` for plain `mirtext program` input.

The supported hosts are x86-64 Linux, ARM64 Linux and ARM64 macOS. Both entry points reject other targets, including Intel Macs.
The pinned library uses Linux x86-64 syscall constants and layouts throughout.
On macOS the runtime translates those to Darwin, uses a directory stream per enumerated descriptor, and maps logical CPUs to the affinity mask.
It requests uncached I/O for `O_DIRECT` on a best-effort basis and uses `fsync` for `fdatasync`.
Growing a mapping allocates and copies it on Darwin. Failure leaves the old mapping intact.
Worker drops run before Mach-O thread-local storage goes away.

## Verification

Rattle's proofs end at MIR. The fixture is unproved and the translation and C runtime are tested only.
Generate the fixture from the repository root on x86-64 Linux. This compares the native program with the expected output and checks the threaded portion with Rattle's interpreter. Its interpreter lacks the filesystem and affinity calls.

```sh
nix develop --command quest gate mir2llvm/tests/hosted/generate.sh
```

Copy `.tmp/hosted.json` to the same relative path on each test host. Run the fixture as one module and as four parallel units at `-O2`, both plain and with AddressSanitizer (also UndefinedBehaviorSanitizer on C).
The native binary prints the worker drop. The hosted process also checks the main thread's drop at exit.

```sh
nix develop --command nix develop .#llvm --command quest gate mir2llvm/tests/hosted/run.sh
nix develop --command quest gate just llvm hosted
```

The second command runs the C ABI and pthread checks in both modes, also part of `just ci`.
These exercise all 28 calls (24 on macOS, which has none of the calls on a child process), including 128 filenames read through a 25-byte buffer, as well as input bounds, mapping changes and thread-local destruction.
