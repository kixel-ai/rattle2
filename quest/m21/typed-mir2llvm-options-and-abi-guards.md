# [M] Typed mir2llvm options, ModuleMeta verification, and 128-bit/hosted ABI guards

## Goal

Make silent miscompilation, silent ASan bypass, `SIGILL` from stringly-typed CPU features, unproved host-libcall leakage, and hosted syscall prototype drift unrepresentable or fail-closed in [`mir2llvm`](/mir2llvm):

1. **Seal `ProvenProgram`, split `NativeTarget` vs `Wasm32`, and replace stringly-typed `cpu`/`features` + broken `has_ssse3()` denylist:** require a proof witness (or explicit `UnprovedProgram::assume_proven_for_testing`) for `Facts::ALL`, make 64-bit-only options unrepresentable on `Wasm32`, and replace raw `cpu: String`/`features: String` + the open-world `WITHOUT_SSSE3` denylist (`mir2llvm/src/target.rs:84-98`) with per-architecture typed CPU profiles & feature bitflags driving LLVM IR attributes, intrinsic selection, and `wasm-opt` from one source of truth.
2. **Embed `ModuleMeta` inside `Module` to stop silent ASan bypass and target/image mismatch:** record `{ target, cpu, features, is_sanitized, has_debug, image, facts }` inside `Module` and fail closed in `Library::build`, `units::objects*`, and `hosted::objects*` on any mismatch with build `Options`, calling `options.check()` and checking `level <= 3`.
3. **Fail closed on unsupported 64-bit 128-bit libcalls:** refuse 64-bit `f32`/`f64 -> i128`/`u128` casts (`__fix*fti`) and `i128` overflowing/saturating `mul` (`__muloti4`) in [`mir2llvm/src/code.rs`](/mir2llvm/src/code.rs) where there is no corresponding native wrapper, to avoid silently pulling unproved host `libgcc`/`compiler-rt` or failing late at link time.
4. **Eliminate symbol collisions, `whole::thinlto` bugs, and `hosted.rs` <-> `hosted.c` prototype drift:** check unified symbol uniqueness across `exports`/`binding.exports`/`foreign`/`mir2llvm_*`, prefix `units.rs` hidden symbols per program, fix `whole::thinlto` `px` prevailing-symbol emission & response-file quoting, split `Options.no_builtins`'s wasm32 runtime inlining behavior onto an explicitly named option in [`mir2llvm/src/emit.rs`](/mir2llvm/src/emit.rs), and generate `hosted.h` from `hosted.rs::CALLS` compiled into `hosted.c` under `-Werror`.

Non-goals: implementing and proving `__fix*fti` or adding a native `__muloti4` wrapper (the [proven helper](/rattle/mir2llvm_wide) already has a wasm32 wrapper), fixing C/JNI `entering.rs`/`crossing.rs` entry validation (owned by [`harden-c-and-jni-boundary-validation.md`](/quest/m13/harden-c-and-jni-boundary-validation.md)), or replacing `mir2llvm`'s IR emitter with a typed AST (spiked in [`spike-typed-mir2llvm-ir.md`](/quest/m21/spike-typed-mir2llvm-ir.md)).

## Plan

Decided 2026-12-29 (maintainer, `/quest-plan` 24h PR audit, refined in PR `#701` review):
- ✅ Keep the Apple/Windows `llvm-lto2` ThinLTO branch ([`mir2llvm/src/whole.rs`](/mir2llvm/src/whole.rs)) because [`rattle/bootstrap-arm64.sh`](/rattle/bootstrap-arm64.sh) and [`rattle/bootstrap-arm64-tools.sh`](/rattle/bootstrap-arm64-tools.sh) build the 64-CGU Darwin compiler and tools through [`mir2llvm/examples/hosted.rs`](/mir2llvm/examples/hosted.rs) (`Lto::Thin`), and fix its duplicate `,px` prevailing-symbol and response-file quoting bugs here (rejected: reverting `supports_thinlto()` to ELF-only and moving Darwin 64-CGU compiler builds to `Lto::None`).

