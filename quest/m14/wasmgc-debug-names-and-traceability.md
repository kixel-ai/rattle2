# [M] Add WasmGC debug name sections, source map sidecar, pointer-class dump, and rich web.mjs errors

## Goal

Give [`mir2wasmgc`](/mir2wasmgc) and `snek js` an opt-in `--debug` traceability mode (full Wasm `name` sections for functions, locals, GC types, and GC fields preserved through `wasm-opt -g`, plus a deterministic `index.map.json` rebuilt from the shipped `index.wasm` — providing function-level mapping at `-O3` and exact statement-level bytecode offset mapping under `--debug --no-opt`), add `snek js --dump-vars` to explain why each pointer landed in linear vs GC memory, and enrich [`mir2wasmgc/web.mjs`](/mir2wasmgc/web.mjs) runtime boundary validation errors with concrete export, parameter, and type names.

Non-goals: changing production (`--debug` off) Wasm binary size or `-O3` codegen, modifying Rattle's MIR or compiler, eliminating host→GC slice copies or adding `RegionPool` (owned by [`wasmgc-zero-copy-diagnostics.md`](/quest/m14/wasmgc-zero-copy-diagnostics.md)), or fixing `MaybeNan` float validation (owned by [`wasmgc-web-maybenan.md`](/quest/m14/wasmgc-web-maybenan.md)).

## Plan

Decided 2026-12-26:
- ✅ Keep `--debug` strictly opt-in (default off) so production `snek js` `.wasm` bundles pay zero size overhead while developers and agents debugging a Wasm trap or miscompilation get readable stack traces, locals, GC type/field names, and `.rt` source locations in one flag (rejected: always embedding `name` sections in production bundles).
- ✅ Never emit stale pre-`wasm-opt` instruction offsets in `index.map.json`: under `--debug` (optimized with `wasm-opt -O3 -g`), rebuild the function table in `index.map.json` post-`wasm-opt` from the final `index.wasm`'s `name` section and explicitly omit per-statement bytecode offsets (`"statement_offsets": "omitted_after_wasm_opt"`), while under `--debug --no-opt` (skipping `wasm-opt`), emit exact per-statement bytecode offset ranges (`"statement_offsets": "exact"`) straight from the raw encoder (rejected: writing pre-`wasm-opt` offsets into an `-O3`-rewritten module's map, which maps traps to wrong statements; rejected: building a full DWARF5-in-Wasm encoder in v1).
- ✅ Keep `web.mjs` boundary error enrichment lightweight by formatting with the export/type/field names already present in `index.json` (plus optional parameter names in `Description` where missing), paying zero runtime cost on the non-error hot path (rejected: keeping opaque `"wrong handle type"` / `"integer out of range"` / `"wrong aggregate fields"` strings).

### Full Wasm `name` section & `wasm-opt -g` preservation

- **[`mir2wasmgc/src/config.rs`](/mir2wasmgc/src/config.rs) (line 413) & [`mir2wasmgc/src/package.rs`](/mir2wasmgc/src/package.rs) (lines 6–51):**
  - Introduce `PackageOptions { debug: bool, no_opt: bool, dump_vars: bool, ... }` (compatible with sibling flags in [`minimal-mir-reproducer-export.md`](/quest/m13/minimal-mir-reproducer-export.md) and [`wasmgc-zero-copy-diagnostics.md`](/quest/m14/wasmgc-zero-copy-diagnostics.md)) and thread `has_names: options.debug` into `config::web(...)` instead of hardcoding `has_names: false`.
  - When `options.debug` is true and `options.no_opt` is false, pass `-g` to `wasm-opt` so Binaryen preserves the custom `name` section instead of stripping it during `-O3`. When `options.no_opt` is true, skip `wasm-opt` and write the unoptimized Wasm directly to `index.wasm` (preserving exact raw bytecode offsets).
- **[`mir2wasmgc/src/module.rs`](/mir2wasmgc/src/module.rs) (lines 304–395):**
  - Extend `NameSection` emission when `has_names` is true beyond `section.functions(&names)`:
    - Emit **function names** (annotating folded equivalence classes when multiple monomorphizations share one Wasm function, e.g. `foo (+2 folded)` with every folded path listed in `index.map.json`).
    - Emit **local names** (`section.locals(...)`, carrying parameter names from `Lines`/`Interface` and MIR local indices `_0`, `_1`, `s2`, etc.).
    - Emit **GC struct/array type names** (`section.types(...)`) and **GC struct field names** (`section.fields(...)`, resolving real `.rt` field names from `Interface` shapes where available instead of bare indices).

### Deterministic `index.map.json` source map & `--dump-vars`

