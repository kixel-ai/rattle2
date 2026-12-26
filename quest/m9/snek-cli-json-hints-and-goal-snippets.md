# [XS] Add fuzzy crate hints, AnTT goal source excerpts, and pre-flight --json errors in snek

## Goal

Eliminate high-friction LLM agent round trips in [`snek`](/snek) by replacing the ~250-crate wall of text in `Error::Unknown` with fuzzy "did you mean" suggestions, printing `.rt` source line excerpts beside open AnTT proof goals in `snek check`/`snek prove`, and guaranteeing valid JSON on pre-flight errors when `--json` is passed to commands that already support `--json`.

Non-goals: adding `--json` schemas across additional backend/test/inspect subcommands (`snek c`/`js`/`ffi`/`rs emit`/`inspect wide`/`test`), adding a new Levenshtein/suffix matcher in `rattle-ir`/`rattle-lower`, rewriting `snek/src/goals.rs`'s AnTT goal parser (already shipped), or modifying upstream Rattle's proof error text.

## Plan

Decided 2026-12-26:
- ✅ Reuse the existing Levenshtein matcher in [`snek/src/names.rs`](/snek/src/names.rs) (`edits()` / `near()`) for crate, pin, and dependency suggestions in `snek/src/manifest.rs` instead of introducing a new string-matching dependency (rejected: adding an external fuzzy-search crate, adding a second matcher in `rattle-ir`/`rattle-lower`, or keeping the full ~250-crate wall of text).
- ✅ Keep `--json` pre-flight error emission scoped to `snek` subcommands that already accept `--json` (`{"ok": false, "command": "...", "error": "..."}`) rather than inventing `--json` schemas for 6 additional bootstrap subcommands (rejected: premature CLI schema sprawl across `snek c`/`js`/`ffi`/`rs emit`/`inspect wide`/`test`).

### Fuzzy "did you mean" hints in `snek`

- **[`snek/src/manifest.rs`](/snek/src/manifest.rs) (lines 521, 567–575, 991–1003):**
  - Replace `Error::Unknown(it, known)`'s full dump of all ~250 crates with the top 3–5 closest matches from `snek/src/names.rs` (`no crate is named \`foo\`; did you mean \`moq_auth\`, \`moq_mux\`? (run \`snek status\` to list all crates)`), and do the same for `Error::NoPin` (line 574) and `Error::NoDep` (line 521).

### `.rt` source line excerpts on open AnTT proof goals

- **[`snek/src/report.rs`](/snek/src/report.rs) (lines 325–350) and JSON goal output:**
  - When formatting an open goal (`goal <name>, line <N> : <claim>`), if the failing problem's `.rt` file and `goal.line` resolve to an existing file on disk, read and cache that file once per failure and print the trimmed source line directly under the goal line (e.g. `    | let x = a + b;`), and include `"source_line": "..."` on each goal object in `--json` output (omitting cleanly when the file is missing or line is out of range).

### Valid JSON on `--json` pre-flight errors

- **[`snek/src/main.rs`](/snek/src/main.rs) (lines 1566–1571):**
  - Detect `--json` before error formatting in `main()` so pre-flight errors (`Error::Unknown`, missing cached MIR telling you to run `snek fetch`, invalid manifest, bad `--only` prefix) on existing `--json` commands still print a valid JSON error object to stdout (and keep exit code `2`) instead of leaving stdout empty.

### Verification (proven vs tested)

- **Proven:** only 64-bit Rattle MIR of input crates. **Tested only:** `snek` CLI formatting, JSON pre-flight errors, and fuzzy matching.
- Add unit tests covering:
  - `Error::Unknown` / `Error::NoPin` / `Error::NoDep` suggesting close matches instead of dumping hundreds of crates.
  - `snek/src/report.rs` attaching `.rt` source excerpts to open goals (and handling missing files gracefully) in both text and `--json` output.
  - Pre-flight errors with `--json` emitting valid JSON to stdout with exit code `2`.
- Run `just ci` on `linux` or `macos`.

## Hosts

- linux - runs without Rattle on `azure-arm`, `fedora`, or `desktop`
- macos - `mini`, for the same checks
