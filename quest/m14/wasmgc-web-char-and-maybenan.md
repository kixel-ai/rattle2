# [S] Fix mir2wasmgc web.mjs and describe.rs handling of char and MaybeNan

## Goal

Fix [`mir2wasmgc/src/describe.rs`](/mir2wasmgc/src/describe.rs) (lines 392–403) and [`mir2wasmgc/web.mjs`](/mir2wasmgc/web.mjs) (lines 10, 46–57, and 70–84) so `char` (`Is::Character`) and `MaybeNan<f32>` / `MaybeNan<f64>` cross the JS/WasmGC binding without throwing `TypeError("invalid scalar")` or returning opaque handles, matching `mir2rs`, `mir2llvm`, `mir2wasmgc`'s Wasm core, and Rattle's MIR interpreter.

Non-goals: changing the higher-level TypeScript `Api` / `.d.ts` wrapper (owned by [`web-cores.md`](/quest/m14/web-cores.md)), or allowing `NaN` into proven non-NaN `f32`/`f64` parameters.

## Plan

### Verified divergence

1. **`char` (`Is::Character`) is unusable through `web.mjs`:**
   - [`mir2wasmgc/src/describe.rs`](/mir2wasmgc/src/describe.rs) (line 392) serializes `char` as `"character"` (`Is::Character`).
   - [`mir2wasmgc/web.mjs`](/mir2wasmgc/web.mjs) omits `"character"` from `fn.scalars` (line 10), `wrap` (lines 46–57), and `scalar` (lines 70–84). Passing any JS value as a `char` argument falls into line 83 (`typeof t === "string" && t !== "hidden"`) and throws `TypeError("invalid scalar")`, while returning a `char` wraps it in an opaque frozen handle object `{}` that cannot even be passed back in.
   - `mir2rs`, `mir2llvm`, the WasmGC core itself (`char` lowered as `u32` Unicode scalar), and Rattle's interpreter all accept and return `char`.
2. **`MaybeNan<f32>` / `MaybeNan<f64>` rejects `NaN` in `web.mjs`:**
   - [`mir2wasmgc/src/describe.rs`](/mir2wasmgc/src/describe.rs) (lines 393–403) collapses `Surface::MaybeNan` into the same `Is::Single` / `Is::Double` tags as proven non-NaN `Surface::Float`.
   - [`mir2wasmgc/web.mjs`](/mir2wasmgc/web.mjs) (line 72) enforces `!Number.isNaN(value)` on every `"single"` and `"double"` argument, throwing `TypeError("invalid scalar")` when JS passes `NaN` to a `MaybeNan` export — even though [`mir2wasmgc/src/shape.rs`](/mir2wasmgc/src/shape.rs) (line 36), [`mir2wasmgc/src/body.rs`](/mir2wasmgc/src/body.rs) (line 1368), `mir2rs`, `mir2llvm`, and the interpreter explicitly allow `NaN` for `MaybeNan`.

Minimal Rattle reproducer:

```rust
pub fn echo_char(c: char) -> char { c }
// mir2rs / mir2llvm / interpreter: echo_char('a') == 'a'
// mir2wasmgc web.mjs:              throws TypeError("invalid scalar") on input;
//                                  returning 'a' yields opaque frozen `{}` handle

pub fn is_maybe_nan(x: MaybeNan<f64>) -> bool { x.is_nan() }
// mir2rs / mir2llvm / interpreter: is_maybe_nan(f64::NAN) == true
// mir2wasmgc web.mjs:              throws TypeError("invalid scalar") for NaN
```

### Implementation

- In [`mir2wasmgc/src/describe.rs`](/mir2wasmgc/src/describe.rs) (lines 94–106 and 392–403):
  - Add distinct `Is::MaybeSingle` / `Is::MaybeDouble` variants (serialized as `"maybe_single"` / `"maybe_double"`) for `Surface::MaybeNan` so `Is::Single` / `Is::Double` remain strictly non-NaN.
- In [`mir2wasmgc/web.mjs`](/mir2wasmgc/web.mjs) (lines 10, 46–57, and 70–84):
  - Add `"character"`, `"maybe_single"`, and `"maybe_double"` to `fn.scalars` (line 10), `wrap`, and `scalar`.
  - For `"maybe_single"` / `"maybe_double"`: accept `typeof value === "number"` including `NaN` (while keeping `!Number.isNaN(value)` for `"single"` / `"double"` so proven non-NaN `f32`/`f64` contracts remain enforced at the JS boundary).
  - For `"character"`: validate Unicode scalar range (`0..=0x10FFFF` excluding UTF-16 surrogates `0xD800..=0xDFFF`) using the JS representation picked under `## Waiting`.
- Add end-to-end JS/Wasm tests in [`mir2wasmgc/tests/web.rs`](/mir2wasmgc/tests/web.rs) and [`mir2wasmgc/tests/web.mjs`](/mir2wasmgc/tests/web.mjs) covering `char` round-trips (ASCII and astral planes like `U+1F600`), rejection of surrogates / invalid inputs, `MaybeNan` accepting `NaN` and returning `NaN`, and proven non-NaN `f32`/`f64` still rejecting `NaN`.
- **Proven vs tested:** Rattle proves 64-bit MIR; `mir2wasmgc`, `describe.rs`, `web.mjs`, and JS/Wasm engines are tested only. Run `just ci` on `linux` or `macos`.

## Waiting

- Maintainer: How should `mir2wasmgc/web.mjs` represent Rattle `char` (`"character"`) values in JavaScript?
  - Single-codepoint JavaScript `string` (Recommended) - converts via `String.fromCodePoint` / `codePointAt(0)` and requires `typeof value === "string"` with exact single-scalar length (`value.length === (cp > 0xffff ? 2 : 1)`) and non-surrogate check, matching JS/TS ergonomics without conflating `char` with `u32`
  - Validated Unicode scalar `number` (`0..=0x10FFFF`, excluding `0xD800..=0xDFFF`) - avoids string allocation and matches Wasm's raw `i32` codepoint directly, leaving string conversion to higher-level wrappers

## Related

- [Wrap and verify MoQ's proven cores for the web](/quest/m14/web-cores.md) - caller-facing TypeScript wrapper consumes `Description` / `web.mjs`

## Hosts

- linux - runs from MIR unit/web fixtures without Rattle, so `azure-arm`, `fedora`, or `desktop`
- macos - `mini`, for the same checks
