# [S] Refuse 16-byte enum tags in rattle-ir/mir2llvm and fix NEEDS_64BIT on usize switches

## Goal

Close two shared middle-end / LLVM soundness and classification divergences:
1. Refuse 16-byte enum tags (`#[repr(u128)]` / `#[repr(i128)]`) cleanly in [`rattle-ir/src/layout.rs`](/rattle-ir/src/layout.rs) and [`mir2llvm/src/body.rs`](/mir2llvm/src/body.rs) (matching [`mir2llvm-tv/src/layout.rs`](/mir2llvm-tv/src/layout.rs), line 504) instead of shifting `1u128 << 128` (which panics in debug builds and wraps to `1` in release builds, silently collapsing discriminants to `0`).
2. Fix `has_wide` in [`rattle-lower/src/mono/effects.rs`](/rattle-lower/src/mono/effects.rs) (lines 541–545) so `Statement::Switch` over `Type::Usize` with arm keys `>= 1 << 32` and `Operand::Move` scrutinees sets `EffectFlags::NEEDS_64BIT`.

Non-goals: adding 128-bit enum tag support to the backends, or restructuring `rattle-ir` AST node IDs (owned by [`rattle-ir-typed-invariants-and-ids.md`](/quest/m13/rattle-ir-typed-invariants-and-ids.md)).

## Plan

### Verified divergences

1. **16-byte enum tags (`repr.tag = Some(Int::U128 | Int::I128)`) shift-overflow `1u128 << 128`:**
   - [`rattle-ir/src/parse.rs`](/rattle-ir/src/parse.rs) (line 337) parses any `Int` (including `u128` / `i128`) into `repr.tag`.
   - [`rattle-ir/src/layout.rs`](/rattle-ir/src/layout.rs) (lines 104–106, 286, 289, and 361–363) passes `size = 16` into `numbers(size) = 1 << (8 * size)` = `1u128 << 128`. Notice line 504 already guards `repr.valid` with `numbers(plan.size.min(8))`, and [`mir2llvm-tv/src/layout.rs`](/mir2llvm-tv/src/layout.rs) (lines 503–506) explicitly refuses `Some(it) if it.bits() > 64 => return Err(format!("{name} has a tag of 16 bytes"))`, but `rattle-ir/src/layout.rs` (shared by `mir2rs`, `mir2llvm`, and `mir2wasmgc`) has no such check.
   - In debug builds this panics with shift overflow; in release builds `1u128 << 128` wraps to `1`, so `rem_euclid(1)` collapses every discriminant to `0`. For a single-variant `#[repr(u128)]` enum (`type E { variant() repr tag u128 discriminants [5] }`), `used.windows(2)` finds no duplicate, so `layout.tags` silently becomes `[Some(0)]` instead of `5` (and [`mir2llvm/src/body.rs`](/mir2llvm/src/body.rs), lines 1294–1295 and 1308, also computes `1u128 << (8 * size)` without guarding `size <= 8`, evaluating `modulus = 1` so `is_even` is trivially true modulo 1).

   Minimal MIR reproducer:

   ```text
   type test::Tag128 {
       variant()
       repr tag u128 discriminants [5]
   }
   // mir2llvm-tv:             Err("test::Tag128 has a tag of 16 bytes")
   // rattle-ir (debug build): panic (attempt to shift left with overflow: 1u128 << 128)
   // rattle-ir (release):     silently assigns tag 0 instead of 5 (affects mir2rs, mir2llvm, mir2wasmgc)
   ```

