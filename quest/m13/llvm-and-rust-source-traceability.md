# [S] Restore real struct field and generic names in LLVM DWARF and add standalone snek rs locate

## Goal

Upgrade [`mir2llvm`](/mir2llvm) DWARF/CodeView debug info to emit real `.rt` struct field names and monomorphized generic function arguments while surfacing silently dropped debug entries, and add a standalone `snek rs locate <FILE>:<LINE>` reverse-lookup command (plus a fetched-`Lines` fallback in [`snek/src/rs/inspect.rs`](/snek/src/rs/inspect.rs)) so `rustc`/Miri/ASan/panic locations in generated `mir.rs` map directly back to MIR statements and `.rt` lines on every host without running `swole` or x86-64 Rattle.

Non-goals: bumping the `lines.sha256` wire format or rebuilding `rattle/lines` on x86-64 Linux (left as an explicit `## Waiting` option below), adding `Whole.metadata.spans` in `rattle/mirtext` (owned by [`spanned-translator-diagnostics.md`](/quest/m13/spanned-translator-diagnostics.md)), or changing `mir2llvm`'s codegen semantics.

## Plan

Decided 2026-12-26:
- ✅ Land DWARF struct field names, monomorphized `!DISubprogram` names, closure-env parameter alignment, dropped-line reporting, and `snek rs locate` without touching the committed `lines.sha256` format, so this quest lands immediately on any host (`linux` or `macos`) with zero `rattle/lines` cache churn (rejected: blocking these fixes on an x86-64 `lines.sha256` v2 migration).

### `mir2llvm` DWARF / CodeView fidelity

- **Real `.rt` struct field names in [`mir2llvm/src/debug.rs`](/mir2llvm/src/debug.rs) (lines 226–247):**
  - For `Type::Named(path, _)`, look up the struct's declared field names via `self.unit.exports.shape(&path)` (from `interface.types`) when available and emit real `.rt` field names in `!DIDerivedType(tag: DW_TAG_member, name: ...)` instead of always writing `"_0"`, `"_1"`, ... (retaining `"_0"` fallback for tuple structs and internal non-interface types).
- **Generic arguments on `!DISubprogram` in [`mir2llvm/src/emit.rs`](/mir2llvm/src/emit.rs) (lines 286–291) and [`mir2llvm/src/debug.rs`](/mir2llvm/src/debug.rs) (lines 95–122):**
  - Pass the monomorphized display name `format!("{path}{}", self.types.names(&own.arguments))` (matching [`mir2llvm/src/body.rs`](/mir2llvm/src/body.rs) line 84) into `self.code(&symbol, &display_name, written)` so LLDB/GDB/WinDbg stack traces distinguish instantiations of generic functions.
- **Closure-env parameter alignment & silent-drop diagnostics:**
  - In [`mir2llvm/src/debug.rs`](/mir2llvm/src/debug.rs) (lines 52–55, `Scope::parameters`), when MIR has `written.parameters.len() + 1` parameters (Rattle's prepended closure/environment parameter), preserve the real names for the trailing user parameters and label the hidden parameter `"__env"` instead of discarding every parameter name in the function.
  - Record dropped-line / dropped-parameter counters across [`rattle-ir/src/marks.rs`](/rattle-ir/src/marks.rs) (lines 64–73, mark-collision / MIR mismatch drops), [`rattle-lower/src/lines.rs`](/rattle-lower/src/lines.rs) (lines 94–95, un-disambiguated duplicate-path drops), and [`mir2llvm/src/debug.rs`](/mir2llvm/src/debug.rs) (lines 52–55, parameter-count mismatch drops), and print a concise summary when `snek c --debug` encounters dropped functions (or via `--debug-report`) so missing DWARF entries are never silent.

### Standalone `snek rs locate` & cross-host `snek rs inspect`

- **Add `snek rs locate <MIR_RS_PATH>:<LINE>` (and `--json`) in [`snek/src/rs/`](/snek/src/rs):**
  - Read the adjacent `mir.map` written by [`mir2rs/src/map.rs`](/mir2rs/src/map.rs) and resolve `<LINE>` to the owning MIR function path and MIR statement index; opportunistically load fetched `Lines::read(crate_folder)` (if `lines.sha256` exists in cache) to resolve `.rt` `file:line` and print the `.rt` source line excerpt alongside the `mir.rs` line.
  - Accept either `path/to/mir.rs:18423` or `path/to/mir.rs 18423` (and multiple locations in one call so an agent can paste an entire Miri/ASan/panic backtrace).
- **Fix [`snek/src/rs/inspect.rs`](/snek/src/rs/inspect.rs) (line 138):**
  - Check cached/fetched `Lines::read(&self.host.repo.folder(folder))` first before falling back to `crate::lines::of(&self.host, folder)` (which shells out to `rattle/lines` on x86-64 Linux), making `snek rs inspect` work cleanly on ARM64 Linux and macOS for crates with committed `lines.sha256`.

### Verification (proven vs tested)

- **Proven:** only 64-bit Rattle MIR. **Tested only:** `mir2llvm` DWARF/CodeView metadata emission, `rattle-ir`/`rattle-lower` drop diagnostics, `snek rs locate`, and `snek rs inspect`.
- Add unit tests in `mir2llvm` asserting: emitted LLVM IR contains real `DW_TAG_member` field names for interface structs (and `"_0"` fallback for tuple/internal structs), `!DISubprogram(name: ...)` includes generic type arguments on monomorphized functions, and `Scope::parameters` preserves names on `+1` closure-env arity.
- Add unit tests in `snek` asserting `snek rs locate` maps a generated `mir.rs:LINE` through `mir.map` + `Lines` to MIR function, statement index, `.rt` `file:line`, and source excerpt in both text and `--json` modes, and gracefully omits `.rt` lines when `lines.sha256` is absent.
- Run `just ci` on `linux` or `macos`.

## Waiting

- Maintainer: Should a follow-up quest bump `rattle/lines` ([`rattle/lines/src/main.rt`](/rattle/lines/src/main.rt) lines 179–193) and `Lines` to preserve statement column numbers (already encoded in each `mark`) and local `let` variable names?
  - Defer to a separate x86-64 follow-up after `Whole.metadata.spans` lands (Recommended) - avoids invalidating every committed `lines.sha256` file now and lets this quest land immediately on all hosts
  - Include `rattle/lines` column + local-name format v2 in this quest - gives column-level DWARF and local `let` names sooner, but requires x86-64 Linux Rattle rebuilds and a `lines.sha256` format migration across all crates

## Related

- [Add .rt item spans in Whole.metadata and monomorphization call chains to diagnostics](/quest/m13/spanned-translator-diagnostics.md) - complementary item-level `.rt` spans for crates without `lines.sha256`
- [Replace string errors with structured compiler diagnostics and multi-error sinks](/quest/m13/compiler-structured-diagnostics.md) - consumes `Lines` opportunistically for compiler errors

## Hosts

- linux - runs from unit fixtures and fetched MIR without Rattle, so `azure-arm`, `fedora`, or `desktop`
- macos - `mini`, for the same checks
