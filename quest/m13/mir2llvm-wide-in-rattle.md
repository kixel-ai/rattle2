# [M] Replace mir2llvm/src/wide.c with proven Rattle

## Goal

Replace the 134 lines of unproved C in [`mir2llvm/src/wide.c`](/mir2llvm/src/wide.c) (`__udivti3`, `__umodti3`, `__divti3`, `__modti3`, `__floatuntidf`, `__floatuntisf`, `__floattidf`, `__floattisf`, and `roundeven`/`roundevenf`) with a proven native Rattle crate compiled by `mir2llvm`, keeping only OS allocator/futex/write shims in [`mir2llvm/src/runtime.c`](/mir2llvm/src/runtime.c).

Non-goals: replacing OS-specific `futex`/`WaitOnAddress`/`dispatch_semaphore`/`malloc` syscalls in `runtime.c`, or proving LLVM's backend lowering.

## Plan

Decided 2026-12-26:
- ✅ Replace `wide.c` (pure arithmetic/rounding) with proven Rattle while keeping OS-syscall shims (`runtime.c`) in C (rejected: keeping hand-written 128-bit C math unproved; porting OS futex syscalls into Rattle where `mir2llvm` targets 10 OSes).

Implementation:
- **New proven crate `rattle/mir2llvm_wide`:**
  - Implement 128-bit unsigned/signed division and remainder (`__udivti3`/`__umodti3`/`__divti3`/`__modti3`), 128-bit integer-to-`f32`/`f64` conversion (`__floatuntidf`/`__floatuntisf`/`__floattidf`/`__floattisf`), and IEEE 754 round-half-to-even (`roundeven`/`roundevenf`) in native Rattle using `carrying_mul`/64-bit limbs (no 128-bit `/` or `%` self-recursion!).
  - Prove `#![never_panics]`, `#![total]`, exact Euclidean division (`of == q * by + r && r < by`) for `by != 0`, and signed division/remainder identities in AnTT.
- **Integrate into `mir2llvm` (`mir2llvm/src/{library.rs,target.rs}`, delete `mir2llvm/src/wide.c`):**
  - Emit/link `mir2llvm_wide`'s LLVM IR with internal/hidden visibility whenever a crate uses 128-bit division/float conversions or x86-64 `roundeven`, keeping all 10 `--target all` builds SDK-free and reproducible.
- **Verification (proven vs tested):**
  - **Proven:** 64-bit Rattle MIR of `rattle/mir2llvm_wide` (panic freedom, termination, exact integer division identities). **Tested only:** `mir2llvm` IR emission, `mir2llvm-tv` validation (add `mir2llvm_wide` to `mir2llvm-tv`), float rounding bit-parity against `wide.c`/Python reference vectors, and 20M random 128-bit divisions across x86-64/ARM64 Linux, macOS, Android, and Windows.
  - Run `just mir --upload mir2llvm_wide`, `just platforms`, and `just ci`.

## Hosts

- linux - proving `rattle/mir2llvm_wide` and uploading MIR requires `x86_64` Linux
- x86_64
