# [M] Lower C-ABI plugin descriptor exports and extern "C" callbacks in mir2llvm and snek c

## Goal

Lower [`kixel-ai/rattle#239`](https://github.com/kixel-ai/rattle/issues/239) and [`kixel-ai/rattle#240`](https://github.com/kixel-ai/rattle/issues/240) `extern "C"` function-pointer callbacks and explicit static C-ABI plugin descriptor symbols (such as GStreamer `GST_PLUGIN_DEFINE` / `gst_plugin_moq_get_desc`) in [`mir2llvm/src/library.rs`](/mir2llvm/src/library.rs) and `snek c` with strict symbol, struct-version, and ABI verification — enabling pure-Rattle host-registered C-ABI plugins (`cdylib`s like `gstmoq`) with zero `rustc`/`gstreamer-rs`, while keeping `Claim::Conditional` MIR proof claims strictly separate from **tested-only** C framework callbacks.

Non-goals: native Rattle async event-loop drivers inside `snek ffi` (Part 1 of [`#962`](https://github.com/kixel-ai/snek/issues/962), tracked separately in `m18` behind `moq-dev/moq#15067`), OS-hosted `[c]` library runtime splitting and non-Rust C/system-library linking (prerequisite in [`hosted-c-libraries-and-foreign-linking.md`](/quest/m21/hosted-c-libraries-and-foreign-linking.md)), supporting Rattle closures / `dyn` trait objects as raw C callbacks (only explicit `extern "C"` function pointers modeled by `rattle#239`/`#240`), or claiming Rattle MIR proofs cover C plugin frameworks like GStreamer.

## Plan

Verified baseline on `main`:
- [`mir2llvm/src/emit.rs#L141-L153`](/mir2llvm/src/emit.rs#L141-L153) (`check_callbacks`) refuses callback parameters across the C boundary, and `mir2llvm` has no lowering for `extern "C"` function pointers or static C-ABI descriptor data exports.
- [`mir2llvm/src/library.rs#L572-L586`](/mir2llvm/src/library.rs#L572-L586) (`check_names`) enforces an exact match against `[c.exports]` function symbols only, with no way to declare explicit static C-ABI plugin descriptor data symbols alongside verified exports.
- Upstream [`kixel-ai/rattle#239`](https://github.com/kixel-ai/rattle/issues/239) and [`kixel-ai/rattle#240`](https://github.com/kixel-ai/rattle/issues/240) are open and define the MIR representation for `extern "C"` function-pointer callbacks, C `union`/variadic/descriptor primitives, and static C-ABI plugin exports.

Implementation steps once `Required` and `Waiting` clear (bumping `[rattle].commit` and per-arch `stdlib` bundles if not already past the merged commits):

1. **Lower `rattle#239`/`#240` `extern "C"` function pointers and callbacks through `rattle-ir`, `rattle-lower`, `mir2llvm`, and `mir2llvm-tv`:**
   - Decode and lower the upstream `extern "C"` function-pointer type, `extern "C"` trampoline/wrapper emission (converting between C ABI calling convention and Rattle's internal `fastcc` cleanly without exposing `fastcc` to C callers), and indirect `extern "C"` call lowering. If [`lower-extern-system-and-win64-abi.md`](/quest/m21/lower-extern-system-and-win64-abi.md) has already landed, resolve callback `ExternAbi` through its shared `(Target, ExternAbi)` helper (or refuse non-`C` callbacks fail-closed by name).
   - Keep `check_callbacks` ([`mir2llvm/src/emit.rs#L141-L153`](/mir2llvm/src/emit.rs#L141-L153)) fail-closed on non-C closures (`dyn` trait objects) and unsupported callback signatures, refusing by exact type name.
   - Extend `mir2llvm-tv` where SMT validation applies to the lowered MIR ↔ pre-`opt` LLVM IR callback/trampoline boundaries (explicitly documenting C framework calls as external/tested-only).

2. **Add explicit static C-ABI plugin descriptor export support to `[c]` / `mir2llvm::library` / `snek c`:**
   - Extend the `[c]` manifest schema (strict fail-closed unknown-key refusal) so a plugin crate can declare explicit static C-ABI descriptor symbols (const/initialized data symbols and/or plugin-entry functions) with explicit expected ABI version/size metadata, feeding into `check_names` ([`mir2llvm/src/library.rs#L572-L586`](/mir2llvm/src/library.rs#L572-L586)) so `llvm-nm` readback still enforces an exact closed export set (no accidental leaked globals).
   - Enforce struct size/alignment/ABI-version checks at the C boundary (failing closed on descriptor layout or version mismatch) and require explicit `imports.axioms` for any C framework callbacks/imports so proof status always reports `Claim::Conditional` naming exact axioms.
   - Ensure `cdylib` lifecycle safety (`-z nodelete` where OS threads or host-registered callbacks exist, matching [`mir2llvm/src/library.rs#L497-L500`](/mir2llvm/src/library.rs#L497-L500)) so host plugin unload cannot invalidate registered C function pointers.

3. **Verification (proven vs SMT-validated vs tested):**
   - **Proven (64-bit Rattle MIR, conditional):** plugin crate MIR proves conditionally on declared `imports.axioms` (`Claim::Conditional`), strictly separate from C framework callback behavior.
   - **SMT-validated (`mir2llvm-tv`, pre-`opt` LLVM IR):** lowered callback-wrapper IR boundaries where modeled.
   - **Tested only:**
     - Build a pure-Rattle C-ABI plugin `cdylib` fixture (zero `rustc`) exporting a static versioned plugin descriptor struct containing `extern "C"` init/chain/state callbacks, `dlopen` it from a C host harness simulating a GStreamer-style plugin registry on `x86_64-linux` and `aarch64-linux` (plus macOS `.dylib` if supported), invoke every registered callback, and verify exact `llvm-nm` symbol set.
     - Add negative controls: non-C `dyn` closure passed to C refused; undeclared static symbol rejected by `check_names`; descriptor ABI/struct-size mismatch rejected fail-closed; missing `imports.axioms` rejected.
     - Pass `just fix` and `nix develop --command quest gate just ci`.

## Required

- [Support OS-hosted [c] / snek ffi libraries and non-Rust C/system-library linking](/quest/m21/hosted-c-libraries-and-foreign-linking.md) - provides non-Rust C/system-library linking and OS-hosted `[c]` library runtime required by C-ABI plugins

## Waiting

- kixel-ai/rattle: [`#239`](https://github.com/kixel-ai/rattle/issues/239) and [`#240`](https://github.com/kixel-ai/rattle/issues/240) (`extern "C"` function-pointer callbacks and static C-ABI plugin descriptor/union primitives) land on `kixel-ai/rattle` `main`. Check `gh issue view 239 240 --repo kixel-ai/rattle --json state`.

## Related

- [snek ffi: support native Rattle async event-loop drivers (retiring Rust tokio staticlib) and C-ABI plugin exports (e.g. GStreamer)](https://github.com/kixel-ai/snek/issues/962) - parent issue (Part 2 here; Part 1 native async `snek ffi` drivers tracked in `m18`)

## Hosts

- linux
- macos - verifies `.dylib` C-ABI plugin export and `dlopen` host harness if Darwin `[c]` plugins are enabled
- x86_64
- aarch64
