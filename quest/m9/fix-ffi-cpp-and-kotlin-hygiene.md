# [S] Harden C++ callback fallback exhaustiveness and Kotlin reserved/pack checks

## Goal

Close the fail-open C++ fallback classifier from [PR #922](https://github.com/kixel-ai/snek/pull/922) and the remaining Kotlin identifier-collision and dead-tool gaps from [PR #914](https://github.com/kixel-ai/snek/pull/914):

1. **C++ fail-closed fallback & compiler check ([`snek-ffi/src/cpp.rs:66-89`](/snek-ffi/src/cpp.rs#L66-L89), [`snek-ffi/src/cpp/test.rs:152-177`](/snek-ffi/src/cpp/test.rs#L152-L177)):**
   - Replace the fail-open `_ => false` wildcard at line 87 in `invalid_plain_fallback` with an exhaustive match over `Type` (refusing `Type::Slice(_) | Type::Ref(..) | Type::Closure(_)` or returning `Result`) so future callback return types can never silently reintroduce zero-fabricated UB.
   - Compile-check generated `Object` fallback trampolines with `c++ -std=c++23 -fsyntax-only` in `snek-ffi/src/cpp/test.rs` (matching `text()`) instead of substring assertions alone.
2. **Kotlin reserved types, async/Frame parameter shadowing, and pack tool checks ([`snek-ffi/src/kotlin.rs`](/snek-ffi/src/kotlin.rs), [`snek/src/ffi/pack/kotlin.rs:53-55`](/snek/src/ffi/pack/kotlin.rs#L53-L55), [`docs/snek-ffi.md`](/docs/snek-ffi.md)):**
   - Reserve imported/referenced JDK, Kotlin stdlib, and coroutines types in `snek-ffi/src/kotlin.rs` (`PhantomReference`, `ReferenceQueue`, `ConcurrentHashMap`, `Thread`, `AutoCloseable`, `Runnable`, `IllegalStateException`, `ThreadLocal`, `ByteBuffer`, `ByteOrder`, `System`, `Math`, `Long`, `Int`, `Boolean`, `Any`, `CancellationException`, `CompletableDeferred`, `Flow`), and reconcile `Frame` renaming vs rejection + conditional `ReaderPump`/`ReaderStep` claiming.
   - Escape parameter names that shadow `Frame` methods or async lambda locals (`work` at [`kotlin.rs:584`](/snek-ffi/src/kotlin.rs#L584), `owner`, `borrow`, `read`, `checkStatus`, `pin`, `bufferAddress`, `scratch`, `done`, `require`, `check`, `call`, `asynchronous`).
   - Remove dead `javac --version` and `jar --version` checks in [`snek/src/ffi/pack/kotlin.rs:53-55`](/snek/src/ffi/pack/kotlin.rs#L53-L55) (since `Pack::kotlin` invokes only `kotlinc` and builds JAR/AAR archives with Rust's `zip` crate), and update [`docs/snek-ffi.md`](/docs/snek-ffi.md) (line 261) to drop `javac`/`jar` and note that `async-functions` also require `kotlinx-coroutines-core-jvm.jar`.

Non-goals: changing C/Kotlin wire ABIs, adding new FFI targets, or touching `snek js` web packaging (split into [`fix-web-pack-size-and-budget-control.md`](/quest/m9/fix-web-pack-size-and-budget-control.md)).

## Plan

Decided 2027-01-02 (Orchestrator, `/quest-plan` PR audit + `--role advice`):
- ✅ Lead with C++ `invalid_plain_fallback` fail-closed exhaustiveness and pair it with Kotlin reserved-name/pack cleanup as one tight `[S]` `snek-ffi` quest, split cleanly from `snek js` / web packaging (rejected: bundling unrelated web/TS work into the same PR).

Implementation steps:

1. **Harden `snek-ffi/src/cpp.rs` and `snek-ffi/src/cpp/test.rs`:**
   - Make `invalid_plain_fallback` exhaustive over every `Type` variant, failing closed on any unsupported callback return type.
   - Run `c++ -std=c++23 -fsyntax-only` over the generated header for `callback_handles_need_constructed_fallbacks`.
2. **Harden `snek-ffi/src/kotlin.rs`, `snek/src/ffi/pack/kotlin.rs`, and `docs/snek-ffi.md`:**
   - Add missing reserved type names and parameter escapes (`work`, `Frame` locals), with unit tests in `snek-ffi/src/kotlin/test.rs` proving an async parameter named `work` and records named `ByteBuffer`/`Flow` are handled cleanly (escaped or refused fail-closed).
   - Remove unused `javac`/`jar` tool probes in `pack/kotlin.rs` and align `docs/snek-ffi.md` (line 261) and `snek/src/ffi/pack/test.rs`.
3. **Verification (proven vs tested):**
   - **Proven (64-bit Rattle MIR) / SMT-validated (`mir2llvm-tv`):** unchanged.
   - **Tested only:** `cargo test -p snek-ffi -p snek`, Kotlin/C++ FFI suites, `just fix`, and `nix develop --command just ci`.

## Related

- [PR #922](https://github.com/kixel-ai/snek/pull/922) - added `invalid_plain_fallback` for C++ `Object` callback returns
- [PR #914](https://github.com/kixel-ai/snek/pull/914) - aligned Kotlin reserved names, pack tool checks, and `docs/snek-ffi.md`

## Hosts

- linux - runs `c++ -std=c++23 -fsyntax-only`, `cargo test -p snek-ffi -p snek`, and `just ci`
- x86_64
- aarch64
