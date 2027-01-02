# [M] Decode and lower Crossing ExternAbi tags (C, System, Win64) across mirtext, rattle-ir, mir2llvm, and mir2llvm-tv

## Goal

Decode upstream `Crossing` `ExternAbi` tags (`C`, `System`, `Win64`) from [`kixel-ai/rattle#240`](https://github.com/kixel-ai/rattle/issues/240) and [`kixel-ai/rattle#241`](https://github.com/kixel-ai/rattle/issues/241) fail-closed through one single source of truth ([`rattle/mirtext`](/rattle/mirtext) -> [`rattle-ir`](/rattle-ir) -> [`rattle-lower`](/rattle-lower)), lower target-exact LLVM calling conventions in [`mir2llvm`](/mir2llvm) and [`mir2llvm-tv`](/mir2llvm-tv) (`ExternAbi::C` -> `ccc`, `ExternAbi::System` -> Win64 on `WindowsX64` and `ccc` on Linux/macOS/ARM64, `ExternAbi::Win64` -> `win64cc` on x86-64 targets while failing closed on non-x86-64 targets and unknown tags), and fail closed by name in [`mir2rs`](/mir2rs), [`snek-ffi`](/snek-ffi), and [`snek-semver`](/snek-semver) until pulled.

Non-goals: lowering `#[repr(C)] union` types (tracked in sibling [`lower-repr-c-unions.md`](/quest/m21/lower-repr-c-unions.md)), lowering `extern "C"` / `extern "system"` / `extern "win64"` function-pointer callbacks and indirect C calls (`c_function_pointer` / `indirect_c`, whose base lowering is owned by [`c-abi-plugin-exports-and-callbacks.md`](/quest/m21/c-abi-plugin-exports-and-callbacks.md)), implementing the Windows hosted syscall runtime (`hosted_win.c`, tracked in [`hosted-windows-x64-runtime.md`](/quest/m24/hosted-windows-x64-runtime.md)), silently mapping `ExternAbi::System` to host-default `ccc` without checking the target triple, or allowing `ExternAbi::Win64` on non-x86-64 targets (`aarch64`, `wasm32`).

## Plan

Decided 2027-01-02 (Orchestrator, `/quest-import` for [`#1009`](https://github.com/kixel-ai/snek/issues/1009)):
- ✅ Split [`#1009`](https://github.com/kixel-ai/snek/issues/1009) so `ExternAbi` lowering lives in its own `[M]` `m21` quest sequenced behind [`hosted-llvm-foreign-linking.md`](/quest/m21/hosted-llvm-foreign-linking.md) and waiting on both `kixel-ai/rattle#240` and `#241` (`mir-extern-system-abi`), keeping `#1009` in `## Related` on both split quests so neither slice auto-closes `#1009` early, and refusing `ExternAbi::Win64` fail-closed on non-x86-64 targets and unknown ABI tags (rejected: blocking `#[repr(C)] union` lowering on Windows `#241`; lowering `extern "system"` to `ccc` unconditionally without target-triple selection).

Verified baseline on `main`:
- [`snek.toml:16-17`](/snek.toml#L16-L17) pins `kixel-ai/rattle` at `02de178b9799f273b1f11f84d6f565fd8d326263`, before `kixel-ai/rattle#240` and `#241` (`mir-extern-system-abi`) land.
- [`rattle/mirtext/src/print.rt:584,623`](/rattle/mirtext/src/print.rt#L584) and [`rattle-ir/src/pkg/wire.rs:190,211`](/rattle-ir/src/pkg/wire.rs#L190) carry no `ExternAbi` tag on foreign declarations, `CFunctionPointer`, or `IndirectC` (note: [`rattle-ir/src/pkg/decode.rs:360,396`](/rattle-ir/src/pkg/decode.rs#L360) currently refuses `indirect_c` and `c_function_pointer` until [`c-abi-plugin-exports-and-callbacks.md`](/quest/m21/c-abi-plugin-exports-and-callbacks.md) lowers them). Per [`rattle-ir/src/pkg.rs:14-15`](/rattle-ir/src/pkg.rs#L14-L15), adding `ExternAbi` to `program` wire items requires bumping `SCHEMA_VERSION` and updating [`snek-semver/src/baseline.rs:28`](/snek-semver/src/baseline.rs#L28) so v4 (and any prior schema) still reads as `Baseline::Historical` rather than being skipped as `OlderSchema` by [`snek-release/src/rattle.rs:138-143`](/snek-release/src/rattle.rs#L138-L143).
- [`mir2llvm/src/emit.rs:272-289`](/mir2llvm/src/emit.rs#L272-L289) (`declare_import`) and [`mir2llvm/src/crossing.rs:1354,1631`](/mir2llvm/src/crossing.rs#L1354) emit LLVM `declare` / `define` / `call` with implicit default calling convention (`ccc`), with no `ExternAbi` parameter, no `win64cc` selection, and no ABI-mismatch check when the same foreign symbol is declared twice with different ABIs.
- [`mir2llvm/src/abi.rs:65-80`](/mir2llvm/src/abi.rs#L65-L80) maps `NativeTarget` to `Rules::{SystemV, WindowsX64, Arm}` solely from target triple; on `NativeTarget::WindowsX64`, LLVM's default `ccc` already uses the Win64 convention, whereas on non-Windows x86-64 targets (`LinuxX64`, `MacX64`, `AndroidX64`), `ExternAbi::Win64` requires explicit `win64cc` plus `Rules::WindowsX64` aggregate/parameter lowering!
- [`mir2llvm-tv/src/llvm.rs:1238,1597,1711`](/mir2llvm-tv/src/llvm.rs#L1238) and [`mir2llvm-tv/src/llvm/units.rs:119,241`](/mir2llvm-tv/src/llvm/units.rs#L119) currently parse only `fastcc` vs implicit `ccc`, with no `win64cc` or explicit `ccc` calling-convention validation.
- Note `m24` self-hosting coordination: if [`rattle-ir-and-fixtures.md`](/quest/m24/rattle-ir-and-fixtures.md), [`rattle-mir2llvm-core.md`](/quest/m24/rattle-mir2llvm-core.md), or [`rattle-mir2llvm-tv.md`](/quest/m24/rattle-mir2llvm-tv.md) have landed before `#240`/`#241` clear, apply this contract to the native Rattle crates (or both while dual).

Implementation steps once `Required` and `Waiting` clear (bumping `[rattle].commit`, rebuilding per-arch `stdlib` bundles, and refreshing `rattle/mirtext` if not already past the merged commits):

1. **Thread `ExternAbi` fail-closed through `rattle/mirtext`, `rattle-ir`, `rattle-lower`, and `snek-semver`:**
   - Emit and decode the exact upstream `Crossing` `ExternAbi` tag (`C`, `System`, `Win64`) in [`rattle/mirtext`](/rattle/mirtext), [`rattle-ir/src/pkg/wire.rs`](/rattle-ir/src/pkg/wire.rs), [`rattle-ir/src/pkg/decode.rs`](/rattle-ir/src/pkg/decode.rs), `rattle-ir/src/pkg/text.rs`, and [`rattle-ir/src/syntax.rs`](/rattle-ir/src/syntax.rs), failing closed on any unknown `ExternAbi` tag or missing/corrupt wire byte.
   - Bump `rattle_ir::pkg::SCHEMA_VERSION` ([`rattle-ir/src/pkg.rs:14-15`](/rattle-ir/src/pkg.rs#L14-L15)) and extend [`snek-semver/src/baseline.rs`](/snek-semver/src/baseline.rs#L26-L37) (`Baseline::read`, `Baseline::note`, and `historical()`) so schema v4 (and any prior schema below the new `SCHEMA_VERSION`) loads as `Baseline::Historical` instead of falling through to `Baseline::OlderSchema` in [`snek-release/src/rattle.rs:138-143`](/snek-release/src/rattle.rs#L138-L143) — gating the v1–v3 `private_owns` / `equality` blanking ([`snek-semver/src/baseline.rs:68-77`](/snek-semver/src/baseline.rs#L68-L77)) and pre-equality note strictly to `version <= 3` so v4 preserves its own fields, with a unit test confirming a v4 baseline still reports a dropped `PartialEq`.
   - Propagate `ExternAbi` through [`rattle-lower`](/rattle-lower) into direct foreign import/export signatures while making [`mir2rs`](/mir2rs), [`snek-ffi`](/snek-ffi), and [`snek-semver`](/snek-semver) refuse non-`C` `ExternAbi` (`System`/`Win64`) fail-closed by exact symbol/ABI name until pulled.
2. **Lower target-exact calling conventions and ABI rules in [`mir2llvm`](/mir2llvm):**
   - Resolve `(Target, ExternAbi)` in one helper shared across [`mir2llvm/src/abi.rs`](/mir2llvm/src/abi.rs), [`mir2llvm/src/crossing.rs`](/mir2llvm/src/crossing.rs), and [`mir2llvm/src/emit.rs`](/mir2llvm/src/emit.rs):
     - `ExternAbi::C` -> `ccc` with the target's native C `Rules` (`SystemV`, `WindowsX64`, or `Arm`; fail closed on `wasm32`).
     - `ExternAbi::System` -> Win64 (`Rules::WindowsX64`, `ccc`/`win64cc`) on `NativeTarget::WindowsX64`, and `ccc` with native C `Rules` on Linux/macOS/ARM64 (never assuming host == target; always keyed on the compiled `Target`).
     - `ExternAbi::Win64` -> explicit `win64cc` + `Rules::WindowsX64` on x86-64 targets (`LinuxX64`, `MacX64`, `AndroidX64`, `WindowsX64`), and **fail closed** by name on non-x86-64 targets (`LinuxArm64`, `MacArm64`, `IosArm64`, `AndroidArm64`, `WindowsArm64`, `wasm32`).
   - Emit the exact resolved calling convention consistently on direct foreign `declare`, `define`, and `call` sites (and on indirect C call sites only if [`c-abi-plugin-exports-and-callbacks.md`](/quest/m21/c-abi-plugin-exports-and-callbacks.md) has already landed; otherwise leave callback/indirect-call ABI tagging to that quest), and ensure `declare_import` ([`mir2llvm/src/emit.rs:272-289`](/mir2llvm/src/emit.rs#L272-L289)) rejects conflicting ABIs for the same foreign symbol.
3. **Validate calling conventions in [`mir2llvm-tv`](/mir2llvm-tv) and add negative controls:**
   - Extend [`mir2llvm-tv/src/llvm.rs`](/mir2llvm-tv/src/llvm.rs), [`mir2llvm-tv/src/llvm/units.rs`](/mir2llvm-tv/src/llvm/units.rs), and [`mir2llvm-tv/src/module/boundary/abi.rs`](/mir2llvm-tv/src/module/boundary/abi.rs) to parse and verify exact `ccc` vs `win64cc` calling conventions and matching Win64/SysV/Arm parameter lowering for every `ExternAbi` crossing.
   - Add planted-bug negative controls in `mir2llvm-tv` proving that swapping `win64cc` <-> `ccc` or mismatching `Rules::WindowsX64` vs `Rules::SystemV` on an `ExternAbi::Win64` / `ExternAbi::System` crossing is rejected.
   - Add unit/integration tests covering:
     - Unknown `ExternAbi` wire tag rejected fail-closed by `rattle-ir` decode.
     - `ExternAbi::Win64` rejected fail-closed on `LinuxArm64`, `MacArm64`, and `wasm32`.
     - Cross-compiled `WindowsX64` IR check verifying `ExternAbi::System` selects Win64 ABI rules even when compiled on a Linux host (proving target triple, not host OS, drives selection).
     - Live C-compiler oracle test on `x86_64-linux` calling a `__attribute__((ms_abi))` C function via `ExternAbi::Win64` (verifying register/shadow-space/callee-saved ABI parity) and `ExternAbi::System` on Linux/macOS/Windows.
4. **Verification (proven vs SMT-validated vs tested):**
   - **Proven (64-bit Rattle MIR):** upstream `kixel-ai/rattle#240`/`#241` fixtures and `rattle/mirtext` MIR proofs (`just mir --upload mirtext`).
   - **SMT-validated (`mir2llvm-tv`, pre-`opt` LLVM IR):** `ExternAbi` crossing IR validation + planted calling-convention-swap negative controls (`just tv`, `just tv-unit`).
   - **Tested only:** `x86_64-linux` `ms_abi` (`win64cc`) C oracle test, target-triple cross-compile IR tests (`WindowsX64`, `LinuxX64`, `MacArm64`, `LinuxArm64`), unknown-tag & non-x86-64 `Win64` refusal controls, `mir2rs`/`snek-ffi`/`snek-semver` refusal tests, `just fix`, and `nix develop --command just ci`.

## Required

- [Support declared [foreign] linking and conditional axioms in hosted mir2llvm builds](/quest/m21/hosted-llvm-foreign-linking.md) - establishes the manifest-driven hosted `[foreign.hosted]` import/linking path that consumes `ExternAbi` crossings

## Waiting

- kixel-ai/rattle: [`#240`](https://github.com/kixel-ai/rattle/issues/240) and [`#241`](https://github.com/kixel-ai/rattle/issues/241) (`mir-extern-system-abi`) land on `kixel-ai/rattle` `main`. Check `gh issue view 240 241 --repo kixel-ai/rattle --json state`.

## Related

- [mir2llvm: lower proved #[repr(C)] union TypeDefinitions and Crossing ExternAbi tags ("system"/"win64")](https://github.com/kixel-ai/snek/issues/1009) - parent issue (kept in `Related` on both split quests so neither slice auto-closes `#1009` prematurely)
- [Decode and lower proved #[repr(C)] unions across mirtext, rattle-ir, rattle-lower, mir2llvm, and mir2llvm-tv](/quest/m21/lower-repr-c-unions.md) - sibling `#1009` quest lowering `#[repr(C)] union`
- [Lower C-ABI plugin descriptor exports and extern "C" callbacks in mir2llvm and snek c](/quest/m21/c-abi-plugin-exports-and-callbacks.md) - owns `c_function_pointer` / `indirect_c` lowering and indirect-call callback ABI tagging
- [Add Windows x86-64 hosted runtime to mir2llvm](/quest/m24/hosted-windows-x64-runtime.md) - `WindowsX64` hosted runtime consumer of `ExternAbi::System` / Win32 API crossings
- [Port rattle-ir and rattle-ir-fixtures to native Rattle](/quest/m24/rattle-ir-and-fixtures.md) - `m24` native Rattle port of `rattle-ir`
- [Port mir2llvm core IR lowering and native/wasm emission to native Rattle](/quest/m24/rattle-mir2llvm-core.md) - `m24` native Rattle port of `mir2llvm`
- [Port mir2llvm-tv SMT translation validator to native Rattle](/quest/m24/rattle-mir2llvm-tv.md) - `m24` native Rattle port of `mir2llvm-tv`

## Hosts

- linux - runs `mir2llvm-tv`, cross-target `WindowsX64`/`ARM64` IR & refusal tests, and `x86_64-linux` `ms_abi` (`win64cc`) C oracle tests
- x86_64 - executes `win64cc` (`ms_abi`) C-compiler oracle tests
- aarch64 - verifies `ExternAbi::System` (`ccc`) and `ExternAbi::Win64` fail-closed refusal on ARM64
