# [M] Port mir2llvm tool, ThinLTO, and hosted build driver to native Rattle

## Goal

Port the process, tool-bundle, linking, ThinLTO, foreign-driver, web-bundling, and hosted-executable build orchestration of [`mir2llvm`](/mir2llvm/src) (~4k prod LOC: `tools.rs`, `whole.rs`, `library.rs`, `system.rs`, `hosted.rs` object/link driver, plus embedded `runtime.c`, `hosted.c`, `hosted_win.c`, `wasm32.c`, `windows.c`, `android.c`, `web.mjs`, `mir2llvm_wide.rpkg.json`, and `mir2llvm_wasm_rt.rpkg.json`) into native Rattle (`rattle/mir2llvm`), verified end-to-end on `x86_64-linux`, `aarch64-linux`, and `aarch64-darwin` (and Windows once [`hosted-windows-x64-runtime.md`](/quest/m24/hosted-windows-x64-runtime.md) lands).

Non-goals: deleting Rust `mir2llvm` yet (kept until Wave 5 cutover) or replacing LLVM CLI subprocesses (`clang`, `opt`, `llc`, `lld`, `llvm-lto2`, `wasm-opt`) with `libLLVM` C++ FFI.

## Plan

Verified baseline on `main`:
- [`mir2llvm/src/tools.rs`](/mir2llvm/src/tools.rs) manages the 17 pinned LLVM 23 + Binaryen 133 tools (`BUNDLED`), `MIR2LLVM_CLANG`, timeouts (`run_within`), and `PATH` forwarding.
- `whole.rs`, `library.rs`, and `hosted.rs` drive parallel CGU compilation (`std::thread`), bitcode + ThinLTO (`llvm-lto2`), custom standalone allocators, `wasm-ld` + `wasm-opt`, and foreign C / Rust `staticlib` driver builds.

Implementation steps:

1. **Port tool & build orchestration (`rattle/mir2llvm`):**
   - Port `tools` (tool probing, bundle `PATH` pinning, bounded `Command::wait_timeout` subprocess execution using portable `std::process::Command` from [`hosted-syscall-parity-and-portable-command.md`](/quest/m24/hosted-syscall-parity-and-portable-command.md)), `whole` (full-module link & ThinLTO), `system` (host/SDK triple resolution using portable host identity), `library` (C/Rust staticlib/sharedlib builds + foreign drivers), `web` (`wasm-ld` + `wasm-opt` + `snek.index` custom section in `index.wasm` per [PR #926](https://github.com/kixel-ai/snek/pull/926)), and `hosted` (parallel CGU compilation + `hosted.c`/`hosted_win.c` compilation + linking).
   - Embed static runtime/JS assets (`runtime.c`, `hosted.c`, `hosted_win.c`, `wasm32.c`, `windows.c`, `android.c`, `web.mjs`, `mir2llvm_wide.rpkg.json`, `mir2llvm_wasm_rt.rpkg.json`) via `include_str!`/`include_bytes!` (using [`kixel-ai/rattle#238`](https://github.com/kixel-ai/rattle/issues/238) once available, or `include_bytes!` from PR `#30`).
   - **Port standalone LLVM/web/refusal/hosted test harnesses:** port `mir2llvm/tests/check.rs` (`just llvm`), `mir2llvm/tests/web.rs` (`just llvm-web` Node/Bun/Chromium suites), `mir2llvm/tests/translate.rs` (every negative-control refusal test), `mir2llvm/tests/units.rs` (unit-splitting checks and `what_a_shim_cannot_take` shim refusal tests), and `mir2llvm/tests/hosted/` translation tests into native-Rattle test binaries / language-neutral runners so deleting Rust `mir2llvm/` in Wave 5 loses zero LLVM, web, unit-splitting, or refusal test coverage.
   - Add `rattle/mir2llvm` MIR proofs (conditional on hosted `calls_with_children` external runtime axioms).
2. **End-to-end verification (proven vs tested):**
   - **Proven (64-bit Rattle MIR, conditional):** `rattle/mir2llvm` proves memory-safe and panic-free on 64-bit MIR via `rattle verdict --mir` conditional on external runtime/process axioms.
   - **Tested only:**
     - Compile permanent fixtures (`spike`, `varint`, `boundary`, `wire_simd`, `fir`, `mir2rs_portability`), web `wasm32` packages, C shared/static libraries, and hosted executables (including `rattle/snek_runner`) through `rattle/mir2llvm`, verifying identical interpreter parity (`mir/cases.txt`, `mir/calls.txt`), ASan/UBSan clean runs, and ThinLTO / custom-allocator / timeout-refusal behavior across `x86_64-linux`, `aarch64-linux`, and `aarch64-darwin`.
     - Run `just fix`, `just docs`, and `nix develop --command quest gate just ci`.

## Required

- [Port mir2llvm pure MIR-to-LLVM IR emitter to proven native Rattle](/quest/m24/rattle-mir2llvm-core.md) - provides `rattle/mir2llvm_ir`
- [Expand mir2llvm hosted runtime syscall parity and portable Command on Linux and macOS](/quest/m24/hosted-syscall-parity-and-portable-command.md) - provides portable `std::process::Command` with `current_dir` and `wait_timeout` for invoking LLVM/clang/lld/wasm-opt

## Related

- [Add Windows x86-64 hosted runtime to mir2llvm](/quest/m24/hosted-windows-x64-runtime.md) - enables `rattle/mir2llvm` on `x86_64-windows`
- [`kixel-ai/rattle#238`](https://github.com/kixel-ai/rattle/issues/238) - `include_str!` simplifies embedding C/JS runtime sources

## Hosts

- linux - proves `rattle/mir2llvm`, verifies x86-64/ARM64 native + wasm32 + hosted builds, and runs `just ci`
- macos - verifies Apple Silicon Darwin native + hosted builds through `rattle/mir2llvm`
- x86_64
- aarch64
