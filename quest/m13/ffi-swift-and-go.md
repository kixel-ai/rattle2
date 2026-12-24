# [M] Swift by snek ffi

## Goal

`snek ffi --lang swift` writes a Swift binding over [the C ABI](/README.md#other-languages-without-rust2) of a proven crate. It gives what Rattle's interpreter gives for `moq_wire` and `slab`, as [Go](/README.md#go) already does.

Not in scope: `async` in Swift, and Dart or C# (dropped unless requested).

## Plan

- **Swift:** port `ffi/swift`: owned handles as `~Copyable` types, lent bytes as `Swift.Span`, and a clang module over the C header. Refuse by name what neither `moq_wire` nor `slab` has, as [`go.rs`](/snek-ffi/src/go.rs) does.
- Add its toolchain to the flake as a shell of its own, as [Go's](/flake.nix) is, so that a change to one language builds no other.
- **Oldest systems:** [`mir2llvm`'s libraries](/README.md#every-platform) need macOS 14.4 and iOS 17.4 for `os_sync_wait_on_address`, and moq's package takes macOS 12.3 and iOS 16. A crate that never waits doesn't call it. If one of those that ship does, give the runtime a second wait for older systems, or raise moq's.
- **Known already:** in Swift 6.4.2 on Linux, a method that returns a `Span` needs the experimental feature `Lifetimes`. Swift in our nixpkgs is a download of 1.6 GB, and 9 GB unpacked.

**Checks**

- Compare each exported function with the interpreter's answers, by a `replay --swift` beside [Go's](/snek-ffi/examples/replay/go.rs).
- Free a handle while another thread uses it, and see each planted mistake: a swapped argument, a missing free and a second one.
- Measure a scalar call, a record, and lent bytes against rust2 today.

**Decisions**

- Decided 2026-12-23: ✅ ship Swift and Go only, dropping Dart and C# unless requested (rejected: restoring Dart and C# from rust2 history).
- Decided 2026-12-24: ✅ land Go and Swift in parts, Go first, as the advisor ruled in [its PR](https://github.com/kixel-ai/rattle2/pull/210).

## Required

- [The C functions of snek ffi in Rattle](/quest/m13/ffi-glue-c.md) - Swift imports them. Go itself landed before it

## Hosts

- linux - from committed or fetched MIR, so `azure-arm`, `fedora` or `desktop`
- macos - `mini`, also for Swift as Apple ships it
