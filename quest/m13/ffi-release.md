# [M] Pack the bindings for every registry, reproducibly

## Goal

`snek ffi pack CRATE` builds the packages of all ten native languages from one commit, checks each in a clean consumer, and gives the same bytes when it runs again.

It publishes nothing. The web's package and removing rust2 are [the last step](/quest/m14/delete-rust2.md).

## Plan

- Port `ffi/release` with `package.py`, and what `ffi/pack` has of it, to work on what `snek ffi` writes:

| Language | Package |
|---|---|
| Python | `cp311-abi3` and `abi3t` wheels, and an sdist |
| Swift | An XCFramework and a SwiftPM package |
| Kotlin and Java | A Maven JAR, and an AAR for Android |
| C and C++ | Archives with files for CMake and `pkg-config` |
| Go | A module, with the libraries beside it |
| Dart | A package for pub.dev, with its build hook |
| C# | A NuGet package |
| Node and React Native | npm packages |

- Dart, C#, React Native and `abi3t` left rust2's packager before we port it. Take each from the commit that [its quest](/quest/m13/README.md) names.
- **From MIR:** a package is built from the crate's MIR, so its consumer and its builder need no Rattle. The package names the hash of that MIR and the commit of Rattle that proved it. It says that the proof covers the MIR, and not the binary.
- **The lock:** a package whose `api.json` breaks the last one is refused without a new major version.
- **Reproducible:** build everything twice from two checkouts, and compare the bytes. Fix the cause of each difference, and don't leave a file out.
- **Several hosts:** each host builds its own targets, and one step joins them. Refuse to join two that came from different commits or MIR.
- **Consumers:** install each package as a user would, with nothing of this checkout in reach, and run the recorded inputs of `moq_wire`.
- Plant a stale library in a wheel, a symbol that isn't exported, and a timestamp in an archive. See each caught.

## Required

- [Python and Kotlin](/quest/m13/ffi-python-and-kotlin.md) - writes what the wheels, the JAR and the AAR hold
- [Swift, Go, Dart and C#](/quest/m13/ffi-swift-go-dart-csharp.md) - writes what their packages hold
- [Node and React Native](/quest/m13/ffi-node-and-react-native.md) - writes what the npm packages hold

## Hosts

- macos - only Xcode builds the XCFramework, on `mini`. The Linux targets build on `azure-arm` and `fedora` from there
