# [S] Fix the four macOS gate failures in tools and snek-ffi-c

## Goal

`just ci` passes cleanly on ARM64 macOS without workarounds by fixing all four failures tracked in [#426](https://github.com/kixel-ai/rattle2/issues/426): `mir2rs` `sets` (`no sqshrun`), `snek-ffi-c` `boundary.c` (`-Wunused-but-set-global`), Swift `DEVELOPER_DIR`/`SDKROOT` masking `/usr/bin/swiftc`, and `/tmp` vs `/private/tmp` path mismatches in `snek` tests.

## Plan

- **`mir2rs/tests/sets.rs` (`no sqshrun` on macOS ARM64):** inspect the exact Mach-O/AArch64 disassembly emitted by `rustc` 1.100.1 on macOS for `h264_mc_spike` and determine whether the failure is a macOS assembler syntax difference (e.g., symbol/prefix tokenization) or a genuine NEON codegen regression; fix the root cause without loosening the instruction check.
- **`snek-ffi/examples/replay` (`kept93` `-Wunused-but-set-global`):** fix the generated C replay harness so `kept` globals are either read/verified or omitted when unused, satisfying `.#llvm`'s `-Werror,-Wunused-but-set-global` cleanly on macOS and Linux.
- **`snek-ffi/swift/run.sh` (`swiftc` not found under Nix `apple-sdk`):** unset Nix's `DEVELOPER_DIR` and `SDKROOT` (which point at `apple-sdk-14.4` without Swift) only around invoking system `/usr/bin/swiftc` so `snek-ffi/test.sh swift` works inside `nix develop`.
- **`snek` consumer & external tests (`/tmp` vs `/private/tmp`):** canonicalize test tempdir roots (e.g., `fs::canonicalize`) in `snek/tests/consumer.rs` and `snek/src/external/test.rs` so symlinked macOS temp paths compare equal without requiring `TMPDIR` workarounds.
- **Verification:** run `nix develop --command quest gate just ci` on ARM64 macOS (`mini`) and confirm all gate tasks pass, plus verify no regressions on Linux.

## Closes

- [Two gate tasks fail on macOS: mir2rs sets (no sqshrun) and snek-ffi-c (-Wunused-but-set-global)](https://github.com/kixel-ai/rattle2/issues/426)

## Hosts

- macos - reproducing and verifying all four fixes requires ARM64 macOS (`mini`)
- aarch64
