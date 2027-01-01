# [S] Verify Courier SDK links on Apple, Windows and Android

## Goal

Finish native SDK validation of the [foreign-driver implementation](/docs/snek-ffi.md#foreign-drivers) in [snek#693](https://github.com/kixel-ai/snek/pull/693). Linux x64 ran the packed C, Go and Python consumers under sanitizers. Linux ARM64 passed the cross-link and export checks. The other SDKs were unavailable on that Linux host.

## Plan

- On a Mac with Xcode and the four Rust targets installed, run `snek-ffi/drivers/test.sh mac-x64,mac-arm64,ios-arm64,ios-simulator-arm64` to verify the remaining cross-SDK Apple targets.
- With MSVC and the matching Windows SDK libraries on `LIB`, run `snek-ffi/drivers/test.sh windows-x64` and repeat for `windows-arm64` with that SDK environment. Check that a static client resolves the native dependencies reported by rustc.
- With both NDK API 26 Clang drivers on `PATH` and the Rust targets installed, run `snek-ffi/drivers/test.sh android-x64,android-arm64`.
- Fix any link or export mismatch on the relevant platform. Record the toolchains and results. These are tests of the SDK links and packaging. Only the 64-bit Rattle MIR is proven, conditional on [the driver contracts](/rattle/courier/imports.axioms).

## Waiting

- moq-dev/moq: [`#15067`](https://github.com/moq-dev/moq/issues/15067) (`rs/moq-ffi` cutover from UniFFI to `snek ffi` v2, currently in `quest/parked/snek-ffi-v2.md`) enters active integration, lifting `m18`'s consumer-pull freeze so manual Apple/Windows/Android SDK validation pays off immediately rather than outranking `m21`/`m22`. Check `gh issue view 15067 --repo moq-dev/moq --json state` and active `moq-dev/moq` PRs.

## Related

- [The thread and channel fixture](/rattle/courier/README.md)

## Hosts

- macos - Xcode with the macOS, iOS and iOS Simulator SDKs
- windows - MSVC and the Windows SDK for x64 and ARM64
- linux - Android NDK with the API 26 Clang drivers for both architectures
