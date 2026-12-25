# [M] Pack the bindings for every registry, reproducibly

## Goal

`snek ffi pack CRATE` builds the packages of all eight native languages from one commit (and provides the npm packaging hook for [`snek js`](/quest/m14/delete-rust2.md)), checks each in a clean consumer, and gives the same bytes when it runs again.

It publishes nothing.

## Plan

- Port `ffi/release` with `package.py`, and what `ffi/pack` has of it, to work on what `snek ffi` writes:

| Language | Package |
|---|---|
| Python | `cp311-abi3` and `abi3t` wheels, and an sdist |
| Swift | An XCFramework and a SwiftPM package |
| Kotlin and Java | A Maven JAR, and an AAR for Android |
| C and C++ | Archives with files for CMake and `pkg-config` |
| Go | A module, with the libraries beside it |
| Node and React Native | npm packages (plus a `--lang web` npm tarball target taking `snek js` output for [`m14/delete-rust2.md`](/quest/m14/delete-rust2.md)) |

- React Native and `abi3t` left rust2's packager before we port it; take them from the commits named in [Node and React Native](/quest/m13/ffi-node-and-react-native.md) (`54aca9e5`) and from [`61a6a765`](https://github.com/kixel-ai/rust2/tree/61a6a76556fd6aade73d12089f0676c82df87048/ffi). [`build.sh`](/snek-ffi/python/build.sh) builds both of Python's. Dart and C# are omitted.
- **What is packed:** a crate, or [a library of several](/docs/snek-ffi.md#a-library-of-several-crates) such as [`ffi`](/ffi).
- **From MIR:** a package is built from the crate's MIR, so its consumer and its builder need no Rattle. The package names the hash of that MIR and the commit of Rattle that proved it. It says that the proof covers the MIR, and not the binary.
- **The lock:** a package whose `api.json` breaks the last one is refused without a new major version.
- **Reproducible:** build everything twice from two checkouts, and compare the bytes. Fix the cause of each difference, and don't leave a file out.
- **One host builds all targets:** [`just c --target all`](/docs/mir2llvm.md#every-platform) needs no SDK, and only the XCFramework needs a Mac. Refuse to join two libraries that came from different commits or MIR.
- **Apple:** the libraries say that they were built with the SDK of the oldest system that they run on, 14.4 or 17.4. That is fine for a static one, but App Store checks the SDK of a framework.
- **Consumers:** install each package as a user would, with nothing of this checkout in reach, and run the recorded inputs of `moq_wire`.
- Add unit tests catching a stale library in a wheel, a missing exported symbol, and a timestamp in an archive.

## Required

- [Kotlin](/quest/m13/ffi-python-and-kotlin.md) - writes what the JAR and the AAR hold
- [Swift](/quest/m13/ffi-swift-and-go.md) - writes what their packages hold
- [Node and React Native](/quest/m13/ffi-node-and-react-native.md) - writes what the npm packages hold

## Hosts

- macos - only Xcode builds the XCFramework, on `mini`. The Linux targets build on `azure-arm` and `fedora` from there
