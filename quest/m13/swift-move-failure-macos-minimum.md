# [S] Replace generic Swift MoveFailure with per-type errors for macOS 12.3 and iOS 16

## Goal

Keep `snek ffi --lang swift` compiling cleanly under Apple Swift 6.4.4 at the declared macOS 12.3 and iOS 16 deployment targets ([`snek/src/ffi/pack/Package.swift.in:6`](/snek/src/ffi/pack/Package.swift.in#L6)) by deleting generic `MoveFailure<Value: ~Copyable>` from [`snek-ffi/src/swift/runtime.swift`](/snek-ffi/src/swift/runtime.swift) and generating a non-generic per-moved-type `public final class <Type>MoveFailure` error class in [`snek-ffi/src/swift.rs`](/snek-ffi/src/swift.rs) (claimed against exported symbol collisions), and gate both macOS 12.3 and iOS 16 typechecks in [`snek-ffi/swift/run.sh`](/snek-ffi/swift/run.sh).

Non-goals: raising the SwiftPM minimum deployment target to macOS 15 / iOS 18, keeping a generic `MoveFailure<Value>` compatibility shim (zero external Swift consumers exist yet), or changing non-Swift bindings or Rattle MIR.

## Plan

Decided 2026-12-30 (maintainer, `/quest-import` for [`#775`](https://github.com/kixel-ai/snek/issues/775)):
- ✅ Plan `quest/m13/swift-move-failure-macos-minimum.md` (`[S]`) preserving the macOS 12.3 / iOS 16 floor by replacing generic `MoveFailure<T: ~Copyable>` with non-generic per-moved-type `<Type>MoveFailure` classes and adding an iOS deployment-target typecheck (rejected: raising SwiftPM minimum to macOS 15 / iOS 18).

Verified baseline on `main`:
- [`snek/src/ffi/pack/Package.swift.in:6`](/snek/src/ffi/pack/Package.swift.in#L6) declares `platforms: [.macOS("12.3"), .iOS(.v16)]`, matching [`mir2llvm/src/target.rs:220-223,296-303`](/mir2llvm/src/target.rs#L220-L223) and [`docs/mir2llvm.md` (`Every platform`, line 462)](/docs/mir2llvm.md#every-platform).
- [`snek-ffi/src/swift/runtime.swift:40-54`](/snek-ffi/src/swift/runtime.swift#L40-L54) defines `public final class MoveFailure<Value: ~Copyable>: Swift.Error, @unchecked Sendable` with `public let reason: any Swift.Error`, `NSLock`-guarded `private var value: Value?`, `fileprivate init(_ reason: any Swift.Error, _ value: consuming Value)`, and `public func recover() -> Value?`.
- [`snek-ffi/src/swift.rs:446-453,631-656`](/snek-ffi/src/swift.rs#L631-L656) emits `throw MoveFailure<{ty}>(...)` on single-owner unconditional consuming calls that can fail (via UTF-8 view checks or non-zero C status). Apple Swift 6.4.4 (`swiftlang-6.4.4.3.6`) rejects throwing/casting a generic class with a `~Copyable` type argument below macOS 15.0 / iOS 18.0 (`runtime support for casting types with noncopyable generic arguments is only available in macOS 15.0.0 or newer`), breaking [`snek-ffi/swift/run.sh:28`](/snek-ffi/swift/run.sh#L28) (`-target $(uname -m)-apple-macosx12.3 -typecheck`).
- [`snek-ffi/src/swift.rs:146-190`](/snek-ffi/src/swift.rs#L146-L190) maintains the Swift top-level identifier `claim(...)` set; `MoveFailure` is not yet claimed there.
- Existing tests and docs referencing `MoveFailure<T>`: [`snek-ffi/swift/handles.swift:49`](/snek-ffi/swift/handles.swift#L49) (`MoveFailure<SliceRef>`), [`snek-ffi/swift/kept.swift:99`](/snek-ffi/swift/kept.swift#L99) (`MoveFailure<Page>`), and [`snek-ffi/swift/README.md` (line 24)](/snek-ffi/swift/README.md).

Implementation steps:

1. **Delete generic `MoveFailure<Value>` and emit non-generic `<Type>MoveFailure` classes ([`snek-ffi/src/swift/runtime.swift`](/snek-ffi/src/swift/runtime.swift), [`snek-ffi/src/swift.rs`](/snek-ffi/src/swift.rs)):**
   - Delete `MoveFailure<Value: ~Copyable>` from [`snek-ffi/src/swift/runtime.swift:40-54`](/snek-ffi/src/swift/runtime.swift#L40-L54) (no compat shim per [`AGENTS.md`](/AGENTS.md); if `NSLock` is unused when a crate has no consuming fallible calls, emit `import class Foundation.NSLock` unconditionally or only when needed without warnings under `-warnings-as-errors`).
   - In [`snek-ffi/src/swift.rs`](/snek-ffi/src/swift.rs), collect the deterministic sorted set of moved object type names `ty` that actually emit a move-failure `throw` (single-owner unconditional consuming calls with either `has_views` or `status`, [`snek-ffi/src/swift.rs:446-453,631-656`](/snek-ffi/src/swift.rs#L631-L656)).
   - For each such `ty`, claim `{ty}MoveFailure` through `claim(...)` ([`snek-ffi/src/swift.rs:146-190`](/snek-ffi/src/swift.rs#L146-L190)) so any exported record, enum, object, or top-level function colliding with `{ty}MoveFailure` fails closed at generation time.
   - Emit a non-generic class preserving the exact existing member contract (`reason`, thread-safe once-only `recover()`):
     ```swift
     public final class <Type>MoveFailure: Swift.Error, @unchecked Sendable {
         /// A `BindingError`, as any other call throws.
         public let reason: any Swift.Error
         private let lock = NSLock()
         private var value: <Type>?
         fileprivate init(_ reason: any Swift.Error, _ value: consuming <Type>) {
             self.reason = reason
             self.value = consume value
         }
         public func recover() -> <Type>? {
             lock.lock()
             defer { lock.unlock() }
             return value.take()
         }
     }
     ```
   - Update both `throw` sites in [`snek-ffi/src/swift.rs:636,653`](/snek-ffi/src/swift.rs#L636) to `throw {ty}MoveFailure(...)`.
   - Also update the third `throw` site, in `async_function` ([`snek-ffi/src/swift.rs`](/snek-ffi/src/swift.rs)), which [PR `#762`](https://github.com/kixel-ai/snek/pull/762) added: `start_<name>_async` throws `MoveFailure<{ty}>` when a consuming call is refused, so async functions count when collecting the moved types. That PR also added `private final class AsyncCall<Value: ~Copyable>: @unchecked Sendable` (not conforming to `Swift.Error`, never cast dynamically); verify that `AsyncCall` passes the macOS 12.3 and iOS 16 typechecks cleanly under Apple Swift 6.4.4.

2. **Update Swift clients, docs, and unit tests ([`snek-ffi/swift/`](/snek-ffi/swift), [`snek-ffi/src/swift/test.rs`](/snek-ffi/src/swift/test.rs)):**
   - Update [`snek-ffi/swift/handles.swift:49`](/snek-ffi/swift/handles.swift#L49) (`SliceRefMoveFailure`), [`snek-ffi/swift/kept.swift:99`](/snek-ffi/swift/kept.swift#L99) (`PageMoveFailure`), and [`snek-ffi/swift/README.md` (line 24)](/snek-ffi/swift/README.md).
   - Add unit tests in [`snek-ffi/src/swift/test.rs`](/snek-ffi/src/swift/test.rs) verifying:
     - Crates with consuming fallible calls emit `<Type>MoveFailure` and never generic `MoveFailure<`; crates without consuming fallible calls omit unused `*MoveFailure` classes.
     - Name collision between an exported type or function named `<Type>MoveFailure` and a generated failure class fails closed with `"two declarations of \`<Type>MoveFailure\` in Swift"`.

3. **Gate both macOS 12.3 and iOS 16 deployment targets in [`snek-ffi/swift/run.sh`](/snek-ffi/swift/run.sh):**
   - Beside the existing `-target "$(uname -m)-apple-macosx12.3" -typecheck` check at [`snek-ffi/swift/run.sh:28`](/snek-ffi/swift/run.sh#L28), add an iOS 16 deployment-target typecheck (`-target arm64-apple-ios16.0 -sdk "$(xcrun --sdk iphoneos --show-sdk-path)" -typecheck`, probing `xcrun --sdk iphoneos --show-sdk-path` on Darwin and running whenever the iOS SDK is installed — failing loudly if `iphoneos` SDK is expected in full Xcode environments, or documenting the exact probe if CLT-only Macs lack `iphoneos`).
   - Also run a packed SwiftPM consumer smoke build (`snek ffi pack` / `Package.swift.in`) verifying a crate with consuming fallible calls (`slab`, `kept`) and one without (`moq_wire`) both compile against the declared `Package.swift` floor.

4. **Verification (proven vs tested):**
   - **Proven:** None — Swift binding generator and runtime only; Rattle's 64-bit MIR proofs are unchanged.
   - **Tested only:** `cargo test -p snek-ffi` (unit + collision tests), `snek-ffi/test.sh swift` on macOS with Apple Swift 6.4.4 (macOS 12.3 typecheck, iOS 16 typecheck, ASan/TSan `handles.swift`/`kept.swift`/`replay.swift`), `snek ffi pack` SwiftPM smoke test, and `just ci`.

## Closes

- [Swift bindings don't compile for macOS 12.3 with Apple Swift 6.4.4: MoveFailure<T> needs macOS 15](https://github.com/kixel-ai/snek/issues/775)

## Related

- [Async Go and Swift bindings with cancellation in snek ffi](https://github.com/kixel-ai/snek/pull/762) - added `AsyncCall<Value: ~Copyable>` and an async `MoveFailure` throw site; its macOS tests ran with a local override that typechecked for 15.0, as the committed `snek-ffi/swift/run.sh` stops at its macOS 12.3 typecheck until this quest lands

## Hosts

- macos - requires Apple Swift 6.4.4 and macOS/iOS SDKs to verify `-target *-apple-macosx12.3`, `-target arm64-apple-ios16.0`, and `snek-ffi/test.sh swift`
- aarch64 - runs native Apple Silicon Swift tests and `just ci`
