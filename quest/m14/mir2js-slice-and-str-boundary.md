# [S] Close mir2js slice aliasing, nested-borrow overlap, and &str mutability holes

## Goal

Close the remaining `mir2js` JavaScript boundary soundness gaps left after [PR #367](https://github.com/kixel-ai/rattle2/pull/367) so `mir2js` upholds Rattle's `&mut` exclusivity and UTF-8 invariants ahead of the `m14` web-backend pick (continuing the settled 2026-12-25 `web-boundary-soundness` decision): reject calls that alias a slice or `&str` with a `&mut` `Vec`/`String`, detect arbitrarily nested `Vec`/`String` borrow overlap in `overlaps()`, and type `&str` byte blocks as read-only so TypeScript rejects mutating a `RattleString`'s bytes through `RattleString_as_str`.

Non-goals: picking between `mir2wasmgc` and `mir2js` (owned by [`mir2js-collections-and-moq.md`](/quest/m14/mir2js-collections-and-moq.md)), changing the 3-part `(block, start, length)` wire/JS calling convention for slices or `&str`, or copying bytes inside `RattleString_as_str`.

## Plan

Culprit PR: [PR #367](https://github.com/kixel-ai/rattle2/pull/367) (follow-up [#370](https://github.com/kixel-ai/rattle2/issues/370)).

Follows the settled 2026-12-25 decision from `web-boundary-soundness` (`debc9c3e`): fix boundary soundness holes on `mir2js` now rather than deferring behind the `m14` web-backend pick, so whichever backend wins starts sound.

Implementation:

- **Check slice/`&str` backing blocks against `&mut` borrows ([`mir2js/src/shell.rs`](/mir2js/src/shell.rs), [`mir2js/runtime/rs/values.ts`](/mir2js/runtime/rs/values.ts)):**
  - In [`mir2js/src/shell.rs`](/mir2js/src/shell.rs), track `Structure::Slice` and `Structure::Text` parameters explicitly (instead of emitting them only as opaque `Piece::Part` tuples) so wrappers that take at least one `&mut` `Vec`/`String` also emit a runtime overlap check comparing each slice/`&str` parameter's backing `Block` against every `&mut` borrow's `Place` (checking the `&mut` `Place`'s header and backing block tree before MIR code runs).
  - Keep zero extra checks on exports with no `&mut` `Vec`/`String` borrow.
- **Detect arbitrarily nested `Vec`/`String` borrow overlap ([`mir2js/runtime/rs/values.ts`](/mir2js/runtime/rs/values.ts)):**
  - Generalize `overlaps()` (and the new slice-block check helper exported alongside `apart()`) in [`mir2js/runtime/rs/values.ts`](/mir2js/runtime/rs/values.ts) so nested containers deeper than one level (such as `&mut Vec<Vec<Vec<u8>>>` paired with a borrowed `&Vec<u8>` or `&[u8]` inside it) are rejected deterministically instead of passing depth-1 header comparisons.
- **Type `&str` byte blocks read-only ([`mir2js/src/shell.rs`](/mir2js/src/shell.rs), [`mir2js/runtime/rs/values.ts`](/mir2js/runtime/rs/values.ts)):**
  - Export a read-only bytes type alias (e.g. `ReadonlyBytes = Omit<Readonly<Uint8Array>, "set" | "fill" | "copyWithin" | "reverse" | "sort">`, which remains assignable from `Uint8Array` so existing callers like `RattleString_push_str(text, Uint8Array.from(...), ...)` and `...RattleString_as_str(text)` keep working) and use it for the byte-block part of `Structure::Text` (`&str`) parameters and return tuples (including `RattleString_as_str`), so TypeScript rejects `block[0] = 255`, `block.set(...)`, and `block.fill(...)`.
  - Keep [`mir2js/tests/text.mjs`](/mir2js/tests/text.mjs) working unchanged.
- **Update tests and docs ([`mir2js/tests/packages.ts`](/mir2js/tests/packages.ts), [`mir2js/tests/library.rs`](/mir2js/tests/library.rs), [`README.md`](/README.md)):**
  - Update [`mir2js/tests/packages.ts`](/mir2js/tests/packages.ts) (`Vec_Sample_extend(all, ...Vec_Sample_as_slice(all))`) to extend from a distinct `Vec`, and add negative tests confirming:
    - `std.Vec_u8_extend(v, ...std.Vec_u8_as_slice(v))` and `boundary.Vec_Sample_extend(all, ...boundary.Vec_Sample_as_slice(all))` throw before mutating.
    - A depth-2+ nested borrow (`&mut Vec<Vec<Vec<u8>>>` with an inner `&Vec<u8>` or `&[u8]`) throws.
    - Writing to the byte block returned by `std.RattleString_as_str(text)` (`block[0] = 255` and `block.fill(255)`) is rejected by TypeScript (`@ts-expect-error` in `mistakes` in [`mir2js/tests/packages.ts`](/mir2js/tests/packages.ts)).
  - Update [`README.md`](/README.md) (`Rattle's values in JavaScript`, or its split counterpart if [PR #344](https://github.com/kixel-ai/rattle2/pull/344) has landed) to state accurately that slice/`&str` aliasing and nested borrows are runtime-checked, while `&str` byte mutability is rejected by TypeScript (since JavaScript forbids `Object.freeze` on typed arrays, untyped JS callers or casts can still mutate a `&str`'s `Uint8Array`).
- **Verification (proven vs tested):**
  - **Proven:** only input Rattle MIR. **Tested only:** `mir2js`, its TypeScript runtime, and Node/Bun/Chromium test runs.
  - Run `cargo test -p mir2js` (covering Node, Bun, Chromium, and `tsc` on `packages.ts` `mistakes`) and `just ci`.

## Closes

- [#370](https://github.com/kixel-ai/rattle2/issues/370)

## Related

- [Wrap and verify MoQ's proven cores for the web](/quest/m14/mir2js-collections-and-moq.md) - web-backend pick and final `moq/js` parity

## Hosts

- linux - runs from fetched MIR on `azure-arm`, `fedora`, or `desktop`
- macos - `mini`, for the same checks
