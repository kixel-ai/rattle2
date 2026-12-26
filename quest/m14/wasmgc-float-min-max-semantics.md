# [S] Fix mir2wasmgc float min/max signed-zero ties

## Goal

Fix [`mir2wasmgc/src/ops.rs`](/mir2wasmgc/src/ops.rs) (lines 621–632) so `Binary::Min` / `Binary::Max` break `-0.0` vs `+0.0` ties in favor of the first operand, matching `mir2rs`, `mir2llvm`, `mir2llvm-tv`, and Rattle's MIR interpreter on both `f32` and `f64`.

Non-goals: changing float arithmetic modes outside `float_binary`, or altering `mir2rs` / `mir2llvm`.

## Plan

### Verified divergence

1. **`Binary::Min` / `Binary::Max` signed-zero tie-breaking:**
   - [`mir2wasmgc/src/ops.rs`](/mir2wasmgc/src/ops.rs) (lines 622–632) delegates non-NaN operands to WebAssembly `f32.min` / `f64.min` (`f32.max` / `f64.max`), which per WebAssembly Core Spec §4.3.3 return `-0.0` for `min(+0.0, -0.0)` and `+0.0` for `max(-0.0, +0.0)` regardless of operand order.
   - [`mir2rs-rt/src/rt.rs`](/mir2rs-rt/src/rt.rs) (lines 248–259), [`mir2llvm/src/code.rs`](/mir2llvm/src/code.rs) (lines 818–827), and [`mir2llvm-tv/src/source.rs`](/mir2llvm-tv/src/source.rs) (lines 943–956) all pick the first operand on equal values (`if a.is_nan() || b < a { b } else { a }` for `Min`, `if a.is_nan() || a < b { b } else { a }` for `Max`).
`Binary::Minimum` / `Binary::Maximum` is not a verified divergence for this backend. Rattle's plain `f32`/`f64` values owe a non-NaN proof ([`rattle/GUIDE.md`](/rattle/GUIDE.md) line 189), while `MaybeNan` does not expose NaN payload bits. MIR's `ChooseBits` path already canonicalizes a `MaybeNan` before it becomes a plain float in [`mir2wasmgc/src/body.rs`](/mir2wasmgc/src/body.rs) lines 1366–1372. The plan therefore leaves `Minimum` / `Maximum` unchanged and does not claim an observable payload mismatch.

Minimal Rattle reproducer:

```rust
pub fn min_zero_bits() -> u64 { (0.0_f64).min(-0.0_f64).to_bits() }
// mir2rs / mir2llvm / mir2llvm-tv / interpreter: 0x0000_0000_0000_0000 (+0.0)
// mir2wasmgc:                                    0x8000_0000_0000_0000 (-0.0)

pub fn max_zero_bits() -> u64 { (-0.0_f64).max(0.0_f64).to_bits() }
// mir2rs / mir2llvm / mir2llvm-tv / interpreter: 0x8000_0000_0000_0000 (-0.0)
// mir2wasmgc:                                    0x0000_0000_0000_0000 (+0.0)

```

### Implementation

- In [`mir2wasmgc/src/ops.rs`](/mir2wasmgc/src/ops.rs) (`float_binary`, lines 621–634):
  - Lower `Binary::Min` / `Binary::Max` directly via ordered comparison and `is_nan(a)`:
    - Hold `a` and `b` in locals.
    - Compute `is_better = own(I::F64Lt, I::F32Lt, b, a)` for `Min` (`b < a`, false when `b` is NaN or `a == b`) and `own(I::F64Lt, I::F32Lt, a, b)` for `Max` (`a < b`).
    - Compute `takes_second = op2(I::I32Or, is_nan(a), is_better)` and return `select(takes_second, b, a)`.
    - Verify all cases match `mir2rs` / `mir2llvm` / `mir2llvm-tv`: `(+0.0, -0.0) -> +0.0`, `(-0.0, +0.0) -> -0.0`, `(NaN, x) -> x`, `(x, NaN) -> x`, `(NaN, NaN) -> b`.
- Add differential parity tests in [`mir2wasmgc/tests/programs.rs`](/mir2wasmgc/tests/programs.rs) comparing `to_bits()` against `mir2rs` for both `f32` and `f64` across `(+0.0, -0.0)` and `(-0.0, +0.0)` in Node and Bun. Do not add a plain-float NaN reproducer because Rattle requires its plain float proof, and do not add a `MaybeNan` payload test because those bits are unspecified.
- **Proven vs tested:** Rattle proves 64-bit MIR and the non-NaN precondition for plain floats; `mir2wasmgc`, `mir2rs`, and JS/Wasm engines are tested only. Run `just ci` on `linux` or `macos`.

## Related

- [Wrap and verify MoQ's proven cores for the web](/quest/m14/web-cores.md) - shares the `mir2wasmgc` web backend and differential parity harness

## Hosts

- linux - runs from MIR unit/parity fixtures without Rattle, so `azure-arm`, `fedora`, or `desktop`
- macos - `mini`, for the same checks
