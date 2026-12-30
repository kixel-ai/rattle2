# [S] Support fixed-size arrays in snek js web bindings

## Goal

Close [#723](https://github.com/kixel-ai/snek/issues/723) (blocking 38 exports in `moq-dev/metrics#54` where `BlockHash { bytes: [u8; 32] }` sits inside an owned footer struct) so `snek js` ([`mir2llvm/src/web.rs`](/mir2llvm/src/web.rs)):

1. Never refuses an owned opaque handle or exported type simply because a private field inside it holds a fixed-size array `[T; N]`.
2. Cleanly binds fixed-size numeric arrays (`[u8; N]` and other fixed-width numeric `[T; N]` where supported by JS TypedArrays) when passed/returned directly or held as public fields of exported value structs, with explicit length validation and fail-closed refusal on unsupported element types or wrong lengths.

Non-goals: zero-copy mutable views into JS-owned fixed arrays without length checks, binding non-numeric/unsupported array elements silently, or weakening `mir2llvm-tv` web shim validation.

## Plan

Decided 2026-12-30 (maintainer, `/quest-plan` 24h PR audit):
- ✅ Unblock `moq-dev/metrics` (`#723`) directly in `m14` so crates holding fixed-size hashes/keys (`[u8; 32]`) do not have to deform their Rattle data structures into `(u128, u128)` pairs for `snek js` (rejected: leaving `[u8; N]` refused across web exports).

Implementation steps:

1. **Do not reject private fixed-array fields on opaque owned types (`mir2llvm/src/web.rs`, `rattle-lower`):**
   - Inspect [`mir2llvm/src/web.rs:261,605`](/mir2llvm/src/web.rs#L261) and `rattle-lower`'s `ExportSchema` (coordinating cleanly with [`web-on-rattle-lower-export-schema.md`](/quest/m9/web-on-rattle-lower-export-schema.md)) so private fields of opaque handles are never walked for JS marshaling when they are not exposed in any exported signature.
2. **Bind fixed-size byte/numeric arrays `[T; N]` in web shims and TypeScript/JS wrappers:**
   - Support `[u8; N]` (as `Uint8Array`, verifying `bytes.length === N` fail-closed on input and copying into/out of wasm linear memory) and fixed-width numeric `[T; N]` (consistent with [`js-typed-array-numeric-lists.md`](/quest/m14/js-typed-array-numeric-lists.md)) in `mir2llvm/src/web.rs`, `web.mjs`, and `snek-ts`.
   - Keep unsupported array element types refused by name at translation time, and extend [`mir2llvm/tests/web/translate.rs:470`](/mir2llvm/tests/web/translate.rs#L470) (replacing the old refusal test for `[u8; 4]` with positive round-trip coverage plus a negative test for an unsupported element type and wrong-length runtime input).
3. **Translation validation & verification (proven vs validated vs tested):**
   - **Proven:** unchanged 64-bit Rattle MIR proofs.
   - **SMT-validated:** `mir2llvm-tv` validates the generated wasm32 web export shims and 32-bit layouts for types containing `[u8; N]` / `[T; N]`.
   - **Tested only:** Node/Bun/browser web tests (`just llvm-web`), TypeScript typecheck, wrong-length negative controls, and `just ci`.

## Closes

- [Web bindings: accept types that hold a fixed-size array](https://github.com/kixel-ai/snek/issues/723)

## Related

- [Move mir2llvm::web onto ExportSchema and replace hardcoded JS crate renames](/quest/m9/web-on-rattle-lower-export-schema.md) - touches `mir2llvm/src/web.rs`
- [Harden web.mjs memory views, RegionPool, index.json verification, and stable snek-ts naming](/quest/m14/harden-web-runtime-views-and-ts-stability.md) - sibling web runtime hardening
- [Generalize snek js and Node numeric lists to JS TypedArrays](/quest/m14/js-typed-array-numeric-lists.md) - aligns TypedArray mapping for numeric elements
