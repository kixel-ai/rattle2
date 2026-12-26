# [S] Run and verify mir2llvm libraries on real iOS ARM64 and Windows ARM64 hardware

## Goal

Execute `mir2llvm`'s `just platforms` runtime, 800-signature random ABI, recorded-call replay, 128-bit math, and stack-backtrace suites on real **iOS ARM64** hardware (`ios-arm64`) and **Windows ARM64** (`windows-arm64`), closing the last two compile-only rows in [Every platform](/README.md#every-platform) ahead of `m18` `moq-ffi` packaging.

Non-goals: adding iPhone or Windows ARM64 hardware to every `just ci` PR gate (keep them as dedicated `just platforms` targets).

## Plan

- **iOS ARM64 (`ios-arm64`):** extend `just platforms` (and `mir2llvm/tests`) with a minimal signed test runner / `xcrun devicectl` harness invoked from `mini` against an attached ARM64 iOS device, executing the `runtime`, random C ABI, `c_abi` replay, `moq_wire`/`moq_track` replay, `wide`, and `backtrace` checks. Fix any calling-convention, page-alignment, or `os_sync_wait_on_address`/old-iOS fallback bugs found.
- **Windows ARM64 (`windows-arm64`):** extend `just platforms windows-arm64@HOST:...` to build and execute the full C test binaries natively on ARM64 Windows (checking ARM64 MSVC calling conventions, `WaitOnAddress`, `wide` 128-bit helpers, and CodeView `.pdb` backtraces), fixing any ABI/linker mismatch found.
- **Documentation & trust base:** update [README.md](/README.md#every-platform) and [What it lacks for a binding](/README.md#what-it-lacks-for-a-binding) to record exact OS versions and suites verified (explicitly noting that execution on target hardware is tested, while Rattle proves 64-bit MIR only).

## Waiting

- Maintainer (action): confirm access to a real ARM64 iOS test device attached to `mini` and an ARM64 Windows host (or runner) for `just platforms` execution, or defer either target if no hardware is available.

## Related

- [Pack the bindings for every registry, reproducibly](/quest/m13/ffi-release.md) - ships `ios-arm64` XCFrameworks and `windows-arm64` native libraries
- [Link foreign Rust staticlib drivers behind Rattle FFI facades in snek ffi](/quest/m18/ffi-foreign-drivers.md) - consumes verified `ios-arm64` and `windows-arm64` linking

## Hosts

- macos - `mini`, for iOS ARM64 deployment via Xcode/`devicectl`
- windows - ARM64 Windows host for `windows-arm64` native execution
- aarch64
