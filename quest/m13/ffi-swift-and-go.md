# [M] Swift and Go by snek ffi

## Goal

`snek ffi --lang swift,go` writes Swift and Go bindings over the C ABI of [the core](/quest/m13/rattle-ir-and-ffi-core.md). Both give what Rattle's interpreter gives for `moq_wire` and `slab`.

Not in scope: `async` in these languages, and Dart or C# (dropped unless requested).

## Plan

- **Swift:** port `ffi/swift`: owned handles as `~Copyable` types, lent bytes as `Swift.Span`, and a clang module over the C header.
- **Go:** port `ffi/go` with its runtime in `ffi/runtime/go`: cgo, and lent bytes as `rt.Bytes`.
- Add each toolchain to the flake as a shell of its own, so that a change to one language builds no other.

**Checks**

- Compare each exported function with the interpreter's answers, in both languages.
- Close a handle while another thread uses it, use one after it closed, and let the garbage collector free one that nobody closed.
- Measure a scalar call, a record, and lent bytes against rust2 today.

**Decisions**

- Decided 2026-12-23: ✅ ship Swift and Go only, dropping Dart and C# unless requested (rejected: restoring Dart and C# from rust2 history).

## Required

- [rattle-ir and the core](/quest/m13/rattle-ir-and-ffi-core.md) - has the C ABI that both call

## Hosts

- linux - from committed or fetched MIR, so `azure-arm`, `fedora` or `desktop`
- macos - `mini`, also for Swift as Apple ships it
