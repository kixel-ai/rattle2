# [S] Restore ARM64 Linux GDB -O3 argument coverage for c_abi::crowded

## Goal

Verify and restore optimized ARM64 Linux DWARF entry-argument coverage for `c_abi::crowded` under GDB (`gdb-O3` via `nix shell nixpkgs#gdb --command nix develop --command quest gate just llvm c` on `azure-arm`) once upstream LLVM fixes both AArch64 debug-location regressions, without weakening `-O3` codegen, enabling `-experimental-debug-variable-locations`, carrying custom LLVM patches, or relaxing `check_debugger`.

Non-goals: relaxing `check_debugger` to accept `<optimized out>` at `-O3`, weakening `-O3` optimization flags, deviating from AAPCS64 in [`mir2llvm/src/abi.rs`](/mir2llvm/src/abi.rs), carrying custom LLVM patches in Nix, regressing `x86_64-linux` GDB coverage, or enabling GDB on macOS (`has_debugger()` remains Linux-only).

## Plan

Decided 2027-01-02 (Orchestrator, [`#1025`](https://github.com/kixel-ai/snek/pull/1025)):
- ✅ Land the missing-GDB probe hardening (Part B) in `#1025`, and keep the ARM64 `-O3` entry-argument loss (Part A) in this quest waiting on the two upstream LLVM 23.1.6 bugs — both causes are proven in LLVM itself via pure-C `clang 23.1.6` reproducers, and `check_debugger` stays strict (rejected: enabling `-experimental-debug-variable-locations` on AArch64 `llc`, which recovers `a..d` but not `sample` and relies on an experimental flag; carrying custom LLVM patches in Nix).

Current state on ARM64 Linux (`aarch64-linux`, LLVM 23.1.6, GDB 17.2):
- With GDB present (`nix shell nixpkgs#gdb --command nix develop --command quest gate just llvm c`), `just llvm c` **fails** 1 of 80 checks (`runtime: gdb-O3`): `gdb-O0` passes, while `gdb-O3` stops at [`rattle/c_abi/src/lib.rt:69`](/rattle/c_abi/src/lib.rt#L69) (`0x10ae8`, `cbz x4`) inside inlined `c_abi::crowded` and reports `side = {<No data fields>}`, `last = 6 '\006'`, and `a, b, c, d, visit, sample` as `<optimized out>`, failing strict `check_debugger` at [`mir2llvm/tests/kit/lines.rs:513-556`](/mir2llvm/tests/kit/lines.rs#L513-L556).
- Without GDB (`nix develop --command quest gate just llvm c`), all 80 of 80 checks pass with a named skip (`runtime (11 programs, and 2 more need GDB)`).

Verified root causes in LLVM 23.1.6 (reproduced on `azure-arm`):

1. **Bug 1 (`sample` dropped in `opt` / `EarlyCSEPass` -> `salvageDebugInfo`):**
   - Under AAPCS64, 9..=16-byte non-HFA structs like `Sample` (`{ u64, f32, u16 }`) lower to `[2 x i64]` (in both `clang` and [`mir2llvm/src/abi.rs`](/mir2llvm/src/abi.rs)) so both 64-bit words stay together in registers or on the stack.
   - After `InlinerPass` + `SROA`, `c_abi_crowded` has `#dbg_value(i64 %a5.fca.{0,1}.extract, !sample, !DIExpression(DW_OP_LLVM_fragment, {0,64}, 64), ...)` while the forwarding call `@c_abi_later([2 x i64] %a5, ...)` consumes `[2 x i64] %a5` directly.
   - `EarlyCSEPass` deletes the dead `extractvalue [2 x i64] %a5, {0,1}` instructions and calls `salvageDebugInfo`, which cannot salvage `ExtractValueInst` — turning both `#dbg_value` records into `i64 poison` at `-O1`, `-O2`, and `-O3` (even with `-experimental-debug-variable-locations`).
   - Why `x86_64-linux` does not hit this: on System V x86-64, `a..d` + `visit` exhaust the 6 integer argument registers, so `sample` arrives via `byval([16 x i8])` on the stack while `c_abi_later` takes `(i64, i64, i64)` in registers — the two `load i64` instructions stay live and survive `EarlyCSEPass`.
   - Minimal 4-line pure-C reproducer (`clang 23.1.6 -target aarch64-unknown-linux-gnu -O3 -gdwarf-5`):
     ```c
     #include <stdint.h>
     typedef struct { uint64_t time; float level; uint16_t channel; } Sample;
     extern Sample later(Sample s, uint64_t x);
     Sample fwd(Sample s, uint64_t x) { return later(s, x + 1); }
     ```
     `clang` emits `#dbg_value(i64 poison, ...)` for both 64-bit fragments of `s` at `-O1`, `-O2`, and `-O3`, and `llvm-dwarfdump --name=fwd --show-children` shows zero `DW_AT_location` for `s` even though `s` stays live in `x0, x1`.

2. **Bug 2 (`a, b, c, d` dropped in `llc` / AArch64 `postmisched` + VarLoc `LiveDebugValues`):**
   - In `only.bc`, `a, b, c, d` (`%a0..%a3`) keep valid `#dbg_value` records in `after16`, and machine code keeps them live in callee-saved registers `x24, x23, x22, x21` across the callback (`0x10ae8` `cbz x4`).
   - `postra-machine-sink` sinks `$x24..$x21 = COPY $x0..$x3` from `entry` (before the `side >= 2` abort branch) to the top of `after16` before `LDRBBui $sp, 88` (`last`) and the `DBG_VALUE`s; `expand-postra` lowers them to `ORRXrs`.
   - `postmisched` schedules `LDRBBui $sp, 88` ahead of the `ORRXrs` copies and drags the attached contiguous `DBG_VALUE` block (`side, a, b, c, d, last`) ahead of `$x21..$x24 = ORRXrs`.
   - Because LLVM 23.1.6 defaults to VarLoc `LiveDebugValues` on AArch64 (unlike x86-64, which defaults to instruction referencing `DBG_PHI`/`DBG_INSTR_REF`), `livedebugvalues` sees `$x24..$x21 = ORRXrs` clobber `DBG_VALUE $x24..$x21` before `CBZX` (`0x10ae8`) and emits zero `DW_AT_location` entries for `a, b, c, d`.
   - Minimal 9-line pure-C reproducer (`clang 23.1.6 -target aarch64-unknown-linux-gnu -O3 -gdwarf-5`):
     ```c
     #include <stdint.h>
     extern void cb(void);
     static inline uint64_t inner(uint64_t a, uint64_t b, uint64_t c, uint64_t d, uint64_t e, uint64_t f, uint64_t g, uint64_t h, uint8_t side, uint8_t last) {
         cb();
         return a ^ b ^ c ^ d ^ e ^ f ^ g ^ h ^ side ^ last;
     }
     uint64_t outer(uint64_t a, uint64_t b, uint64_t c, uint64_t d, uint64_t e, uint64_t f, uint64_t g, uint64_t h, uint8_t side, uint8_t last) {
         if (side >= 2) __builtin_trap();
         return inner(a, b, c, d, e, f, g, h, side, last);
     }
     ```
     Default `clang 23.1.6` drops all 8 register parameters `a..h` from `DW_TAG_inlined_subroutine` `"inner"` (keeping only stack parameters `side` in `W27` and `last` in `W28`). Adding `-mllvm -experimental-debug-variable-locations` recovers all 8 in `inner` and recovers `a, b, c, d` in `c_abi::crowded` (`W24..W21`) with bit-for-bit identical machine code.

Implementation steps once both upstream LLVM waits clear:

1. Verify both pure-C reproducers above preserve `s` (in `fwd`) and `a..h` (in inlined `inner`) under default `clang -target aarch64-unknown-linux-gnu -O3 -gdwarf-5` with the updated pinned LLVM in `nix develop .#llvm`.
2. Run `nix shell nixpkgs#gdb --command nix develop --command quest gate just llvm c` on both `aarch64-linux` (`azure-arm`) and `x86_64-linux` (`azure-x64`) and confirm 80 of 80 pass (including `gdb-O0` and `gdb-O3` with strict `check_debugger`).
3. Confirm emitted `-O3` machine code has no unintended regressions, run `just fix` and `nix develop --command just ci`, and delete this quest to close `#974`.

## Waiting

- llvm/llvm-project: `EarlyCSEPass` / `salvageDebugInfo` preserves debug locations when deleting dead `extractvalue` instructions on forwarded `[2 x i64]` AAPCS64 aggregate parameters (instead of poisoning `#dbg_value`), and the fix is in the pinned LLVM of `flake.lock`. Check inside `nix develop .#llvm` by compiling the 4-line `fwd` reproducer in `## Plan` with `clang -target aarch64-unknown-linux-gnu -O3 -gdwarf-5 -c repro1.c -o repro1.o && llvm-dwarfdump --name=fwd --show-children repro1.o` and confirming formal parameter `s` has a `DW_AT_location` (and `-S -emit-llvm` no longer emits `#dbg_value(i64 poison, ...)` for `s`).
- llvm/llvm-project: AArch64 `llc` defaults to instruction-referencing variable locations or `postmisched` / VarLoc `LiveDebugValues` stops dropping `DBG_VALUE` entries when `postmisched` schedules a stack load ahead of `postra-machine-sink`'d callee-saved `ORRXrs` register copies, and the fix is in the pinned LLVM of `flake.lock`. Check inside `nix develop .#llvm` by compiling the 9-line `outer`/`inner` reproducer in `## Plan` with `clang -target aarch64-unknown-linux-gnu -O3 -gdwarf-5 -c repro2.c -o repro2.o && llvm-dwarfdump --name=inner --show-children repro2.o` and confirming `DW_TAG_inlined_subroutine` `"inner"` emits `DW_AT_location` entries for `a` through `h` (not only `side` and `last`).

## Closes

- [mir2llvm: optimized c_abi::crowded loses parameters under GDB on Linux ARM64](https://github.com/kixel-ai/snek/issues/974)

## Hosts

- linux - runs `nix shell nixpkgs#gdb --command nix develop --command quest gate just llvm c`
- aarch64 - verifies ARM64 Linux GDB `-O3` DWARF coverage once pinned LLVM includes both fixes
- x86_64 - confirms zero regression on x86-64 Linux GDB checks
