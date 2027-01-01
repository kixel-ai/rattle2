# [S] Verify Courier SDK links on Apple, Windows and Android

## Goal

Finish native SDK validation of the [foreign-driver implementation](/docs/snek-ffi.md#foreign-drivers) in [snek#693](https://github.com/kixel-ai/snek/pull/693). Linux x64 ran the packed C, Go and Python consumers under sanitizers. Linux ARM64 passed the cross-link and export checks. The other SDKs were unavailable on that Linux host.

## Plan

- On a Mac with Xcode and the four Rust targets installed, run `snek-ffi/drivers/test.sh mac-x64,mac-arm64,ios-arm64,ios-simulator-arm64` to verify the remaining cross-SDK Apple targets (the active ARM64 macOS `libcourier_c.a` static-link fix and host consumer check are split into [`/quest/m18/fix-macos-foreign-driver-static-link.md`](/quest/m18/fix-macos-foreign-driver-static-link.md)).
- With MSVC and the matching Windows SDK libraries on `LIB`, run `snek-ffi/drivers/test.sh windows-x64` and repeat for `windows-arm64` with that SDK environment. Check that a static client resolves the native dependencies reported by rustc.
- With both NDK API 26 Clang drivers on `PATH` and the Rust targets installed, run `snek-ffi/drivers/test.sh android-x64,android-arm64`.
- Fix any link or export mismatch on the relevant platform. Record the toolchains and results. These are tests of the SDK links and packaging. Only the 64-bit Rattle MIR is proven, conditional on [the driver contracts](/rattle/courier/imports.axioms).

## Related

- [Fix Mach-O foreign-driver static archive symbol filtering on ARM64 macOS](/quest/m18/fix-macos-foreign-driver-static-link.md) - active ARM64 macOS `libcourier_c.a` static-link regression split out of this quest
- [The thread and channel fixture](/rattle/courier/README.md)

## Hosts

- macos - Xcode with the macOS, iOS and iOS Simulator SDKs
- windows - MSVC and the Windows SDK for x64 and ARM64
- linux - Android NDK with the API 26 Clang drivers for both architectures
