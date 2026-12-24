# [M] Run mir2llvm on every platform that moq ships to

## Goal

What `mir2llvm` writes is tested on Linux, macOS, iOS, Android and Windows, on x86-64 and ARM64 where each has both, and a debugger shows the lines of the `.rt` source.

## Plan

- **Runs:** today Linux on both processors and macOS on ARM64 replay what the interpreter recorded, and [call the libraries from C](/README.md#a-library-that-c-calls). Elsewhere `clang` agrees on how each value is passed, and nothing ran. Add x86-64 macOS under Rosetta and the iOS simulator on `mini`, Windows on `windows`, and Android in its emulator. What can't run stays marked as only compiled.
- **The runtime,** 230 lines of C for allocation, `abort`, the futex, output and a call by address: Windows and Apple have no `futex`, so give each its own wait on an address. Allocation goes to the platform's `malloc` until a binding names another.
- **Debug information:** functions, lines and the names of parameters. Rattle keeps no line in MIR, so take them from [the marks](/rattle/lines) that `just rs-inspect` uses, and say what an unoptimized build pays for it. `rustc` spends 40% of its instructions there on `moq_wire`.
- **The library:** [the shared and the static one](/README.md#a-library-that-c-calls), which `just c` makes only for the host, for each target. Set the flags that the packagers need, such as 16 KiB pages for Android and an install name on Apple.
- Give the size and the CPU time of a build for each target.

## Hosts

- macos - `mini`, for macOS, iOS and Android. Windows over SSH on `windows`, and Linux on `desktop` and `azure-arm`
