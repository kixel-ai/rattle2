# [S] Fix hosted.c pre-check SIGILL hazards and ARM64 runner cache key

## Goal

Close the pre-startup CPU-feature SIGILL hazards from [PR #916](https://github.com/kixel-ai/snek/pull/916) and the ARM64 runner cache/diagnostic gaps from [PR #913](https://github.com/kixel-ai/snek/pull/913):

1. **Prevent pre-check SIGILL in `hosted.c`:**
   - Mark `xgetbv` inline assembly `volatile` in [`mir2llvm/src/hosted.c:825`](/mir2llvm/src/hosted.c#L825) (`__asm__ volatile("xgetbv" ...)`) so optimizing compilers cannot hoist `xgetbv` above the `OSXSAVE` guard.
   - Pass explicit baseline CPU flags (`-march=x86-64` on x86-64, `-mcpu=generic` on ARM64) when compiling `hosted.c` in [`snek/src/hosted_llvm.rs:471-480`](/snek/src/hosted_llvm.rs#L471-L480) and [`mir2llvm/examples/hosted.rs:115-140`](/mir2llvm/examples/hosted.rs#L115-L140) (covering both the `--musl` and default glibc/macOS `clang` link paths), honoring `hosted.c`'s own baseline requirement even under Nix/distro compiler wrappers.
   - Replace `dprintf` with raw `write(STDERR_FILENO, ...)` in `require()` ([`mir2llvm/src/hosted.c:889`](/mir2llvm/src/hosted.c#L889)) to avoid stdio formatting on the pre-init abort path, and verify/document or reject pre-main CPU-feature constructors when linking custom `--allocator` objects.
2. **Fix ARM64 runner cache invalidation and verification-tier wording:**
   - Include host `hosted_llvm::Builder::versions()` (host `clang`/`opt`/`llc`/`llvm-link` versions on ARM64, host `cc` version on x86-64) in [`snek/src/runner/setup.rs:19-33`](/snek/src/runner/setup.rs#L19-L33) `key()` so LLVM upgrades invalidate cached `snek_runner` binaries.
   - Name the ARM64 binary `"hosted (unproved) runner"` (distinct from x86-64 `"native (verified) runner"`) in [`snek/src/runner/setup.rs:73`](/snek/src/runner/setup.rs#L73) and [`snek/src/toolchain.rs:58`](/snek/src/toolchain.rs#L58) so CLI diagnostics never conflate verified `x86-model` and tested `mir2llvm`.
   - Fix `toolchain::check_programs` on ARM64 ([`snek/src/toolchain.rs:55-60`](/snek/src/toolchain.rs#L55-L60)) to verify the actual LLVM/SDK tools `hosted_llvm` uses rather than `cc`.

Non-goals: removing baked `include_str!("../../rattle/snek_runner/process.c")` in `hosted_llvm.rs` (to be replaced by `[foreign.hosted]` in [`hosted-llvm-foreign-linking.md`](/quest/m21/hosted-llvm-foreign-linking.md) / [PR #918](https://github.com/kixel-ai/snek/pull/918); land this `m9` quest ahead of `#918` or rebase whichever touches `compile_c` second), or adding `rattle/snek_runner` to `mir2llvm-tv/coverage.toml`.

## Plan

Decided 2027-01-02 (Orchestrator, `/quest-plan` PR audit + `--role advice`):
- ✅ Keep hosted CPU-feature SIGILL hardening and ARM64 runner cache/tier hygiene in one focused `[S]` `m9` quest while leaving the `process.c` `include_str!` removal to `#918` (rejected: bundling Miri and MIR-staleness fixes into the same PR).

Implementation steps:

1. **Harden `hosted.c` compilation and startup (`mir2llvm/src/hosted.c`, `snek/src/hosted_llvm.rs`, `mir2llvm/examples/hosted.rs`):**
   - Change `__asm__("xgetbv" ...)` to `__asm__ volatile("xgetbv" ...)` and switch `require()`'s diagnostic output from `dprintf` to raw `write(STDERR_FILENO, ...)`.
   - Add target-baseline flags (`-march=x86-64` for `x86_64`, `-mcpu=generic` for `aarch64`) when invoking `clang` on `hosted.c`, with a test verifying the flag is passed and that `hosted.c`'s compiled object contains no non-baseline instructions.
   - Check/document pre-main constructor interaction for custom `--allocator` objects (`hosted.rs` / `docs/mir2llvm.md`).
2. **Harden runner cache key and diagnostics (`snek/src/runner/setup.rs`, `snek/src/toolchain.rs`):**
   - Mix host LLVM/clang (ARM64) or `cc` (x86-64) tool version strings into `setup::key()`, with a unit test confirming a version change changes the runner key.
   - Update CLI error/status text to distinguish `"native (verified) runner"` on `x86_64-linux` from `"hosted (unproved) runner"` on ARM64 Linux/macOS, and make ARM64 `check_programs` validate the LLVM/SDK tools actually used by `hosted_llvm`.
3. **Verification (proven vs tested):**
   - **Proven (64-bit Rattle MIR):** unchanged.
   - **Tested only:** `cargo test -p mir2llvm -p snek`, hosted CPU feature tests on Linux x86-64 & ARM64 (and macOS ARM64), `just fix`, and `nix develop --command just ci`.

## Related

- [Support declared foreign linking and conditional axioms in hosted mir2llvm builds](/quest/m21/hosted-llvm-foreign-linking.md) - [PR #918](https://github.com/kixel-ai/snek/pull/918) also modifies `snek/src/hosted_llvm.rs` and replaces `process.c` `include_str!`
- [PR #603](https://github.com/kixel-ai/snek/pull/603) - also edits `mir2llvm/src/hosted.c`
- [PR #916](https://github.com/kixel-ai/snek/pull/916) - introduced the hosted CPU-feature startup check
- [PR #913](https://github.com/kixel-ai/snek/pull/913) - required `snek_runner` on all three proving hosts

## Hosts

- linux - verifies baseline `hosted.c` codegen, runner cache key, and `just ci` on x86-64 and ARM64
- macos - verifies ARM64 macOS `hosted.c` baseline flags and `check_programs` SDK check
- x86_64
- aarch64
