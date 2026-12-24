# [M] Swift by snek ffi

## Goal

`snek ffi --lang swift` writes a Swift binding over [the C ABI](/README.md#other-languages-without-rust2) of a proven crate. It gives what Rattle's interpreter gives for `moq_wire` and `slab`, as [Go](/README.md#go) already does.

Not in scope: `async` in Swift, and Dart or C# (dropped unless requested).

## Plan

- **Port `ffi/swift`** for what `moq_wire` and `slab` have, and refuse the rest by name, as [`go.rs`](/snek-ffi/src/go.rs) does. The module has a clang module over the C header.
- **Handles:** a `~Copyable` struct for an object that isn't `Copy`, so that Swift's compiler refuses a use after a move, and an immutable `Sendable` `final class` for a `Copy` one (`GroupId`, `TrackId`, `Frame`).
- **Lent bytes:** `withChunk` and `withTail` give a closure a `Span` or `MutableSpan`, and `chunk` returns a copy. A method that returns a `Span` needs the experimental feature `Lifetimes`: Swift 6.4.2 on Linux refuses it without the flag, and a package that others depend on should need none.
- **Toolchain:** a shell `.#swift` of its own. Swift in our nixpkgs is a download of 1.6 GB and 9 GB unpacked, so only its replay stays out of `just ci`, as `just snek-ffi-swift`, on Linux and with Apple's Swift on `mini`. `cargo test -p snek-ffi` checks what the generator writes and refuses.

**Checks**

- Compare each exported function with the interpreter's answers, by a `replay --swift` beside [Go's](/snek-ffi/examples/replay/go.rs).
- Free a handle while another thread uses it, and see each planted mistake: a swapped argument, a missing free and a second one.
- Measure a scalar call, a record, and lent bytes against rust2 today.

**Decisions**

- Decided 2026-12-23: ✅ ship Swift and Go only, dropping Dart and C# unless requested (rejected: restoring Dart and C# from rust2 history).
- Decided 2026-12-24: ✅ land Go and Swift in parts, Go first, as [its PR](https://github.com/kixel-ai/rattle2/pull/210) did.

## Hosts

- linux - from committed or fetched MIR, so `azure-arm`, `fedora` or `desktop`
- macos - `mini`, also for Swift as Apple ships it
