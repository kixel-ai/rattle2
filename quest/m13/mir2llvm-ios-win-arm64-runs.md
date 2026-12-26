# [S] Run and verify mir2llvm libraries on real iOS ARM64 hardware

## Goal

Execute `mir2llvm`'s `just platforms` runtime, 800-signature random ABI, recorded-call replay, 128-bit math, and stack-backtrace suites on real **iOS ARM64** hardware (`ios-arm64`) attached to `mini`, closing the iOS hardware row in [Every platform](/README.md#every-platform) ahead of `m18` `moq-ffi` packaging.

Non-goals: adding iPhone hardware to every `just ci` PR gate (keep it as a dedicated `just platforms` target), or running `windows-arm64` hardware execution (dropped until ARM64 Windows hardware exists in the fleet; `windows-x64` already verifies Windows PE/COFF/MSVC/`WaitOnAddress`/PDB and `linux-arm64`/`mac-arm64`/`android-arm64`/`ios-arm64` already verify ARM64 codegen).

## Plan

Decided 2026-12-26: ✅ scope this quest strictly to `ios-arm64` on `mini`'s attached ARM64 iOS test device and drop `windows-arm64` hardware execution (no ARM64 Windows host exists in the fleet, whereas `mini` already has a USB-attached iPhone in Developer Mode with `xcrun devicectl` ready; rejected: keeping the quest blocked in `## Waiting` on nonexistent Windows ARM64 hardware).

- **iOS ARM64 (`ios-arm64`):** extend `just platforms` (and `mir2llvm/tests`) with a minimal signed test runner / `xcrun devicectl` harness invoked from `mini` against the attached ARM64 iOS test device, executing the `runtime`, random C ABI, `c_abi` replay, `moq_wire`/`moq_track` replay, `wide`, and `backtrace` checks. Fix any calling-convention, 16 KiB page-alignment, or `os_sync_wait_on_address`/old-iOS fallback bugs found.
- **Documentation & trust base:** update [README.md](/README.md#every-platform) and [What it lacks for a binding](/README.md#what-it-lacks-for-a-binding) to record exact iOS version and suites verified (explicitly noting that execution on target hardware is tested, while Rattle proves 64-bit MIR only).

## Related

- [Pack the bindings for every registry, reproducibly](/quest/m13/ffi-release.md) - ships `ios-arm64` XCFrameworks
- [Link foreign Rust staticlib drivers behind Rattle FFI facades in snek ffi](/quest/m18/ffi-foreign-drivers.md) - consumes verified `ios-arm64` linking

## Hosts

- macos - `mini`, for iOS ARM64 deployment via Xcode/`xcrun devicectl`
- aarch64
