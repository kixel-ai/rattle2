# [L] Swift, Go, Dart and C# by snek ffi

## Goal

`snek ffi --lang swift,go,dart,csharp` writes each binding over the C ABI of [the core](/quest/m13/rattle-ir-and-ffi-core.md). All four give what Rattle's interpreter gives for `moq_wire` and `slab`.

Not in scope: `async` in these languages, since Rattle has no futures.

## Plan

- **Swift:** port `ffi/swift`: owned handles as `~Copyable` types, lent bytes as `Swift.Span`, and a clang module over the C header.
- **Go:** port `ffi/go` with its runtime in `ffi/runtime/go`: cgo, and lent bytes as `rt.Bytes`.
- **Dart:** rust2 [dropped it](https://github.com/kixel-ai/rust2/pull/1595). Take `ffi/src/dart.rs`, `ffi/runtime/{rt,hook}.dart`, `ffi/runtime/rust2_std` and `ffi/runtime/std/dart.rs` from the last commit that has them, [`347f3c1a`](https://github.com/kixel-ai/rust2/tree/347f3c1a0684899c5d8bb5cebff55387287d2d94/ffi). It uses `@Native` of `dart:ffi` and a build hook.
- **C#:** rust2 [dropped it](https://github.com/kixel-ai/rust2/pull/1597) with Unity. Take `ffi/src/csharp.rs` and `ffi/runtime/std.cs` from [`54aca9e5`](https://github.com/kixel-ai/rust2/tree/54aca9e513c75d4eb2a312d1981ba06377789cd5/ffi). It uses `DllImport` with blittable types only, and lends bytes through a `MemoryManager<byte>`. Test it on .NET, JIT and NativeAOT, and leave Unity's player out.
- The two old generators read an older `Api`. Bring them up to the core's, and drop what only futures needed.
- **Leaf calls:** Dart's garbage collector waits for an `isLeaf` call, as ART's does for a fast one. So a function gets it only if it is `total`, waits on nothing, calls nothing of the host and has no loop.
- Add each toolchain to the flake as a shell of its own, so that a change to one language builds no other.

**Checks**

- Compare each exported function with the interpreter's answers, in every language.
- Close a handle while another thread uses it, use one after it closed, and let the garbage collector free one that nobody closed.
- Plant a wrong struct offset, an `isLeaf` on a function that calls back, a `Span` that outlives its owner and a swapped enum tag. See each caught.
- Measure a scalar call, a record, and lent bytes. Compare Swift and Go with rust2 today, and Dart and C# with rust2's last numbers for them.

**Decisions**

- Decided 2026-12-23: ✅ bring Dart and C# back, which rust2 dropped on 2026-12-11 (rejected: only the languages that rust2 still has).

## Required

- [rattle-ir and the core](/quest/m13/rattle-ir-and-ffi-core.md) - has the C ABI that all four call

## Hosts

- linux - from committed or fetched MIR, so `azure-arm`, `fedora` or `desktop`
- macos - `mini`, also for Swift as Apple ships it
