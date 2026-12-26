# [S] Fix WasmGC Region element-stride mismatch and add wasm/json ABI contract check

## Goal

Fix [`mir2wasmgc/web.mjs`](/mir2wasmgc/web.mjs) so lent slices of multi-byte elements (`&[u16]`, `&[u32]`, `&[u64]`, `&[i16]`, `&[i32]`, `&[i64]`, `&[f32]`, `&[f64]`) validate alignment and whole-element byte lengths using `memories[lent].linear` and pass element counts rather than raw byte lengths to Wasm, add an explicit ABI contract digest check between `index.wasm` and `index.json` at `instantiate()` time, and fix the LF-only `wasm-opt --version` check in [`mir2wasmgc/src/package.rs`](/mir2wasmgc/src/package.rs) on Windows.

Non-goals: redesigning `RegionPool` or zero-copy diagnostics (owned by [`wasmgc-zero-copy-diagnostics.md`](/quest/m14/wasmgc-zero-copy-diagnostics.md)), changing subtype-struct enum encoding, or adding non-scalar lent slices.

## Plan

### Verified defects

1. **Out-of-bounds memory access and broken overlap check for non-byte lent slices:**
   - [`mir2wasmgc/web.mjs`](/mir2wasmgc/web.mjs) (lines 33–53 `region()`, lines 162–176 `argument()`) measures `Region.length` strictly in **bytes** (`end = at + length`, `new Uint8Array(own.memory.buffer, at, length)`), checks mutable-borrow overlap on byte range `[at, at + length)`, and returns `[at, length]` directly to Wasm without ever reading `memories[lent].linear` (which [`mir2wasmgc/src/describe.rs`](/mir2wasmgc/src/describe.rs), lines 216 and 460–472, already populates with `crate::memory::size(leaf)` = `1 | 2 | 4 | 8` for every lent slice in hybrid mode).
   - [`mir2wasmgc/src/host.rs`](/mir2wasmgc/src/host.rs) (lines 326–369, `Entry::shell`) interprets the second argument as **element count** (allocating `ArrayNewDefault(array, length)`, calling `copy_linear` for `length` elements, and constructing the Rattle slice with `.len() == length`).
   - Passing a 16-byte `Region` to a function taking `&[u32]` or `&mut [u32]` tells Wasm the slice has 16 `u32` elements = **64 bytes**: Wasm reads/writes 48 bytes past the end of the `Region`, silently bypassing the JS overlap guard (`[at, at + 16)` vs neighboring mutable `Region`) and reading/corrupting adjacent allocations. Furthermore, `web.mjs` never checks `at % stride === 0` or `length % stride === 0`, allowing misaligned or partial-element slices into Rattle code whose proofs assume aligned `&[T]`.
2. **No ABI/build contract check between `index.wasm` and `index.json`:**
   - Unlike C, C++, Go, and Swift (`PREFIX_CONTRACT` / `PREFIX_contract()`), [`mir2wasmgc/web.mjs`](/mir2wasmgc/web.mjs) (lines 3–13, `instantiate(wasm, json)`) accepts any pair of `index.wasm` and `index.json` without verifying they came from the same build.
   - Because [`mir2wasmgc/src/describe.rs`](/mir2wasmgc/src/describe.rs) (line 168) assigns internal helper exports positional names (`$0`, `$1`, `$2`, ...), a stale `index.json` paired with a rebuilt `index.wasm` silently calls the wrong load/store/alloc export or misinterprets handle types.
3. **Windows CRLF failure on `wasm-opt --version`:**
   - [`mir2wasmgc/src/package.rs`](/mir2wasmgc/src/package.rs) (line 24) checks `version.stdout != b"wasm-opt version 133\n"`. On Windows, `wasm-opt` prints `\r\n`, failing every `snek js` packaging run even with exact version 133 installed.

### Implementation

