# [S] Fix mir2wasmgc web.mjs and describe.rs rejecting NaN for MaybeNan floats

## Goal

Fix [`mir2wasmgc/src/describe.rs`](/mir2wasmgc/src/describe.rs) (lines 94–106 and 393–403), [`mir2wasmgc/src/typescript.rs`](/mir2wasmgc/src/typescript.rs) (line 25), [`mir2wasmgc/web.mjs`](/mir2wasmgc/web.mjs) (lines 10, 98, and 127), and [`mir2wasmgc/tests/replay.mjs`](/mir2wasmgc/tests/replay.mjs) (lines 98 and 180) so `MaybeNan<f32>` / `MaybeNan<f64>` accept `NaN` across the JS/WasmGC binding (matching `mir2rs`, `mir2llvm`, `mir2wasmgc`'s Wasm core, and Rattle's MIR interpreter) while proven non-NaN `f32`/`f64` parameters continue rejecting `NaN`.

Non-goals: adding `char` export support (currently excluded before description generation at [`rattle-ir/src/surface.rs`](/rattle-ir/src/surface.rs) line 212 and [`mir2llvm/src/crossing.rs`](/mir2llvm/src/crossing.rs) line 630), or changing the higher-level TypeScript `Api` / `.d.ts` wrapper (owned by [`web-cores.md`](/quest/m14/web-cores.md)).

## Plan

### Verified divergence

- [`mir2wasmgc/src/describe.rs`](/mir2wasmgc/src/describe.rs) (lines 393–403) collapses `Surface::MaybeNan` into the same `Is::Single` / `Is::Double` tags as proven non-NaN `Surface::Float`. (Note that real crates already export `MaybeNan`: [`rattle/comb/src/main.rt`](/rattle/comb/src/main.rt) line 63 exports `MaybeNan<f32>`.)
- [`mir2wasmgc/web.mjs`](/mir2wasmgc/web.mjs) (line 127) enforces `!Number.isNaN(value)` on every `"single"` and `"double"` argument, throwing `TypeError("invalid scalar")` when JS passes `NaN` to a `MaybeNan` export — even though [`mir2wasmgc/src/shape.rs`](/mir2wasmgc/src/shape.rs) (line 36), [`mir2wasmgc/src/body.rs`](/mir2wasmgc/src/body.rs) (line 1368), `mir2rs`, `mir2llvm`, and the interpreter explicitly allow `NaN` for `MaybeNan`.

The guard remains correct for plain `Surface::Float` exports because Rattle requires every plain `f32`/`f64` result to carry a non-NaN proof ([`rattle/GUIDE.md`](/rattle/GUIDE.md) line 189). `MaybeNan` is the boundary type for values that may be NaN, so it receives separate descriptor tags instead of weakening the plain-float guard.

Minimal Rattle reproducer:

```rust
pub fn is_maybe_nan(x: MaybeNan<f64>) -> bool { x.is_nan() }
// mir2rs / mir2llvm / interpreter: is_maybe_nan(f64::NAN) == true
// mir2wasmgc web.mjs:              throws TypeError("invalid scalar") for NaN
```

### Implementation

- **Descriptor schema (`index.json` is private to a matched `web.mjs` build per [`mir2wasmgc/web.mjs`](/mir2wasmgc/web.mjs) line 1):**
  - Decided: ✅ add flat `Is::MaybeSingle` and `Is::MaybeDouble` variants with explicit `#[serde(rename = "maybe_single")]` / `#[serde(rename = "maybe_double")]` (note `Is` uses `#[serde(rename_all = "lowercase")]`, so explicit `#[serde(rename = ...)]` is required to emit snake_case names) (rejected: dropping `!Number.isNaN` on `"single"`/`"double"`, which would let JS violate Rattle's non-NaN precondition on proven `f32`/`f64`; rejected: nested `{ float: [bits, allowNan] }` objects, which add churn across `web.mjs` and `replay.mjs`).
- In [`mir2wasmgc/src/describe.rs`](/mir2wasmgc/src/describe.rs) (lines 94–106 and 393–403):
  - Emit `Is::MaybeSingle` (`"maybe_single"`) for `Surface::MaybeNan(Format::F32)` and `Is::MaybeDouble` (`"maybe_double"`) for `Surface::MaybeNan(Format::F64)`, keeping `Is::Single` / `Is::Double` for proven non-NaN `Surface::Float` / `Surface::Scalar`.
- In [`mir2wasmgc/src/typescript.rs`](/mir2wasmgc/src/typescript.rs) (line 25):
  - Map `Is::MaybeSingle | Is::MaybeDouble => Type::Number` alongside `Is::Single | Is::Double`.
- In [`mir2wasmgc/web.mjs`](/mir2wasmgc/web.mjs) (lines 10, 98, and 127):
  - Include `"maybe_single"` and `"maybe_double"` in `fn.scalars` (line 10), `wrap` (line 98), and `scalar` (line 127), accepting `typeof value === "number"` including `NaN` for `"maybe_single"` / `"maybe_double"` while keeping `!Number.isNaN(value)` for `"single"` / `"double"`.
- In [`mir2wasmgc/tests/replay.mjs`](/mir2wasmgc/tests/replay.mjs) (lines 98–103 and 180–185):
  - Handle `"maybe_single"` alongside `"single"` and `"maybe_double"` alongside `"double"` in both `take` and `show` so existing `comb` replay tests keep matching the interpreter.
- Add end-to-end JS/Wasm tests in [`mir2wasmgc/tests/web.rs`](/mir2wasmgc/tests/web.rs) and [`mir2wasmgc/tests/web.mjs`](/mir2wasmgc/tests/web.mjs) covering `MaybeNan<f32>` / `MaybeNan<f64>` accepting and returning `NaN`, and proven non-NaN `f32` / `f64` still throwing `TypeError("invalid scalar")` on `NaN`.
- **Proven vs tested:** Rattle proves 64-bit MIR; `mir2wasmgc`, `describe.rs`, `web.mjs`, `replay.mjs`, and JS/Wasm engines are tested only. Run `just ci` on `linux` or `macos`.

## Related

- [Wrap and verify MoQ's proven cores for the web](/quest/m14/web-cores.md) - caller-facing TypeScript wrapper consumes `Description` / `web.mjs`

## Hosts

- linux - runs from MIR unit/web fixtures without Rattle, so `azure-arm`, `fedora`, or `desktop`
- macos - `mini`, for the same checks
