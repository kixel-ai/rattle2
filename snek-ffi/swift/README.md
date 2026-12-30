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

- A handle is a noncopyable struct. A call that always moves one value consumes
  its handle, so Swift refuses a later use. If the library refuses that call, or
  its text isn't UTF-8, it throws a `MoveFailure<T>`. `recover()` gives the handle
  back once, and `reason` is the `BindingError` that another call would throw. A call
  that moves several values, or moves one only on a match as an enum's `into_*`
  does, borrows the handles and empties them. A later use of an empty one throws,
  and a refused call leaves all of them to retry. Multi-part moves return structs with fields `v0`, `v1`, etc.
- A handle and its borrow are `Sendable` only if Rust's type is `Sync`. A
  `BytesMut` is noncopyable and stays with one holder.
- `asRef()` throws if the value moved or a call has it alone. It and returned
  borrows retain the handle. Each use checks that it still
  lends the same value. A failed check throws `BindingError.status`. A result
  from the crate itself has cases `.ok` and `.err`.
- A value that borrows another, such as the [`Reader`](../../rattle/kept/src/cases.rt)
  of a `Page`, is an owned handle that retains its lender's. Until it goes, calls
  that would change or move the lender throw. The lender may go out of scope
  first. The last of them to go frees it. A clone retains the same lender.
- `BytesRef` borrows Swift's span or the library's storage. `withSpan` and
  `withMutableSpan` hold foreign storage for the closure, which allocates nothing.
  The bytes stay in place. A function that would lend Swift's own span back is refused
  when `snek ffi` runs. Call `clone()` to copy into an owned handle.
  `SnekStringRef` takes UTF-8 bytes, checked when passed to the library.
  On macOS 26 and iOS 26 or later, the example can use `BytesRef(payload.span)` directly.

## Asynchronous calls

Each of a crate's [`async-functions`](../../docs/snek-ffi.md#other-languages-without-rust2) also has an `async throws` form, which runs on a Dispatch queue:

```swift
let got = try await routed_async(page, true) // the Outcome of routed
shutdown() // ends such calls for good, and blocks until each that started is done
```

- If the Swift task is cancelled first, the call throws a `CancellationError` at
  once. The library skips work that hasn't begun, and a result that still comes is
  dropped. If the result was there first, the call returns it.
- A cancelled call may have started, so what it took is gone. A refused one never
  starts, and gives its handles back as any other call does.
- After `shutdown()`, a call throws `BindingError.closed`. Don't call that on the
  main thread if work may still run, as it blocks.
- The binding installs the library's dispatcher at the first such call, so nothing
  else in the process may.

[The test](tasks.swift) races calls of `kept` with cancellation and `shutdown()`,
with AddressSanitizer, and on macOS with ThreadSanitizer. On Linux that one doesn't
see how Dispatch orders its work.

## What is proven

Rattle's proof covers the MIR, including the C entry points under their caller
requirements. The LLVM translation and the bindings are only tested.
[The tests](test.sh) replay both crates' recorded calls and cases through a
separate client with AddressSanitizer. On macOS only Swift is instrumented
because Apple Swift and LLVM ship different sanitizer runtimes. [The lifetime test](handles.swift)
also runs with ThreadSanitizer on Swift. It drops the Swift owner while another
thread holds the bytes. ARC defers the C free until the reference goes away.
[The test of values that borrow](kept.swift) runs with both sanitizers too. It
drops the lender while four threads read through their own readers, and shares
one reader and one clonable borrower among four.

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
