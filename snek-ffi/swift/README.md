# Swift over the C ABI

From the repository root, generate the Swift file and its Clang module with
`rattle/snek.sh ffi slab --lang swift`. Build the library with `just c slab_c`.
Compile `.tmp/ffi/slab/swift/slab.swift` with Swift 6.4, passing
`-I .tmp/ffi/slab/swift -enable-experimental-feature Lifetimes`, and link
`.tmp/c/slab_c/libslab_c.a`. Use `nix develop .#swift` on Linux. The same
commands work for `moq_wire` with `moq_wire_c`. Build a separate Swift module for each.

```swift
let cache = Cache.new(65536, 64, 1 << 20)
let group = try cache.begin(cache.open()!)!
let payload: [UInt8] = [7, 8]
let pushed = try payload.withUnsafeBufferPointer {
    try cache.push(group, BytesRef($0.span))
}
if pushed, let chunk = try cache.asRef().chunk(group, 0) {
    try chunk.withSpan { bytes in print(bytes[0]) }
}
```

- A handle is a noncopyable struct. A call that moves a value empties its handle.
  A thrown binding error leaves the arguments available to retry. An enum's
  `into_*` method empties the handle only on a match. A later use of an empty
  handle throws. Multi-part moves return structs with fields `v0`, `v1`, etc.
- `asRef()` and returned borrows retain the handle. Each use checks that it still
  lends the same value. A failed check throws `BindingError.status`. A result
  from the crate itself has cases `.ok` and `.err`.
- `BytesRef` borrows Swift's span or the library's storage. `withSpan` and
  `withMutableSpan` hold foreign storage for the closure. A hold allocates a small
  block. The bytes stay in place. Call `clone()` to copy into an owned handle.
  `SnekStringRef` takes UTF-8 bytes, checked when passed to the library.
  On macOS 26 and iOS 26 or later, the example can use `BytesRef(payload.span)` directly.

Rattle's proof covers the MIR, including the C entry points under their caller
requirements. The LLVM translation and the bindings are only tested.
[The tests](test.sh) replay both crates' recorded calls and cases through a
separate client with AddressSanitizer. On macOS only Swift is instrumented
because Apple Swift and LLVM ship different sanitizer runtimes. [The lifetime test](handles.swift)
also runs with ThreadSanitizer on Swift. It drops the Swift owner while another
thread holds the bytes. ARC defers the C free until the reference goes away.

## Call costs

One ARM64 Linux run of Swole 0.2.0 on a single CPU, in nanoseconds per call.
Both sets of Swift 6.4.2 bindings were compiled with `-O` into the same shared
library, with one C entry per measurement. The libraries used LLVM level 3 and
release rust2 at `23b1338a7c8dbd3648b9ee6bea9a92f4d5d10273` on the same crates.
Cache setup was outside the timed calls.

| Operation | snek | rust2 |
| --- | ---: | ---: |
| `ledger_flow(0, 0)` | 11.87 | 14.36 |
| `frame(id, 0)!.first()` | 81.60 | 148.7 |
| Read byte zero of a 1,200-byte `chunk(id, 0)` via `withSpan` or rust2 Bytes | 146.8 | 178.9 |
