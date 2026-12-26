# [M] Export minimal standalone MIR and rpkg reproducers and preserve failing backend artifacts

## Goal

Add a deterministic transitive MIR/package slicer in [`rattle-ir`](/rattle-ir) behind `snek inspect repro CRATE --entry PATH... [--format mir|rpkg] [--out PATH]` that exports a self-checked, single-file standalone reproducer from any crate (closing the gap in [`rattle-ir/src/pkg/text.rs`](/rattle-ir/src/pkg/text.rs) lines 16–46, which omits callees, `impl`s, `static`s, and `thread_local`s), and add intermediate-artifact preservation flags to `snek c` (`--emit-ir`, `--keep-work`) and `snek js` (`--dump-wasm`, preserving `raw.wasm` and `wasm-opt` stderr on failure).

Non-goals: changing Rattle's own MIR format or compiler, running Rattle's AnTT prover on sliced files, or changing the `rpkg.json` `schema_version`.

## Plan

Decided 2026-12-26:
- ✅ Slice at the `wire::Item` / `Package` layer in `rattle-ir` rather than inside one backend, so one command produces deterministic reproducers for `mir2rs`, `mir2llvm`, `mir2wasmgc`, `snek-ffi`, and `mir2llvm-tv` alike (rejected: per-backend ad-hoc reproducer dumpers).
- ✅ Support both `--format mir` (default, plain parseable text for lowering/codegen/TV bugs) and `--format rpkg` (trimmed `.rpkg.json` preserving only reachable `program` items, minimal `interface` signatures/shapes, `targets`, and `metadata` for safe-boundary/C-ABI/FFI/WasmGC-web bugs), self-checking the emitted output with `rattle_ir::parse::parse` or `Package::parse` + `decode::program` before returning success (rejected: `.mir`-only export, which cannot reproduce `Interface`-driven boundary bugs).
- ✅ Stop silently deleting `raw.wasm` inside `tempfile::tempdir()` when `wasm-opt` fails in [`mir2wasmgc/src/package.rs`](/mir2wasmgc/src/package.rs) (lines 31–51): persist `raw.wasm` and report both its path and the exact `wasm-opt` command + stderr (rejected: leaving failures reproducible only by patching `package.rs`).

### Transitive MIR & package slicer in `rattle-ir`

- **Add `rattle-ir/src/pkg/slice.rs` (new module alongside [`rattle-ir/src/pkg/text.rs`](/rattle-ir/src/pkg/text.rs)):**
  - Given a decoded `&wire::Package` (or `&[wire::Item]`) and one or more `--entry` function paths, compute the exact fixed-point reachable closure across:
    - `Item::Function`: direct calls (`Callee::Direct`), function pointers (`Rvalue::FunctionPointer`), `Constant::Function`, generic type/witness arguments, and local/param/result `Term::Named` types.
    - `Item::Type`: field/variant `Term::Named` types and generic bounds.
    - `Item::Impl`: any `Impl` referenced by a reachable `Term::Witness` / `Term::Impl` / trait method / associated constant (`ReadConstant`), plus all methods and constants named inside that `Impl`.
    - `Item::Static` and `Item::ThreadLocal`: any static or thread-local referenced by `Constant::Static`, `Rvalue::Static`, or `Rvalue::ThreadLocal`, plus their initializer references.
    - `Item::Missing`: preserve `missing <path>` stubs for any referenced external function without a body so the slice stays syntactically complete.
  - Order emitted items canonically (by item kind + path) so identical inputs always produce byte-identical output.
  - Provide `slice_mir(bytes, entries, header)` (rendering via `text.rs` with an optional `//` provenance header when `parse.rs` accepts `//` comments — adding the 3-line `//` skip in `rattle-ir/src/parse.rs` if [`ir-parser-recovery-and-panic-hardening.md`](/quest/m12/ir-parser-recovery-and-panic-hardening.md) has not landed yet) and `slice_rpkg(bytes, entries)` (emitting a valid `schema_version = 1` JSON package with `program`, filtered `interface.functions`/`interface.types`/`interface.imports`, `targets`, and filtered `metadata` if present).
  - Verify the generated artifact round-trips through `rattle_ir::parse::parse` (`.mir`) or `Package::parse` + `decode::program` (`.rpkg.json`) before returning `Ok`.

### `snek inspect repro` and backend artifact dumps

