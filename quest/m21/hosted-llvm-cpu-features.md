# [S] Add explicit typed CPU/feature selection and fail-closed startup guards to hosted mir2llvm builds

## Goal

Let hosted `mir2llvm` executable builds (`snek` and `mir2llvm/examples/hosted.rs`) explicitly select typed ISA feature sets over the target baseline CPU (including x86-64 `+sha` / SHA-NI and ARM64 `+sha2` / ARMv8 SHA-2) via `mir2llvm::Machine::parse`, include those choices in the hosted cache key and plan config, emit a fail-closed startup CPU-feature guard in [`mir2llvm/src/hosted.c`](/mir2llvm/src/hosted.c) covering every enabled extension above baseline so binaries compiled for optional features print a clear diagnostic and exit non-zero instead of crashing with `SIGILL` on older CPUs, and measure before/after SHA-256 throughput on `x86_64` and `aarch64`.

Non-goals: linking declared `[foreign]` code in hosted executables (tracked separately in [`/quest/m21/hosted-llvm-foreign-linking.md`](/quest/m21/hosted-llvm-foreign-linking.md), which owns `## Closes` for `#869`), full runtime multi-versioning (`ifunc` / leaf-outlined dispatch, deferred until pulled), or adopting SHA-NI in Rattle's verified native x86-64 backend (declined in [`kixel-ai/rattle#212`](https://github.com/kixel-ai/rattle/issues/212)).

## Plan