- **Element-stride validation & conversion ([`mir2wasmgc/web.mjs`](/mir2wasmgc/web.mjs), lines 162–176; [`mir2wasmgc/src/host.rs`](/mir2wasmgc/src/host.rs), lines 326–369):**
  - In `web.mjs::argument`, when `lent !== null`:
    - Read `const stride = memories[lent]?.linear;` and fail closed (`TypeError`) if `!Number.isInteger(stride) || stride < 1`.
    - Validate `at % stride === 0` (throwing `RangeError("region offset is not aligned to element size")`) and `length % stride === 0` (throwing `RangeError("region byte length is not a multiple of element size")`), including when `length === 0` so empty `&[T]` slices stay properly aligned.
    - Return `[at, length / stride]` so Wasm receives the true element count matching `[at, at + length)` checked by the overlap guard.
  - As defense-in-depth in [`mir2wasmgc/src/host.rs`](/mir2wasmgc/src/host.rs) (`Entry::shell`, lines 326–369), compute the compile-time element byte stride from `Lead::Linear(leaf)` directly (or from `Shape::Leaf(leaf)` of `element(emitter, vars[0])?` in the hybrid `Lead::Elements` arm) using [`crate::memory::size(leaf)`](/mir2wasmgc/src/memory.rs) (line 1674), and emit a constant upper-bound guard `I32GtU(length, Expr::I32((i32::MAX as u32 / stride) as i32))` alongside `I32LtS(length, 0)` in `checks` so linear byte offsets cannot wrap even if Wasm is called directly without `web.mjs`.
- **Wasm/JSON ABI contract check ([`mir2wasmgc/src/describe.rs`](/mir2wasmgc/src/describe.rs), [`mir2wasmgc/src/package.rs`](/mir2wasmgc/src/package.rs), [`mir2wasmgc/web.mjs`](/mir2wasmgc/web.mjs)):**
  - Include `"schema": 1` and a deterministic 64-bit contract digest `"contract": "<16-hex>"` (SHA-256 prefix over the serialized `Description` JSON before adding `"contract"`, or canonical export/type/memory table) in `index.json`, and export an immutable `i64` global named `"contract"` with the same digest from `index.wasm` (matching existing immutable global export `own.heap.value` in [`mir2wasmgc/web.mjs`](/mir2wasmgc/web.mjs), line 27).
  - In `web.mjs::instantiate(wasm, json)`, assert `schema === 1` and that `BigInt.asUintN(64, own.contract.value)` matches `BigInt("0x" + contract)`, throwing an explicit `Error("index.wasm and index.json ABI contract mismatch")` otherwise.
- **Line-ending-agnostic `wasm-opt` check ([`mir2wasmgc/src/package.rs`](/mir2wasmgc/src/package.rs), line 24):**
  - Compare `std::str::from_utf8(&version.stdout).map(str::trim) == Ok("wasm-opt version 133")` instead of raw `\n` bytes.
- **Tests:**
  - Add JS/WasmGC tests in [`mir2wasmgc/tests/web.mjs`](/mir2wasmgc/tests/web.mjs) / [`mir2wasmgc/tests/web.rs`](/mir2wasmgc/tests/web.rs) calling exported functions taking `&[u16]`, `&[u32]`, `&mut [u32]`, `&[u64]`, and `&[f64]` with a `Region`, verifying:
    - exact element counts and values (no out-of-bounds read/write into an adjacent canary `Region`);
    - unaligned offset (`offset = 2` for `&[u32]`) throws `RangeError`;
    - non-multiple byte length (`length = 6` for `&[u32]`) throws `RangeError`;
    - overlapping `&mut [u32]` regions throw `TypeError`.
  - Add a negative test mutating `contract` or `schema` in `index.json` (and swapping two modules' `index.wasm`/`index.json`) and asserting `instantiate()` throws loudly.
  - Add a unit test for `wasm-opt` version line parsing covering `\n` and `\r\n`.
- **Proven vs tested:** Rattle proves 64-bit MIR; `mir2wasmgc`, `web.mjs`, and JS/WasmGC engines (Node/V8, Chromium) are **tested** only.

## Related

- [Wrap and verify MoQ's proven cores for the web](/quest/m14/web-cores.md) - exercises `mir2wasmgc` and `web.mjs` on MoQ cores
- [Add zero-copy diagnostics and WebCodecs RegionPool to mir2wasmgc](/quest/m14/wasmgc-zero-copy-diagnostics.md) - extends `web.mjs` `Region` APIs on top of corrected stride/alignment checks

## Hosts

- linux - runs `mir2wasmgc` Rust + Node/WasmGC tests and `just ci`
- macos - `mini`, for the same checks