- **[`snek/src/cmd/inspect.rs`](/snek/src/cmd/inspect.rs):**
  - Add `snek inspect repro CRATE --entry PATH... [--format mir|rpkg] [--out PATH]` (writing to stdout when `--out` is omitted, and supporting `--entry` default = crate's declared exports when `--all-exports` is passed).
  - Include pinned Rattle commit, crate name, entry paths, and exact reproduction command in the header (for `.mir`) or companion stderr summary.
  - Also add `--transitive` to `snek inspect mir CRATE FN...` (keeping default `snek inspect mir` backwards-compatible for existing callers).
- **[`snek/src/c.rs`](/snek/src/c.rs) & [`mir2llvm/src/library.rs`](/mir2llvm/src/library.rs):**
  - Add `--emit-ir [PATH]` to write the generated LLVM IR `.ll` file directly without invoking `opt`/`llc`/linker.
  - Add `--keep-work [DIR]` to preserve the temporary build directory (`.ll`, `.bc`, `.o`, and exact `opt`/`llc`/`cc` commands) on success or failure; when `opt`/`llc`/linker fails without `--keep-work`, print the exact failing command and hint `--keep-work` / `--emit-ir`.
- **[`snek/src/js.rs`](/snek/src/js.rs) & [`mir2wasmgc/src/package.rs`](/mir2wasmgc/src/package.rs) (lines 31–51):**
  - Add `--dump-wasm [PATH]` to save the unoptimized `raw.wasm` emitted by `mir2wasmgc` before `wasm-opt` runs.
  - Capture `wasm-opt`'s stderr instead of inheriting silently; on non-zero exit, write `raw.wasm` to `out.join("raw.wasm")` (or keep the temp directory via `TempDir::keep()`) and return an error showing the saved `raw.wasm` path, the exact `wasm-opt` command line, and captured stderr.

### Verification (proven vs tested)

- **Proven:** only 64-bit Rattle MIR of input crates. **Tested only:** `rattle-ir` slicing, `snek inspect repro`, `snek c` / `snek js` dump flags, and backend compilation of exported slices.
- Add integration tests in `rattle-ir` and `snek`:
  - Export a single-entry `.mir` slice from a real multi-function crate (with `impl` witnesses, `static`s, and helper callees), assert byte-determinism across two runs, assert the slice is strictly smaller than the full crate, and assert `mir2rs`, `mir2llvm`, and `mir2wasmgc` translate the standalone slice cleanly.
  - Export a `.rpkg.json` slice for a crate with public `Interface` exports, assert it passes `Package::parse` + `decode::program` + `snek-ffi` / `mir2wasmgc` description generation.
  - Test `snek c --emit-ir` / `--keep-work` and `mir2wasmgc::package` preserving `raw.wasm` + stderr when `wasm-opt` fails (using a failing stub or invalid module in a unit test).
- Run `just ci` on `linux` or `macos`.

## Waiting

- Maintainer: Should `snek inspect repro` ship an oracle-driven statement/arm delta-minimizer (`--minimize --cmd "<shell oracle>"`) in this quest, or keep v1 strictly deterministic reachability slicing?
  - Deterministic reachability slicing only in v1 (Recommended) - fast, zero shell-execution footguns, reproducible across hosts, and already shrinks whole crates down to the exact reachable closure of one entry point; add delta-minimization later only if reachability slices prove too large in practice
  - Include `--minimize --cmd` in v1 - can shrink individual huge functions further when debugging LLVM/Binaryen crashes, but adds subprocess timeout/flakiness complexity and MIR-validity repair heuristics up front

## Related

- [Eliminate IR indexing panics, add MIR parser recovery, and enrich opaque callback/pointer errors](/quest/m12/ir-parser-recovery-and-panic-hardening.md) - adds `//` line comments and spanned parser errors to `rattle-ir/src/parse.rs`
- [Upgrade mir2llvm-tv failure traceability, counterexample decoding, and CLI reproducer export](/quest/m12/mir2llvm-tv-diagnostics-and-repro.md) - can reuse `rattle_ir::pkg::slice` inside `mir2llvm-tv --dump-repro`
- [Add WasmGC debug name sections, source map sidecar, pointer-class dump, and rich web.mjs errors](/quest/m14/wasmgc-debug-names-and-traceability.md) - sibling flags on `snek/src/js.rs` and `mir2wasmgc/src/package.rs`

## Hosts

- linux - runs from fetched MIR without Rattle, so `azure-arm`, `fedora`, or `desktop`
- macos - `mini`, for the same checks