Decided 2026-12-28 (maintainer, `/quest-plan`, PR `#659`):
- ✅ Replace `cpu: String` / `features: String` and `WITHOUT_SSSE3` denylist with explicit typed per-architecture CPU profiles and feature enums (`X64Cpu`/`X64Features`, `Arm64Cpu`/`Arm64Features`, `Wasm32Features`) with CLI parsers at the boundary (`snek c` / `snek js` / `mir2llvm/examples/*`), so cross-arch strings (`LinuxArm64` + `"x86-64-v3"`) and unknown CPUs defaulting to SSSE3 (`"prescott"` -> `SIGILL`) become impossible (rejected: expanding `WITHOUT_SSSE3` with more CPU names).
- ✅ Refuse 64-bit `f32`/`f64 -> i128`/`u128` and `i128` overflowing/saturating `mul` fail-closed in `code.rs` now (plus add a CI link test against empty stubs verifying zero unresolved `compiler-rt`/`libgcc` symbols) rather than silently linking unproved host `libgcc`/`compiler-rt` (rejected: leaving host `libgcc` fallback silent).
- ✅ Generate `hosted.h` from `hosted.rs::CALLS` (via build/test check or `include!`) and `#include` it in `hosted.c` under `-Werror` so syscall table drift fails at C compile time; leave replacing `snek/src/hosted_llvm.rs`'s 6 hardcoded compiler item hashes (`PR #636` class) and `mir2llvm/src/body.rs:1098`'s magic `"#7d1"` static path to a follow-up once `rattle/mirtext` (and `kixel-ai/rattle` if `verdict --mir` omits them) exports named hosted `extern "C"` symbols and runtime hooks (rejected: keeping parallel unverified `CALLS` and `hosted.c` tables).

Implementation steps:

1. **Typed targets, CPU profiles, features, and `ProvenProgram` witness ([`mir2llvm/src/target.rs`](/mir2llvm/src/target.rs), [`mir2llvm/src/lib.rs`](/mir2llvm/src/lib.rs), [`mir2llvm/src/vector.rs`](/mir2llvm/src/vector.rs), [`mir2llvm/src/web/package.rs`](/mir2llvm/src/web/package.rs)):**
   - Split `Target` into `NativeTarget` (64-bit targets) vs `Wasm32` (or make `Options` an enum `NativeOptions` / `WasmOptions`) so `Facts`, `is_checked`, `is_sanitized`, `has_debug`, and `Lto::Thin` are statically unrepresentable on `wasm32`, `is_small` is wasm32-only, and wasm32 runtime helpers' deliberate `alwaysinline`-under-`is_small` behavior ([`mir2llvm/src/emit.rs`](/mir2llvm/src/emit.rs), PR [#688](https://github.com/kixel-ai/snek/pull/688)) moves from overloading `no_builtins` onto its own explicitly named option (preserving the `-Oz` inlining for `mir2llvm_wasm_rt` and `mir2llvm_wide`).
   - Replace `cpu: String` and `features: String` with typed per-arch CPU + feature sets; derive `llvm_features()`, `has_ssse3()`, `has_bmi2()`, `has_sha256()`, ARM64 `+crypto` -> `+aes,+sha2`, and `wasm-opt`'s `--enable-simd` (fixing `web/package.rs:176-179` ignoring trailing `-simd128`!) from that single typed representation.
   - Gate `Facts::ALL` (and non-empty `Facts`) behind a `ProvenProgram` witness type (constructible from `VerifiedPackage` or via an explicit test-only `UnprovedProgram::assume_proven_for_testing` constructor).