- **[`mir2wasmgc/src/body.rs`](/mir2wasmgc/src/body.rs), [`mir2wasmgc/src/module.rs`](/mir2wasmgc/src/module.rs), [`mir2wasmgc/src/package.rs`](/mir2wasmgc/src/package.rs), and [`snek/src/js.rs`](/snek/src/js.rs):**
  - Record each emitted MIR statement index and its raw Wasm instruction offset range in `Function` when `debug` is enabled; resolve `.rt` `file:line` opportunistically via `Lines::read(crate_folder)` (gracefully omitting `.rt` lines when `lines.sha256` is absent).
  - Write `out.join("index.map.json")` in `--debug` mode, guaranteed consistent with the final shipped `index.wasm`:
    - **With `--debug` (default `-O3` + `wasm-opt -g`):** re-parse the final post-`wasm-opt` `index.wasm`'s `name` and export sections via `wasmparser` to emit exact post-opt Wasm function indices -> export name, all folded MIR paths, `.rt` file, and `.rt` function-start line, with `"optimized": true`, `"statement_offsets": "omitted_after_wasm_opt"`, and no stale pre-opt instruction offsets.
    - **With `--debug --no-opt` (unoptimized `index.wasm`):** emit exact function indices plus per-statement bytecode offset ranges (`"optimized": false`, `"statement_offsets": "exact"`, `statements: [{ mir_index, wasm_offset, wasm_len, rt_line }]`) so any unoptimized Wasm trap offset resolves directly to its MIR statement and `.rt` line.
  - Add `snek js --dump-vars` printing each exported and reachable function's pointer-unification summary from `rattle-typed` (`Linear` vs `Collected` vs `Object` vs `Elements`, plus which pointers unified across calls), giving agents immediate visibility into hybrid memory placement without recompiling `mir2wasmgc`.

### Rich `web.mjs` boundary validation errors

- **[`mir2wasmgc/web.mjs`](/mir2wasmgc/web.mjs) (lines 114–290) and [`mir2wasmgc/src/describe.rs`](/mir2wasmgc/src/describe.rs):**
  - Thread context (`exportName`, parameter index/name, expected type name from `types` / `bindings`) into `take`, `scalar`, `get`, `argument`, and aggregate/variant constructors so runtime errors report concrete details instead of generic messages:
    - `"wrong handle type"` -> `"<export> arg <k> (<param>): expected <ExpectedType>, got <ActualType>"` (or `"expected mutable handle, got read-only <Type>"`).
    - `"integer out of range"` / `"bigint out of range"` -> `"<export> arg <k>: expected <u16|i64|...> in <min>..=<max>, got <value>"`.
    - `"unknown export or wrong arity"` -> `"unknown export '<name>'"` vs `"<export>: expected <N> arguments, got <M>"`.
    - `"wrong variant or arity"` / `"wrong aggregate fields"` -> name the target type, expected variant/field names, and what was passed.
  - Keep existing `TypeError` / `RangeError` error classes intact so existing JS/TS callers and tests catching by error class continue to pass.

### Verification (proven vs tested)

- **Proven:** only 64-bit Rattle MIR of input crates. **Tested only:** `mir2wasmgc`, `wasm-opt`, `index.map.json`, `web.mjs`, and Node/Bun/Chromium execution.
- Add tests in `mir2wasmgc`:
  - Compile a fixture crate with `--debug` (`has_names: true` + `wasm-opt -g`), parse the resulting `.wasm` custom `name` section with `wasmparser`, and assert function names, local names, GC type names, and GC field names survive `wasm-opt -g` while default (`--debug` off) emits no `name` section.
  - Verify `index.map.json` in both modes: under `--debug` (with `wasm-opt -O3 -g`), assert every `wasm_index` matches the final post-opt `index.wasm` function index via `wasmparser` and `"statement_offsets": "omitted_after_wasm_opt"` with no stale instruction offsets; under `--debug --no-opt`, assert `"statement_offsets": "exact"` and that recorded bytecode offsets fall inside the corresponding function body in `index.wasm` and map to expected MIR statement indices and `.rt` lines (working cleanly when `Lines` is absent).
  - Verify `--dump-vars` output reports `Linear`/`Collected`/`Object`/`Elements` classes deterministically.
  - Add JS tests in [`mir2wasmgc/tests/web.mjs`](/mir2wasmgc/tests/web.mjs) asserting that wrong handle types, out-of-range integers, wrong arity, and bad aggregate/variant inputs include the export name, expected type/range, and actual value/type in the thrown `TypeError`/`RangeError`.
- Run `just ci` on `linux` or `macos`.

## Related

- [Wrap and verify MoQ's proven cores for the web](/quest/m14/web-cores.md) - wraps `web.mjs` in typed TypeScript APIs
- [Eliminate silent WasmGC host-to-GC slice copies, strip test exports, and add WebCodecs RegionPool](/quest/m14/wasmgc-zero-copy-diagnostics.md) - sibling `--copy-report` / `--fail-on-copy` and `RegionPool` work on `snek js` and `web.mjs`
- [Fix mir2wasmgc web.mjs and describe.rs rejecting NaN for MaybeNan floats](/quest/m14/wasmgc-web-maybenan.md) - sibling `web.mjs` / `describe.rs` edit
- [Export minimal standalone MIR and rpkg reproducers and preserve failing backend artifacts](/quest/m13/minimal-mir-reproducer-export.md) - sibling `--dump-wasm` and `wasm-opt` failure preservation on `snek js` and `package.rs`

## Hosts

- linux - runs from fetched MIR and MIR unit fixtures without Rattle, so `azure-arm`, `fedora`, or `desktop`
- macos - `mini`, for JS engine and WasmGC checks