Decided 2026-12-31 (orchestrator, `/quest-import` for [`#869`](https://github.com/kixel-ai/snek/issues/869)):
- ✅ Split `#869` into two independently landable quests so hosted CPU/feature selection lands immediately without waiting on `[foreign]` schema/verdict work; use explicit typed CPU/feature selection (`mir2llvm::Machine::parse`) + cache-key inclusion + a fail-closed startup CPU-feature guard in `mir2llvm/src/hosted.c` (printing a clear diagnostic and exiting non-zero rather than `SIGILL` on older CPUs), deferring full runtime multi-versioning (`ifunc`/leaf-outlined dispatch) until pulled (rejected: bundling CPU features and `[foreign]` linking into one `[L]` quest; unsafe unguarded global `-march`; full `ifunc` multi-versioning before consumer pull).

Verified baseline on `main`:
- [`mir2llvm/src/vector/sha256.rs#L106-L145`](/mir2llvm/src/vector/sha256.rs#L106-L145) already lowers `sha256_rounds` / `sha256_schedule` to x86 SHA-NI and ARMv8 SHA-2 intrinsics whenever `Options::has_sha256()` ([`mir2llvm/src/options.rs#L220-L222`](/mir2llvm/src/options.rs#L220-L222)) is true.
- [`mir2llvm/src/processor.rs#L170-L296`](/mir2llvm/src/processor.rs#L170-L296) already defines typed `X64Feature` (including `Sha`), `Arm64Feature` (including `Sha2`), `X64Cpu`, `Arm64Cpu`, and `Machine::parse(target, cpu, features)` (refusing unknown or cross-arch CPUs/features fail-closed).
- [`snek/src/hosted_llvm.rs#L342-L360`](/snek/src/hosted_llvm.rs#L342-L360), [`#L403`](/snek/src/hosted_llvm.rs#L403), and [`#L468-L497`](/snek/src/hosted_llvm.rs#L468-L497) hardcode `NativeOptions::new(self.target)` (baseline CPU, `has_sha256() == false`), so hosted `snek` executables never reach hardware SHA-256 or other typed features.
- [`mir2llvm/examples/hosted.rs#L43`](/mir2llvm/examples/hosted.rs#L43) accepts `--cpu` via `Machine::parse(options.target(), word, "")`, but does not accept `--features` or emit a runtime CPU-feature guard.
- [`mir2llvm/src/hosted.c#L722`](/mir2llvm/src/hosted.c#L722) defines the hosted C entrypoint `int main(int argc, char **argv, char **envp)` before calling into the compiled Rattle `main`.

Implementation steps:

1. **Expose typed feature selection over baseline CPU in `snek` and `mir2llvm/examples/hosted.rs` (zero unmodeled extensions):**
   - **Prevent unmodeled-CPU `SIGILL` by construction:** `mir2llvm/src/processor.rs#L250-L271` emits LLVM's `target-cpu` for named CPUs (`x86-64-v4`, `neoverse-n1`, etc.), which enables ISA extensions not modeled in `X64Feature`/`Arm64Feature` (such as AVX-512 on `x86-64-v4` or LSE atomics on `neoverse-n1`) that `Features::text` does not disable and `hosted.c` would not probe. For guarded hosted builds, emit `target-cpu = ""` (`Baseline`) plus explicit typed `Features<X64Feature>` / `Features<Arm64Feature>` only — refusing any named CPU whose LLVM `target-cpu` enables extensions outside the modeled+probed enum (or expanding named profiles strictly to `Baseline` + their modeled typed feature bits, never passing unprobed `target-cpu` extensions to LLVM).
   - Thread the validated `mir2llvm::Machine` / typed feature set (parsed fail-closed via `Machine::parse`, refusing unknown/cross-arch names and unprobed CPUs) into `snek/src/hosted_llvm.rs` (`hosted_plan_config()` at [`#L468-L497`](/snek/src/hosted_llvm.rs#L468-L497), `Builder::build_with()` at [`#L314-L408`](/snek/src/hosted_llvm.rs#L314-L408), replacing `NativeOptions::new(self.target)` at [`#L403`](/snek/src/hosted_llvm.rs#L403)) and add explicit `--features` alongside `--cpu` in [`mir2llvm/examples/hosted.rs#L43`](/mir2llvm/examples/hosted.rs#L43).
   - Include the resolved canonical CPU/feature representation in both `hosted_plan_config()` (step keys) and `Builder::build_with()`'s content-addressed cache key ([`snek/src/hosted_llvm.rs#L342-L360`](/snek/src/hosted_llvm.rs#L342-L360)), bumping the cache-key version tag so baseline and feature-enabled artifacts never collide.
   - Keep default hosted builds on the portable baseline CPU unless the caller explicitly opts in.

2. **Add fail-closed startup CPU-feature guard in `mir2llvm/src/hosted.c`:**
   - Compile `hosted.c` at the target's baseline ISA (never passing `-march`/`-mcpu` that requires optional extensions to `hosted.c` itself) so startup checks always execute safely without triggering `SIGILL`.
   - Pass the exact required feature mask from `mir2llvm` into the hosted startup path (before calling the compiled Rattle entry function in `main()` at [`mir2llvm/src/hosted.c#L722`](/mir2llvm/src/hosted.c#L722)).
   - Probe every required feature above baseline:
     - **x86-64:** `CPUID` (+ `XGETBV` for AVX/AVX2/FMA OS-enabled XCR0 state) checking every required `X64Feature` bit (`sse3`, `ssse3`, `sse4.1`, `sse4.2`, `popcnt`, `lzcnt`, `movbe`, `bmi`, `bmi2`, `pclmul`, `aes`, `sha`, `avx`, `f16c`, `fma`, `avx2`).
     - **ARM64:** `getauxval(AT_HWCAP)` on Linux and `sysctlbyname("hw.optional.arm.FEAT_AES" / "FEAT_SHA256", ...)` on macOS for `Arm64Feature` (`aes`, `sha2`).
   - If any required feature is missing, write a clear diagnostic to `stderr` naming the missing feature(s) and exit with a non-zero status code (never `SIGILL` and never silently falling back).

3. **Tests, negative controls, and SHA-256 measurements (proven vs tested):**
   - **Proven (64-bit Rattle MIR):** unchanged; `mir2llvm` hosted lowering, CPU feature selection, and `hosted.c` startup guards are **tested only**.
   - **Unit & cache-key tests:** invalid CPU/feature names and unmodeled named CPUs fail closed; distinct feature selections produce distinct cache keys and plan configs.
   - **Differential parity:** run a SHA-256 hosted executable built with `+sha` (x86-64) and `+sha2` (ARM64) and verify bit-exact agreement against the baseline hosted build and Rattle's MIR interpreter.
   - **Negative control (missing CPU features):** verify the binary built with required features prints the diagnostic and exits non-zero (not `SIGILL`) when required features are absent (via QEMU `-cpu qemu64` on x86-64 and deterministic probe/mask unit tests on Linux `x86_64`, Linux `aarch64`, and macOS `aarch64`).
   - **Throughput measurement:** measure before/after SHA-256 throughput (baseline vs `+sha` / `+sha2`) on pinned `x86_64` and `aarch64` hosts (reporting medians, host CPU, and `objdump` evidence of emitted `sha256rnds2` / `sha256h` instructions), and run `just ci`.

## Related

- [Let hosted mir2llvm executables use CPU features (SHA-NI, ARMv8 SHA-2) and link [foreign] code](https://github.com/kixel-ai/snek/issues/869) - parent issue (`## Closes` owned by `hosted-llvm-foreign-linking.md`)
- [Support declared [foreign] linking and conditional axioms in hosted mir2llvm builds](/quest/m21/hosted-llvm-foreign-linking.md) - sibling quest closing `#869`
- [Complete SHA-256 backend acceleration after fork pin](/quest/m21/adopt-wave1-fork-stdlib.md) - `snek_runner` SHA-256 adoption quest

## Hosts

- linux
- x86_64 - differential tests, QEMU `-cpu qemu64` negative control, SHA-NI throughput benchmark, and `just ci`
- aarch64 - ARMv8 SHA-2 differential tests, negative control, throughput benchmark, and `just ci`
- macos - tests the Darwin ARM64 `sysctlbyname` CPU-feature probe and its negative control on Apple Silicon (where `mir2llvm` is the default hosted backend)
