# [S] Refuse 16-byte enum tags cleanly in rattle-ir and mir2llvm

## Goal

Refuse 16-byte enum tags (`#[repr(u128)]` / `#[repr(i128)]`) cleanly in [`rattle-ir/src/layout.rs`](/rattle-ir/src/layout.rs) and [`mir2llvm/src/body.rs`](/mir2llvm/src/body.rs) (matching [`mir2llvm-tv/src/layout.rs`](/mir2llvm-tv/src/layout.rs), line 504) instead of shifting `1u128 << 128`, which panics in debug builds and wraps to `1` in release builds, silently collapsing discriminants to `0`.

Non-goals: adding 128-bit enum tag support to the backends, changing `rattle-lower`'s `NEEDS_64BIT` census rules (where `usize` switch keys are valid on 32-bit per [`rattle/stdlib32/narrow.patch`](/rattle/stdlib32/narrow.patch)), or restructuring `rattle-ir` AST node IDs (owned by [`rattle-ir-typed-invariants-and-ids.md`](/quest/m13/rattle-ir-typed-invariants-and-ids.md)).

## Plan

### Verified divergence

- [`rattle-ir/src/parse.rs`](/rattle-ir/src/parse.rs) (line 337) parses any `Int` (including `u128` / `i128`) into `repr.tag`.
- [`rattle-ir/src/layout.rs`](/rattle-ir/src/layout.rs) (lines 104–106, 286, 289, and 361–363) passes `size = 16` into `numbers(size) = 1 << (8 * size)` = `1u128 << 128`. Line 504 already guards `repr.valid` with `numbers(plan.size.min(8))`, and [`mir2llvm-tv/src/layout.rs`](/mir2llvm-tv/src/layout.rs) (lines 503–506) explicitly refuses `Some(it) if it.bits() > 64 => return Err(format!("{name} has a tag of 16 bytes"))`, but `rattle-ir/src/layout.rs` (shared by `mir2rs`, `mir2llvm`, and `mir2wasmgc`) has no such check.
- In debug builds this panics with shift overflow; in release builds `1u128 << 128` wraps to `1`, so `rem_euclid(1)` collapses every discriminant to `0`. For a single-variant `#[repr(u128)]` enum, `used.windows(2)` finds no duplicate, so `layout.tags` silently becomes `[Some(0)]` instead of `5` (and [`mir2llvm/src/body.rs`](/mir2llvm/src/body.rs), lines 1294–1295 and 1308, also computes `1u128 << (8 * size)` without guarding `size <= 8`, evaluating `modulus = 1` so `is_even` is trivially true modulo 1).

Minimal parseable MIR reproducer (requesting layout of `test::Tag128`):

```text
type test::Tag128 {
    variant()
    discriminants [5]
    tag u128
}
```

Expected results are listed outside the MIR so the fixture remains parseable.

- `mir2llvm-tv`: `Err("test::Tag128 has a tag of 16 bytes")`
- `rattle-ir` in a debug build: panic (`attempt to shift left with overflow: 1u128 << 128`)
- `rattle-ir` in a release build: silently assigns tag `0` instead of `5` (affects `mir2rs`, `mir2llvm`, and `mir2wasmgc`)

### Implementation

- In [`rattle-ir/src/layout.rs`](/rattle-ir/src/layout.rs):
  - In `aggregate` (before calling `plan` at line 497), reject `repr.tag` with `it.bits() > 64` with `Err(format!("the type {name} has a tag of 16 bytes"))`, matching [`mir2llvm-tv/src/layout.rs`](/mir2llvm-tv/src/layout.rs) (line 504).
  - Add `debug_assert!(size <= 8)` in `numbers(size)` (lines 104–106) so `1u128 << (8 * size)` can never shift by 128.
- In [`mir2llvm/src/body.rs`](/mir2llvm/src/body.rs) (`Body::variant`, lines 1284–1311):
  - Reject `size > 8` with `Err` before evaluating `1u128 << (8 * size)` so `mir2llvm` is defense-in-depth independent of `rattle-ir`.
- Add unit tests:
  - `rattle-ir` layout test parsing `type test::Tag128 { variant() discriminants [5] tag u128 }` (plus `tag i128` and 2-variant cases) and requesting layout, asserting `Err` containing `"tag of 16 bytes"`.
  - `mir2llvm` test asserting a `tag u128` enum is refused cleanly without panicking.
- **Proven vs tested:** Rattle proves 64-bit MIR; `rattle-ir`, `mir2llvm`, `mir2rs`, and `mir2wasmgc` are tested only (`mir2llvm-tv` SMT-validates pre-`opt` LLVM IR). Run `just ci` on `linux` or `macos`.

## Related

- [Make rattle-ir invariants unrepresentable, replace pointer maps with dense IDs, and centralize stdlib paths](/quest/m13/rattle-ir-typed-invariants-and-ids.md) - later `rattle-ir` AST/invariant cleanup gated on `mir2rs-on-rattle-ir`; this fix is independent and lands immediately

## Hosts

- linux - runs from unit MIR fixtures without Rattle, so `azure-arm`, `fedora`, or `desktop`
- macos - `mini`, for the same checks
