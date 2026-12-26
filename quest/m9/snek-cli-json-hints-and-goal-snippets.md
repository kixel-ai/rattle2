# [S] Add fuzzy CLI/path hints, AnTT goal source excerpts, and complete snek --json coverage

## Goal

Eliminate high-friction agent/user round trips in [`snek`](/snek) and [`rattle-ir`](/rattle-ir)/[`rattle-lower`](/rattle-lower) by replacing the 250-crate dump in `Error::Unknown` with fuzzy "did you mean" suggestions (and adding fuzzy path suggestions for missing MIR/export functions), printing `.rt` source line excerpts beside open AnTT proof goals in `snek check`/`snek prove`, guaranteeing valid JSON on `--json` pre-flight errors, and extending `--json` to the remaining backend/test/inspect commands.

Non-goals: rewriting `snek/src/goals.rs`'s lossless AnTT goal parser (already shipped), modifying upstream Rattle's proof error text, or replacing `rattle_ir::types::Result<T>` across backends (owned by [`compiler-structured-diagnostics.md`](/quest/m13/compiler-structured-diagnostics.md)).

## Plan

Decided 2026-12-26:
- ✅ Reuse the existing Levenshtein matcher in [`snek/src/names.rs`](/snek/src/names.rs) (`edits()` / `near()`) for crate, pin, dependency, and MIR/export path suggestions instead of introducing a new string-matching dependency (rejected: adding an external fuzzy-search crate or keeping the full 250-crate wall of text).
- ✅ Keep the `--json` error envelope uniform across all subcommands (`{"ok": false, "command": "...", "error": "...", "diagnostics": [...]}`) so agent callers can always parse stdout as JSON whenever `--json` is passed, including on pre-flight CLI/manifest/cache failures (rejected: leaving pre-flight errors on plain stderr with empty stdout).

### Fuzzy "did you mean" hints across `snek`, `rattle-ir`, and `rattle-lower`

- **[`snek/src/manifest.rs`](/snek/src/manifest.rs) (lines 521, 567–575, 991–1003):**
  - Replace `Error::Unknown(it, known)`'s full dump of all ~250 crates with the top 3–5 closest matches from `snek/src/names.rs` (`no crate is named \`foo\`; did you mean \`moq_auth\`, \`moq_mux\`? (run \`snek status\` to list all crates)`), and do the same for `Error::NoPin` (line 574) and `Error::NoDep` (line 521).
- **[`rattle-ir/src/types.rs`](/rattle-ir/src/types.rs) (line 64), [`rattle-ir/src/pkg/text.rs`](/rattle-ir/src/pkg/text.rs) (line 28), and [`rattle-lower/src/binding.rs`](/rattle-lower/src/binding.rs) (lines 101, 106):**
  - Add a tiny zero-dependency Levenshtein/suffix helper in `rattle-ir` so missing function/export/import errors suggest the closest matching paths in the package or interface — explicitly matching method suffixes so writing `Foo::bar` when the MIR/interface path is `impl-Foo::bar` (or omitting the crate prefix) immediately hints the exact path.

### `.rt` source line excerpts on open AnTT proof goals

- **[`snek/src/report.rs`](/snek/src/report.rs) (lines 325–350) and JSON goal output:**
  - When formatting an open goal (`goal <name>, line <N> : <claim>`), if the failing problem's `.rt` file and `goal.line` resolve to an existing file on disk, read and cache that file once per failure and print the trimmed source line directly under the goal line (e.g. `    | let x = a + b;`), and include `"source_line": "..."` on each goal object in `--json` output (omitting cleanly when the file is missing or line is out of range).

### Complete `--json` reliability and subcommand coverage

- **[`snek/src/main.rs`](/snek/src/main.rs) (lines 1566–1571):**
  - Detect `--json` before error formatting in `main()` so pre-flight errors (`Error::Unknown`, missing cached MIR telling you to run `snek fetch`, invalid manifest, bad `--only` prefix) still print a valid JSON error object to stdout (and keep exit code `2`) instead of leaving stdout empty.
- **[`snek/src/c.rs`](/snek/src/c.rs), [`snek/src/js.rs`](/snek/src/js.rs), [`snek/src/ffi.rs`](/snek/src/ffi.rs), [`snek/src/rs/`](/snek/src/rs), [`snek/src/cmd/inspect.rs`](/snek/src/cmd/inspect.rs), and [`snek/src/tester.rs`](/snek/src/tester.rs):**
  - Add `--json` to `snek c`, `snek js`, `snek ffi`, `snek rs emit`, `snek inspect wide`, and `snek test`, emitting a consistent machine-readable object (`ok`, `command`, `crates`, `artifacts` / `entries`, `diagnostics`: structured list ready to serialize `rattle_ir::Diagnostic` directly once [`compiler-structured-diagnostics.md`](/quest/m13/compiler-structured-diagnostics.md) lands).

### Verification (proven vs tested)

- **Proven:** only 64-bit Rattle MIR of input crates. **Tested only:** `snek` CLI formatting/JSON/fuzzy matching and `rattle-ir`/`rattle-lower` path suggestions.
- Add unit tests covering:
  - `Error::Unknown` / `Error::NoPin` / `Error::NoDep` suggesting close matches instead of dumping hundreds of crates, and `rattle-ir` / `rattle-lower::binding` suggesting `impl-Type::method` when `Type::method` is queried.
  - `snek/src/report.rs` attaching `.rt` source excerpts to open goals (and handling missing files gracefully) in both text and `--json` output.
  - Pre-flight errors with `--json` emitting valid JSON to stdout with exit code `2`, plus `--json` output schema tests for `snek inspect wide` and backend subcommand error/success paths.
- Run `just ci` on `linux` or `macos`.

## Related

- [Replace string errors with structured compiler diagnostics and multi-error sinks](/quest/m13/compiler-structured-diagnostics.md) - will plug `rattle_ir::Diagnostic` directly into the `diagnostics` array added here
- [Export minimal standalone MIR and rpkg reproducers and preserve failing backend artifacts](/quest/m13/minimal-mir-reproducer-export.md) - sibling CLI flags on `snek/src/c.rs`, `snek/src/js.rs`, and `snek/src/cmd/inspect.rs`
- [Add WasmGC debug name sections, source map sidecar, pointer-class dump, and rich web.mjs errors](/quest/m14/wasmgc-debug-names-and-traceability.md) - sibling flags on `snek/src/js.rs`

## Hosts

- linux - runs without Rattle on `azure-arm`, `fedora`, or `desktop`
- macos - `mini`, for the same checks
