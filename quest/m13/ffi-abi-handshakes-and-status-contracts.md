# [S] Enforce link/load-time ABI handshakes, nodiscard C status returns, and Node/Kotlin contract checks

## Goal

Make mismatched FFI headers, wrappers, and compiled native libraries fail closed at **link or load time** across C, C++, Kotlin, and Node (matching Go and Swift), eliminate C's uninitialized `snek_status` / `MaybeUninit::uninit()` return trap, and fix verified contract bugs in Node, Kotlin, and `may-panic` metadata:

1. **Canonical semantic ABI hash + link/load-time handshakes:** replace doc-comment-sensitive FNV header hashing with a doc-stripped semantic SHA-256 ABI hash over `Api` + layout/tag map + `lock::RULES`, enforced via:
   - **C & C++:** a link-time witness symbol `{lib}_abi_{hash}` emitted in the compiled library and referenced by generated headers (turning header-vs-library skew into a hard **link-time error**), plus an automatic once-per-process check in C++.
   - **Kotlin:** `Java_..._Native_contract() -> Long` verified in `Native.init` immediately after loading (both bundled JAR and `System.loadLibrary` fallback), plus fail-closed `os.arch` mapping (refusing unsupported/32-bit architectures instead of mapping them to `"x64"`).
   - **Node:** `::contract` exported from `NAME.node` and verified against `index.json` (plus exact export-table check) in `bindNative()`, plus exact `argc == COUNT` checking in [`mir2llvm/src/node.rs`](/mir2llvm/src/node.rs) (`node.call.N`).
2. **Fail-closed C status returns & dead-API cleanup:** return `snek_status` directly as a `[[nodiscard]]` return value (`SNEK_STATUS_OK = 0` on success, moving value outputs into null-checked `out` parameters) so callers cannot reuse stale `snek_status`, skip checking errors, or receive `MaybeUninit::uninit()` opaque structs by value; remove `{lib}_status_holder()` (which always returns `NULL`) or implement thread-local holder tracking.
3. **Close Node, Kotlin `ReaderPump`, and `may-panic` API contract holes:**
   - **Node (`native.mjs`):** make composite `[Symbol.dispose]()` atomic (no half-moved `(HandleA, HandleB)` corruption), respect `types[of].is_copy` in `inputs().take()` (so passing an opaque `Copy` record `f(x, x)` works without destroying `x`), and eagerly reject `SharedArrayBuffer` in `api.view()`.
   - **Kotlin (`kotlin.rs` / `readers.kt`):** mark `ReaderPump`-owned `POLL`/`POP`/`HOLD`/`CLOSE` methods `internal` when `ffi.poll` is set so callers cannot bypass `ReaderPump` and steal wake tokens.
   - **`may-panic` auditability:** record `may-panic` (scoped per function where possible, not silently stripping `#![never_panics]` crate-wide with no record) in `api.json`, generated header comments, and `snek-ffi.json`.

Non-goals: redesigning `T_ref`/`T_mut`/`hold` handles or `Loan::View` aliasing (owned by [`ffi-opaque-borrows-and-view-aliasing.md`](/quest/m13/ffi-opaque-borrows-and-view-aliasing.md)), fixing Python `Value` alignment/`Exporter` (owned by [`harden-python-ffi-alignment-and-buffers.md`](/quest/m13/harden-python-ffi-alignment-and-buffers.md)), or touching React Native (removed by [`remove-react-native.md`](/quest/m13/remove-react-native.md)).

## Plan

Decided 2026-12-28 (maintainer, `/quest-plan`, PR `#659`):
- ✅ Make C/C++ header-vs-library skew a **hard link-time error** via an exported `{lib}_abi_{hash}` witness symbol referenced from header inline wrappers/static anchors (in addition to `{lib}_contract()`), AND compute the hash semantically over doc-stripped `Api` + layout/tag map + `lock::RULES` so editing doc comments does not churn ABI hashes while any real layout/ABI change always breaks the link (rejected: keeping `{lib}_contract()` as a prose comment in `header.rs:73-74`; hashing raw header text with doc comments).
- ✅ Make `snek_status` the direct `[[nodiscard]]` return value of checked C functions (always returning `0` on success and writing outputs into null-checked `out` pointers, never returning `MaybeUninit::uninit()` by value), and delete dead `{lib}_status_holder()` rather than keeping a stub that always returns `NULL` (rejected: keeping trailing `snek_status *` that writes nothing on success; keeping a dead `status_holder()` ABI symbol).

Implementation steps:

1. **Semantic ABI hash & link/load-time handshakes ([`snek-ffi/src/header.rs`](/snek-ffi/src/header.rs), [`snek-ffi/src/cpp.rs`](/snek-ffi/src/cpp.rs), [`snek-ffi/src/rattle.rs`](/snek-ffi/src/rattle.rs), [`snek-ffi/src/kotlin.rs`](/snek-ffi/src/kotlin.rs), [`snek-ffi/src/kotlin/runtime.kt`](/snek-ffi/src/kotlin/runtime.kt), [`snek-ffi/src/native/native.mjs`](/snek-ffi/src/native/native.mjs), [`mir2llvm/src/node.rs`](/mir2llvm/src/node.rs)):**
   - Compute a canonical 64-bit/128-bit SHA-256 ABI contract digest over the doc-stripped `Api`, layout/tag table, `lock::RULES`, and `snek/std.h` declarations.
   - **C / C++:** Emit an exported witness symbol `{lib}_abi_{hex}` in the compiled C library and reference it from `{lib}.h` / `{lib}.hpp` (link-time mismatch failure) alongside `{lib}_contract()`; add automatic once-per-process check in generated C++ wrappers.
   - **Kotlin:** Emit `Java_..._Native_contract() -> Long` in `rattle::jni()`, assert exact equality in `Native.init` immediately after `loadNative` (both JAR resource and `System.loadLibrary` fallback), and fail loud on unsupported/32-bit `os.arch` in `runtime.kt:19` instead of defaulting to `"x64"`.
   - **Node:** Emit `::contract` on the `NAME.node` addon, embed the hash in `index.json`, verify both hash and exact export set in `bindNative()`, and check `argc == COUNT` in `mir2llvm/src/node.rs` (`node.call.N`) returning a `TypeError` on wrong arity instead of padding `undefined`.