2. **Embed `ModuleMeta` and validate every build/link boundary ([`mir2llvm/src/lib.rs`](/mir2llvm/src/lib.rs), [`mir2llvm/src/library.rs`](/mir2llvm/src/library.rs), [`mir2llvm/src/units.rs`](/mir2llvm/src/units.rs), [`mir2llvm/src/hosted.rs`](/mir2llvm/src/hosted.rs), [`mir2llvm/src/whole.rs`](/mir2llvm/src/whole.rs)):**
   - Store private `ModuleMeta { target, cpu, features, is_sanitized, has_debug, image, facts }` inside `Module` (and `Units`).
   - Verify exact `ModuleMeta` agreement with build `Options` in `Library::build`, `units::objects*`, and `hosted::objects*` (preventing `is_sanitized: false` IR from passing through `opt -passes=asan` silently with 0 sanitized Rattle functions, and preventing cross-target/hosted-vs-library linking!), and enforce `options.check()` + `level <= 3` on every path.
   - Check unified symbol uniqueness in `lib.rs::check` across `request.exports`, `request.binding.exports`, `foreign`, `main`, and reserved `mir2llvm_*` prefixes.
   - Prefix `units.rs` `hidden` symbols (`@f0.*`, `@s0.*`, `@table.0`, `@dyn0`) with a per-program hash so linking two separately compiled `translate_units` builds never collides.
   - Fix `whole::thinlto` (`whole.rs:120-144`): track defined symbols across bitcode units so only the first definition receives `px` (subsequent duplicates get `x`), and quote response-file paths for spaces/commas.

3. **Fail closed on unsupported 64-bit 128-bit libcalls and generate `hosted.h` ([`mir2llvm/src/code.rs`](/mir2llvm/src/code.rs), [`mir2llvm/src/hosted.rs`](/mir2llvm/src/hosted.rs), [`mir2llvm/src/hosted.c`](/mir2llvm/src/hosted.c)):**
   - In `code.rs:945-966` and `code.rs:431-443`, fail closed on 64-bit `f32`/`f64 -> i128`/`u128` casts (`__fix*fti`) and `i128` overflowing/saturating `mul` (`__muloti4`) on targets without a matching wrapper. LLVM 23 inlines the integer operation on x64 and ARM64. Only wasm32 links the `__muloti4` wrapper today.
   - Generate `mir2llvm/src/hosted.h` from `hosted.rs::CALLS` (asserting freshness in a unit test) and `#include "hosted.h"` in `hosted.c` compiled with `-Werror` so arity/type drift between Rust and C fails compilation.

4. **Verification (proven vs validated vs tested):**
   - **Proven:** Rattle's 64-bit MIR proofs are unchanged.
   - **Validated / Tested only:** Add unit/integration tests in `mir2llvm/tests/` covering: (a) rejecting unknown/cross-arch CPU/feature strings and `cpu = "prescott"` never emitting `pshuf.b`, (b) `Library::build` / `units::objects` failing closed when `ModuleMeta.is_sanitized` or `target` disagrees with build `Options` or `level > 3`, (c) `code.rs` refusing 64-bit float->128-bit and `i128` overflowing/saturating mul, plus a link check ensuring zero unresolved `compiler-rt`/`libgcc` symbols, (d) cross-namespace export collision refused, (e) `whole::thinlto` handling duplicate weak definitions and space/comma paths, and (f) `hosted.h` matching `hosted.rs::CALLS` and compiling cleanly with `-Werror`. Run `just ci`.

## Related

- [Harden mir2llvm C and JNI boundary validation under Facts::ALL](/quest/m13/harden-c-and-jni-boundary-validation.md) - sibling `mir2llvm` crossing/JNI soundness quest
- [Spike pure-Rust typed mir2llvm-ir AST shared with mir2llvm-tv and precompiled runtime.bc](/quest/m21/spike-typed-mir2llvm-ir.md) - sibling `mir2llvm` IR architecture spike

## Hosts

- linux - runs `mir2llvm` tests, ThinLTO/hosted C builds, and `just ci`
