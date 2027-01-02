# [S] Verify and harden capability-gated [foreign.hosted] dlopen/dlsym optional shared-library seams

## Goal

Verify and harden capability-gated `[foreign.hosted]` `dlopen`/`dlsym` optional shared-library seams (`-ldl`, bounded unavailable/missing-symbol/wrong-architecture reporting, deterministic `dlclose` teardown, explicit `imports.axioms` reporting `Claim::Conditional`, and fail-closed refusal under static musl linking) on `x86_64-linux` and `aarch64-linux` — plus an explicit documented macOS policy — so hosted Rattle services can probe optional host GPU/codec libraries (`libcuda.so.1`, `libnvinfer.so`, `libva.so`) cleanly without weakening Rattle's proof boundary.

Non-goals: exposing raw `dlopen`/`dlsym` or unchecked function-pointer intrinsics inside Rattle `std` or `hosted.c` (typed per-driver `[foreign.hosted]` C shims with explicit `imports.axioms` keep the axiom boundary auditable), implementing minimum-glibc version floors (tracked in [`hosted-linux-glibc-floor.md`](/quest/m21/hosted-linux-glibc-floor.md)), or claiming Rattle's MIR proofs cover dynamically loaded C/GPU libraries.

## Plan

Verified baseline on `main` and in-flight [`hosted-llvm-foreign-linking.md`](/quest/m21/hosted-llvm-foreign-linking.md):
- On `main`, [`snek/src/manifest.rs#L235-L238`](/snek/src/manifest.rs#L235-L238) refuses `[foreign]` + `--hosted` (`Error::HostedForeign`), while [`snek/src/hosted_llvm.rs#L475-L501`](/snek/src/hosted_llvm.rs#L475-L501) links dynamically against host libc.
- [`hosted-llvm-foreign-linking.md`](/quest/m21/hosted-llvm-foreign-linking.md) (PR `#918`) introduces `[foreign.hosted]` C sources, `imports.axioms`, `libraries = ["-lNAME"]` (accepting `-ldl`), and `flags = ["-rdynamic", "-Wl,--as-needed", "-pthread"]`.
- Remaining gap after PR `#918`: no verified/hardened optional `dlopen`/`dlsym` fixture or contract, no absent-driver / missing-symbol / wrong-arch / deterministic-close negative controls, no explicit macOS (`libSystem` built-in `dlopen` without `-ldl`) policy, and no fail-closed refusal when `-ldl` / dynamic loading is combined with static musl linking ([`hosted-linux-static-musl.md`](/quest/m21/hosted-linux-static-musl.md)).

Implementation steps once `Required` lands:

1. **Harden `[foreign.hosted]` dynamic-seam manifest & link policy:**
   - Verify `[foreign.hosted]` accepts `-ldl` cleanly on Linux (including glibc `<= 2.33` where `libdl.so.2` is separate from `libc.so.6`, coordinating with [`hosted-linux-glibc-floor.md`](/quest/m21/hosted-linux-glibc-floor.md)), hashes library/flag declarations into the hosted build cache key, and enforces an explicit macOS policy (either omitting `-ldl` automatically or documenting/validating Darwin `libSystem` `dlopen` without requiring `-ldl`, failing closed on unknown link flags).
   - Enforce fail-closed mutual exclusion when `-ldl` or any foreign object referencing `dlopen`/`dlsym`/`dlclose`/`dlerror` (detected mechanically via bundled `llvm-nm` from [`mir2llvm/src/tools.rs#L23-L30`](/mir2llvm/src/tools.rs#L23-L30), since glibc `>= 2.34` needs no `-ldl` and musl's static `libc.a` defines a failing `dlopen` stub that would otherwise link silently!) is combined with static musl linking (`--static` / `hosted-libc = "musl"` in [`hosted-linux-static-musl.md`](/quest/m21/hosted-linux-static-musl.md)).
   - Confirm verdict/status output always reports `Claim::Conditional` naming the exact `dlopen` shim's `imports.axioms` file — never unconditional `Proved`.

2. **Add end-to-end capability-gated `dlopen`/`dlsym` fixture and negative controls:**
   - Add a hosted test fixture with a small `[foreign.hosted]` C seam using `dlopen(RTLD_NOW | RTLD_LOCAL)` / `dlsym` / `dlclose` and an explicit `imports.axioms` file, testing all five lifecycle paths on `x86_64-linux` and `aarch64-linux` (and macOS per the settled policy):
     1. **Present plugin:** loads a test `.so`/`.dylib`, resolves a versioned symbol, executes a bounded call, and closes deterministically.
     2. **Absent driver:** missing library path returns a bounded structured "unavailable" error (zero crash, zero abort, zero leaked handle).
     3. **Missing symbol:** valid library missing the required symbol returns a bounded error and closes the handle cleanly.
     4. **Wrong architecture / corrupt image:** attempting to `dlopen` an incompatible-arch or truncated ELF/Mach-O returns a bounded error without crashing.
     5. **Deterministic close / repeated probe:** open → call → close → re-open cycles pass under ASan/UBSan without leaking descriptors or leaving dangling pointers.
   - Document the capability-gated `[foreign.hosted]` `dlopen` seam pattern (including `Claim::Conditional` vs **tested-only** boundary and glibc `<= 2.33` `-ldl` guidance) in [`mir2llvm/tests/hosted/README.md`](/mir2llvm/tests/hosted/README.md).

3. **Verification (proven vs tested):**
   - **Proven (64-bit Rattle MIR, conditional):** the fixture's Rattle MIR proves conditionally on its declared `imports.axioms` (`Claim::Conditional`).
   - **Tested only:** the `[foreign.hosted]` C `dlopen`/`dlsym` shim, dynamic plugin loading/unloading, absent-driver/missing-symbol/wrong-arch negative controls, static-musl refusal negative controls (both with `-ldl` and with a foreign object calling `dlopen` without `-ldl`, caught via `llvm-nm`), and `just fix` + `nix develop --command quest gate just ci` across `x86_64-linux` and `aarch64-linux` (plus macOS policy test).

## Required

- [Support declared [foreign] linking and conditional axioms in hosted mir2llvm builds](/quest/m21/hosted-llvm-foreign-linking.md) - introduces `[foreign.hosted]` C sources, `libraries`, `flags`, and `imports.axioms`

## Closes

- [Support runtime dlopen/dlsym optional shared-library seams in hosted mir2llvm binaries (driverless GPU/CUDA/TensorRT)](https://github.com/kixel-ai/snek/issues/959)

## Related

- [Add explicit static musl Linux linking for hosted mir2llvm executables](/quest/m21/hosted-linux-static-musl.md) - mutually exclusive fail-closed with `-ldl`/`dlopen`
- [Add explicit minimum-glibc ABI floor for dynamic hosted Linux mir2llvm executables](/quest/m21/hosted-linux-glibc-floor.md) - pairs with `dlopen` seams for portable Linux release executables targeting glibc `<= 2.33`

## Hosts

- linux
- macos - verifies explicit macOS `dlopen` policy in `[foreign.hosted]`
- x86_64
- aarch64
