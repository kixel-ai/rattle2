# Hosted programs on Linux and Apple Silicon macOS

`mir2llvm::hosted::translate` takes a program from `rattle_ir::pkg::program` or `rattle_ir::pkg::hosted`, its lowered `fn() -> u8` entry path and the target options.
`hosted::translate_units` splits it, and `hosted::objects` compiles the parts and `mir2llvm::RUNTIME` for a position-independent executable. A single unit is optimized with the runtime as one module. Optimized multi-unit builds use ThinLTO through `ld.lld` on ELF and `llvm-lto2` on Apple and Windows targets, while `-O0` and sanitizer builds keep independent objects.
Include `os::thread_local::destroy_all` when printing a program that drops thread locals.
Link all objects with `mir2llvm::hosted::RUNTIME` (C23 with the host headers), pthreads and any required shims. `hosted::save_runtime` writes it beside the `hosted.h` that it includes.
[`hosted.h`](../../src/hosted.h) has the prototype of each function that crosses between Rattle and C. It is generated from the table in [`hosted.rs`](../../src/hosted.rs) that also gives LLVM's declarations, so a definition in C that differs doesn't compile. After a change to the table, run `MIR2LLVM_WRITE_HEADER=1 cargo test -p mir2llvm --lib hosted_h`.
The [hosted example](../../examples/hosted.rs) takes a hosted package by default. Pass `--program` for plain `mirtext program` input.

The supported hosts are x86-64 Linux, ARM64 Linux and ARM64 macOS. Both entry points reject other targets, including Intel Macs.
The pinned library uses Linux x86-64 syscall constants and layouts throughout.
On macOS the runtime translates those to Darwin, uses a directory stream per enumerated descriptor, and maps logical CPUs to the affinity mask.
It requests uncached I/O for `O_DIRECT` on a best-effort basis and uses `fsync` for `fdatasync`.
Growing a mapping allocates and copies it on Darwin. Failure leaves the old mapping intact.
Worker drops run before Mach-O thread-local storage goes away.

## Processor features

A hosted program is for its target's baseline. `--features +sha,+avx2` on x86-64 or `--features +sha2,+aes` on ARM64 lets its code use those too, by the names of [`X64Feature` and `Arm64Feature`](../../src/processor.rs). Other names are refused.
The translator writes the set into the program as `mir2llvm_features`. `main` in [`hosted.c`](../../src/hosted.c), itself compiled with explicit baseline flags (`-march=x86-64` on x86-64, `-march=armv8-a -mcpu=generic` on ARM64), compares it with `CPUID` and `XGETBV`, Linux's `AT_HWCAP` or macOS's `hw.optional.arm`, before anything of the program runs. On a host that lacks one, the program writes the missing feature names directly to `STDERR_FILENO` and exits with 1:

```text
this program is compiled for processor features that this host lacks: sha
```

There is no second copy of the code to fall back to. `hosted.h` lists the features from the same table, so one without a probe doesn't compile.
A processor's own name, such as `x86-64-v4`, lets LLVM use extensions that are on no list of ours and that nothing would probe. `hosted::translate` refuses it, and `--cpu` of the example only stands for the features of that processor that we do list.

## Verification

Rattle's proofs end at MIR. The fixture is unproved and the translation and C runtime are tested only.
Generate the fixture from the repository root on x86-64 Linux. This compares the native program with the expected output and checks the threaded portion with Rattle's interpreter. Its interpreter lacks the filesystem and affinity calls.

```sh
nix develop --command quest gate mir2llvm/tests/hosted/generate.sh
```

Copy `.tmp/hosted.json` to the same relative path on each test host. Run the fixture as one module and as four parallel units at `-O2`, both plain and with AddressSanitizer (also UndefinedBehaviorSanitizer on C).
The native binary prints the worker drop. The hosted process also checks the main thread's drop at exit.
The fixture hashes a block with the library's SHA-256 steps. `run.sh` builds it also with the processor's instructions for them, whose answer has to be that of Rattle's interpreter.

```sh
nix develop --command nix develop .#llvm --command quest gate mir2llvm/tests/hosted/run.sh
nix develop --command quest gate just llvm hosted
```

The second command runs the C ABI and pthread checks in both modes, also part of `just ci`.
The gate also compares a program with and without those instructions, looks for them in its code, and checks that it stops with the message above where they are missing: with `qemu-x86_64 -cpu qemu64` on x86-64 Linux, and everywhere by a feature that no processor has and by made-up answers of each probe.
These exercise all 32 calls, including Linux socketpair and SCM_RIGHTS descriptor passing with FD_CLOEXEC and zero-fd-leak checks, plus 128 filenames read through a 25-byte buffer, as well as input bounds, mapping changes and thread-local destruction.

The hosted example accepts `--allocator system`, `--allocator mimalloc:OBJECT`
or `--allocator heap:OBJECT` for standalone executables. The latter two are
explicit opt-ins and are rejected with `--asan`. Shared FFI libraries continue
to use host `malloc`. Custom allocator objects may run pre-`main` constructors
(`.init_array` / `__mod_init_func`, such as `mimalloc`) before `hosted.c`'s
feature check in `main`, so compile them for the target's baseline processor.
Set `MIR2LLVM_TEST_ALLOCATOR` to a pinned allocator
object when running the hosted C gate to exercise over-aligned, zeroed,
reallocating and impossible-size allocations through that object.

Single-program hosted `mir2llvm` builds also run a program's custom Rattle
`#[global_allocator]` (`global::extern-{allocate,allocate_zeroed,reallocate,deallocate}`)
directly, independently of `hosted::Allocator`: `rattle-lower` lowers
`global::extern-*` as normal Rattle code while `heap::alloc::impl-Allocator-for-Heap::*`
underneath lowers to `@mir2llvm_{allocate,allocate_zeroed,reallocate,deallocate}`
with opaque allocator calls so `-O3` preserves `Err(AllocError)`. `Program::join`
still refuses joining programs with custom heaps. `just llvm hosted` exercises
live-byte tracking and deterministic OOM refusal at `-O0` and `-O3` (tested only).

## `snek` opt-in

On x86-64 Linux, `snek` keeps Rattle's native executable backend as the default.
Use `snek prove --hosted --executable CRATE` to select the tested `mir2llvm`
executable backend for one invocation. A crate can persist that choice for its
standalone programs with `hosted = true` in its `snek.toml`. Rattle still proves
the MIR of those executable builds. The lowering, LLVM output and this hosted
runtime are tested only. `snek bench --hosted` instead generates an unproved
benchmark driver and checks its output against recorded interpreter answers.
Set `MIR2LLVM_HOSTED_FEATURES=+sha` (or `+sha2` on ARM64) to let such programs use those
processor features, as `--features` does above. The set is part of each step's key and of
the executable's. Helpers that `snek` builds for itself stay on the baseline.
`[foreign]` crates remain on the native path for their image and axiom verdicts
and cannot set `hosted = true`.
