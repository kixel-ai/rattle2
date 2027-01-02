# [S] Restore ARM64 Linux GDB -O3 argument coverage for c_abi::crowded and harden missing-GDB probe

## Goal

Inspect and restore optimized ARM64 Linux DWARF entry-argument coverage for `c_abi::crowded` under GDB (`gdb-O3` via `nix shell nixpkgs#gdb --command nix develop --command quest gate just llvm c` on `azure-arm`) without weakening `-O3` codegen or relaxing `check_debugger`, and replace exact-log `own.trim() == lines::NO_DEBUGGER` matching ([`mir2llvm/tests/kit/platforms.rs:507`](/mir2llvm/tests/kit/platforms.rs#L507)) with explicit debugger-availability detection that preserves remote `Place::There` runs.

Non-goals: relaxing `check_debugger` to accept `<optimized out>` at `-O3`, weakening `-O3` optimization flags or regressing `x86_64-linux` GDB coverage, or enabling GDB on macOS (`has_debugger()` remains Linux-only).

## Plan

Decided 2027-01-02 (Orchestrator, `/quest-import` for [`#974`](https://github.com/kixel-ai/snek/issues/974)):
- ✅ Plan both ARM64 `-O3` DWARF argument recovery and the missing-GDB probe hardening together as one `[S]` quest requiring an ARM64 Linux host (`azure-arm`) with GDB 17.2, since Part A needs live `llvm-dwarfdump`/`objdump`/GDB inspection and both parts verify under `just llvm c` (rejected: blind fix PR without ARM64+GDB inspection; relaxing `check_debugger` at `-O3`; splitting the probe fix into a separate PR that churns the same files and CI run).

Verified baseline on `main`:
- **Part A (ARM64 `-O3` DWARF loss in `c_abi::crowded`):** On Linux ARM64 with GDB 17.2, `gdb-O0` passes while `gdb-O3` stops at [`rattle/c_abi/src/lib.rt:69`](/rattle/c_abi/src/lib.rt#L69) (`raw::call(&mut visit)`) inside `c_abi::crowded` (`lib.rt:66-76`) and reports `a, b, c, d, visit, sample` as `<optimized out>`, failing `check_debugger` at [`mir2llvm/tests/kit/lines.rs:506-546`](/mir2llvm/tests/kit/lines.rs#L506-L546).
  - [`mir2llvm/src/body.rs:209-256`](/mir2llvm/src/body.rs#L209-L256) (`Body::names`) emits parameter `#dbg_declare`/`#dbg_value` records at `scope.nowhere` (line 0) in the entry block; [`mir2llvm/src/debug.rs:103-163`](/mir2llvm/src/debug.rs#L103-L163) and [`mir2llvm/src/debug.rs:290-306`](/mir2llvm/src/debug.rs#L290-L306) construct `DISubprogram`, `DILocalVariable`, `keep`, and `parts()`; [`mir2llvm/src/library.rs:251-257`](/mir2llvm/src/library.rs#L251-L257) runs `whole::link` and `llc --function-sections`.
- **Part B (fragile missing-GDB detection):** [`mir2llvm/tests/kit/platforms.rs:503-513`](/mir2llvm/tests/kit/platforms.rs#L503-L513) skips GDB checks only when `("0", Says::Debugger(_)) if own.trim() == lines::NO_DEBUGGER` (`"no debugger"` from [`mir2llvm/tests/kit/lines.rs:472-480`](/mir2llvm/tests/kit/lines.rs#L472-L480)). Because [`mir2llvm/tests/programs/run.sh:12`](/mir2llvm/tests/programs/run.sh#L12) runs `timeout 300 "$@" "$PWD/$name" >"$name.log" 2>&1`, any GNU `timeout` `timer_create` stderr warning prepended to `$name.log` breaks exact equality and turns a missing-GDB skip into a hard failure. Remote SSH runs use `Place::There` ([`mir2llvm/tests/kit/platforms.rs:471-489`](/mir2llvm/tests/kit/platforms.rs#L471-L489)), so detection must execute inside the target script/runner rather than probing only the local host.

Implementation steps:

1. **Inspect ARM64 `-O3` DWARF output on `azure-arm`:**
   - Reproduce with `nix shell nixpkgs#gdb --command nix develop --command quest gate just llvm c` on `aarch64-linux`.
   - Compare `-O0` vs `-O3` LLVM IR (`#dbg_declare`/`#dbg_value` locations and expressions), `llvm-dwarfdump` location lists, `objdump` prologue/breakpoint PC, and GDB 17.2 `info args` on `c_abi::crowded`.
2. **Fix root cause of ARM64 `-O3` entry-argument DWARF loss (`mir2llvm/src/{body,debug,library}.rs`):**
   - Restore accurate DWARF entry-argument locations for `c_abi::crowded` at `-O3` on AArch64 without weakening `-O3` codegen, regressing `x86_64-linux`, or relaxing `check_debugger` (`mir2llvm/tests/kit/lines.rs:506-549`).
3. **Replace exact-log `NO_DEBUGGER` matching (`mir2llvm/tests/kit/{lines,platforms}.rs`, `mir2llvm/tests/programs/run.sh`):**
   - Signal missing `gdb` explicitly inside `DEBUGGER` / `run.sh` (for example, via a dedicated non-zero sentinel exit code checked against `code` in `platforms.rs:504-511`, or a dedicated status marker unaffected by `timeout` stderr warnings) while preserving remote `Place::There` execution.
   - Add a unit test verifying that prepended `timeout` stderr noise still cleanly detects missing GDB and that a real GDB mismatch or crash still fails closed.
4. **Verification (proven vs tested):**
   - **Proven (64-bit Rattle MIR):** unchanged (`rattle/c_abi` MIR proofs are untouched).
   - **Tested only:** `nix shell nixpkgs#gdb --command nix develop --command quest gate just llvm c` on both `aarch64-linux` (`azure-arm`) and `x86_64-linux`, missing-GDB skip verification (including simulated `timeout` stderr warning), `just fix`, and `nix develop --command quest gate just ci`.

## Closes

- [mir2llvm: optimized c_abi::crowded loses parameters under GDB on Linux ARM64](https://github.com/kixel-ai/snek/issues/974)

## Hosts

- linux - runs `nix shell nixpkgs#gdb --command nix develop --command quest gate just llvm c`
- aarch64 - reproduces and verifies the ARM64 Linux GDB 17.2 `-O3` DWARF fix
- x86_64 - confirms zero regression on x86-64 Linux GDB checks