2. **`has_wide` omits `Type::Usize` and `Operand::Move` in `Statement::Switch`:**
   - [`rattle-lower/src/mono/effects.rs`](/rattle-lower/src/mono/effects.rs) (lines 532–539) flags `Operand::Constant` with `Type::Usize` (`>= 1 << 32`) and `Type::Isize` (`>= 1 << 31`) as `NEEDS_64BIT`.
   - Lines 541–545 only check `Statement::Switch(Operand::Copy(local), arms, _)` for `Some(Type::Isize)`, omitting `Some(Type::Usize)` arms `>= 1 << 32` and `Operand::Move(local)` scrutinees. A function containing `switch _1 { 4294967296 => { ... } otherwise => { ... } }` on `_1: usize` (which matches on 64-bit targets but is unreachable on 32-bit `mir2rs` at [`mir2rs/src/body.rs`](/mir2rs/src/body.rs), lines 384–403) is misclassified as 32-bit-safe (`!NEEDS_64BIT`).

   Minimal MIR reproducer:

   ```text
   fn test::wide_switch(_0: usize) -> u32 {
       switch _0 {
           4294967296 => { return 1:u32 }
           otherwise => { return 0:u32 }
       }
   }
   // 64-bit execution:              returns 1 for _0 = 2^32
   // 32-bit mir2rs:                 arm 2^32 is unreachable (usize fits in 32 bits)
   // rattle-lower EffectTable:      NEEDS_64BIT == false (should be true)
   ```

### Implementation

- In [`rattle-ir/src/layout.rs`](/rattle-ir/src/layout.rs):
  - In `aggregate` (before calling `plan` at line 497), reject `repr.tag` with `it.bits() > 64` with `Err(format!("the type {name} has a tag of 16 bytes"))`, matching [`mir2llvm-tv/src/layout.rs`](/mir2llvm-tv/src/layout.rs) (line 504).
  - Add `debug_assert!(size <= 8)` (or return a checked value) in `numbers(size)` (lines 104–106) so `1u128 << (8 * size)` can never shift by 128.
- In [`mir2llvm/src/body.rs`](/mir2llvm/src/body.rs) (`Body::variant`, lines 1284–1311):
  - Reject `size > 8` with `Err` before evaluating `1u128 << (8 * size)` so `mir2llvm` is defense-in-depth independent of `rattle-ir`.
- In [`rattle-lower/src/mono/effects.rs`](/rattle-lower/src/mono/effects.rs) (`has_wide`, lines 541–545):
  - Match `Statement::Switch(Operand::Copy(local) | Operand::Move(local), arms, _)` and flag `arms` keys `>= 1 << 31` for `Some(Type::Isize)` and `>= 1 << 32` for `Some(Type::Usize)` (also handling `Operand::Constant` if a switch ever scrutinizes a constant, already covered by lines 532–539).
- Add unit tests:
  - `rattle-ir` layout test asserting `repr tag u128` and `repr tag i128` (both 1-variant and 2-variant) return `Err` containing `"tag of 16 bytes"`.
  - `mir2llvm` test asserting a `repr tag u128` enum is refused cleanly without panicking.
  - [`rattle-lower/src/mono/effects/test.rs`](/rattle-lower/src/mono/effects/test.rs) cases in `a_number_that_needs_64_bits` for `usize` `switch` at `4294967295` (`NONE`), `4294967296` (`NEEDS_64BIT`), and `move _1` scrutinees on `isize`/`usize`.
- **Proven vs tested:** Rattle proves 64-bit MIR; `rattle-ir`, `rattle-lower`, `mir2llvm`, and `mir2rs` are tested only (`mir2llvm-tv` SMT-validates pre-`opt` LLVM IR). Run `just ci` on `linux` or `macos`.

## Related

- [Make rattle-ir invariants unrepresentable, replace pointer maps with dense IDs, and centralize stdlib paths](/quest/m13/rattle-ir-typed-invariants-and-ids.md) - later `rattle-ir` AST/invariant cleanup gated on `mir2rs-on-rattle-ir`; this fix is independent and lands immediately

## Hosts

- linux - runs from unit MIR fixtures without Rattle, so `azure-arm`, `fedora`, or `desktop`
- macos - `mini`, for the same checks