2. **Direct `[[nodiscard]] snek_status` C ABI & `may-panic` audit trail ([`snek-ffi/include/snek/std.h`](/snek-ffi/include/snek/std.h), [`snek-ffi/src/header.rs`](/snek-ffi/src/header.rs), [`snek-ffi/src/rattle/functions.rs`](/snek-ffi/src/rattle/functions.rs), [`snek-ffi/src/rattle/types.rs`](/snek-ffi/src/rattle/types.rs), [`snek-ffi/src/cpp.rs`](/snek-ffi/src/cpp.rs), [`snek-ffi/src/go.rs`](/snek-ffi/src/go.rs), [`snek-ffi/src/swift.rs`](/snek-ffi/src/swift.rs), [`snek-ffi/src/lock.rs`](/snek-ffi/src/lock.rs)):**
   - Change checked C exports to return `[[nodiscard]] snek_status` (`SNEK_STATUS_OK = 0` on success) and take a null-checked `out` pointer (returning an error status or failing closed on `out == NULL` before running Rattle code, and never returning `MaybeUninit::uninit()` structs by value). Update C++, Go, and Swift generated wrappers to match.
   - Remove `{lib}_status_holder()` from `header.rs`, `std.hpp`, and `rattle/ffi_runtime/src/call.rt` (unless a concrete thread-local holder implementation is needed).
   - Record `may_panic` (per function / library) in `api.json`, generated header comments, and `snek-ffi.json`, and keep `#![never_panics]` on non-panicking glue functions instead of dropping it silently for an entire multi-crate library.

3. **Fix Node runtime & Kotlin `ReaderPump` encapsulation ([`snek-ffi/src/native/native.mjs`](/snek-ffi/src/native/native.mjs), [`snek-ffi/src/kotlin.rs`](/snek-ffi/src/kotlin.rs), [`snek-ffi/src/kotlin/readers.kt`](/snek-ffi/src/kotlin/readers.kt)):**
   - In `native.mjs`: make composite `[Symbol.dispose]()` validate/reserve all member handles before freeing any (or mark each freed member moved individually so a failed `HandleB` cannot leave a half-dead composite live); honor `types[of].is_copy` in `inputs().take()` so opaque `Copy` values can be passed multiple times (`f(x, x)`) and are not consumed in `commit()`; reject `!(bytes.buffer instanceof ArrayBuffer)` eagerly in `view(bytes)`.
   - In `kotlin.rs`: when `ffi.poll` is configured, emit `POLL`, `POP`, `HOLD`, and `CLOSE` as `internal` on `Bindings` so callers must go through `ReaderPump` and cannot steal wake tokens.

4. **Verification (proven vs tested):**
   - **Proven:** Re-prove affected glue crates if C glue signatures change (`just mir --upload`). Rattle proves the glue MIR; C/C++/Kotlin/Node wrappers and handshakes are **tested only**.
   - **Tested only:** Add regression tests across `snek-ffi` suites covering: (a) C/C++ link failure when header contract hash differs from library, (b) Kotlin `Native.init` throwing on contract mismatch and unknown/32-bit `os.arch`, (c) Node `bindNative` throwing on contract/export skew, wrong `argc`, eager `SharedArrayBuffer`, `f(copy, copy)` reuse, and atomic composite disposal, (d) C checked calls always returning `SNEK_STATUS_OK (0)` and failing cleanly on null `out`, and (e) Kotlin `ReaderPump` methods inaccessible outside the package. Update [`docs/snek-ffi.md`](/docs/snek-ffi.md) for the direct `snek_status` return signature, removed `{lib}_status_holder()`, and link/load-time contract checks, file downstream migration issues in affected repos (`moq-dev/moq`, `moq-dev/kodecs`, `moq-dev/metrics`) per [`AGENTS.md`](/AGENTS.md), and run `just ci`.

## Related

- [Replace forgeable FFI borrow handles and close unchecked View aliasing across C, C++, Go, and Kotlin](/quest/m13/ffi-opaque-borrows-and-view-aliasing.md) - sibling `snek-ffi` handle/borrow hardening
- [Remove React Native target from snek ffi, snek c, and docs](/quest/m13/remove-react-native.md) - sibling target cleanup
- [Fail closed on snek release bump policy ceilings, archive attestation, and Rattle/FFI semver coverage](/quest/m20/fail-closed-release-policy-and-semver-coverage.md) - extends `api.json` across non-C callers

## Hosts

- linux - builds and tests C, C++, Go, Kotlin, Swift, Node FFI suites and `just ci`
