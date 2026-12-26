# [M] Upgrade mir2llvm-tv failure traceability, counterexample decoding, and CLI reproducer export

## Goal

Make every [`mir2llvm-tv`](/mir2llvm-tv) SMT failure or timeout jump directly to the exact MIR statement and `.rt` source line with real parameter names, human- and agent-readable counterexamples, and non-`Debug` diagnostics; and upgrade `mir2llvm-tv`'s CLI to filter by `--fn PREFIX`, validate arbitrary crates/files outside `coverage.toml`, emit structured `--json` reports, and dump self-contained failing reproducers via `--dump-repro FOLDER`.

Non-goals: weakening `mir2llvm-tv`'s independent allowlist or SMT encoding soundness, validating post-`opt` LLVM IR or `crossing.rs` C ABI, or changing Rattle's own AnTT proofs.

## Plan

Decided 2026-12-26:
- ✅ Keep `mir2llvm-tv` diagnostics independent of [`compiler-structured-diagnostics.md`](/quest/m13/compiler-structured-diagnostics.md) (which explicitly declares `mir2llvm-tv`'s SMT verdict format a non-goal) and ship both MIR statement rendering + `.rt` source line excerpts + decoded counterexamples + CLI flags in one self-contained `m12` quest (rejected: gating TV diagnostics behind `mir2rs-on-rattle-ir.md`).
- ✅ Format only the single-line header of a MIR statement in `Place::Display` (`_3 = call ...`, `store ... = ...`, `cond _2 { ... }`, etc.) via a shared helper in [`rattle-ir`](/rattle-ir) rather than dumping nested block bodies, so failures inside large `cond`/`loop`/`switch` blocks remain concise and single-line parseable (rejected: recursively printing full block bodies inside `Place`).

### Traceability & counterexample decoding

- **Concise `syntax::Statement` formatter in [`rattle-ir`](/rattle-ir):**
  - Add a public single-line statement-head formatter for `rattle_ir::syntax::Statement` (rendering `Assign`, `Store`, `Call`, `Bulk`, `Vector`, `ReadConstant`, `Return`, `Exit`, `Abort`, `Unreachable`, and the header line of `Storage`, `Cond`, `Switch`, `Block`, `Loop`, `WithWitness` in the same MIR syntax as [`rattle-ir/src/pkg/text.rs`](/rattle-ir/src/pkg/text.rs)).
- **Rich `Place::Display` in [`mir2llvm-tv/src/walk.rs`](/mir2llvm-tv/src/walk.rs) (lines 140–175):**
  - Store the current MIR statement summary (`mir_statement: Option<String>`) and, when `Place.written` resolves to an existing workspace `.rt` `file:line`, attach the trimmed `.rt` source line excerpt (`source_line: Option<String>`).
  - Render `MIR <fn>, statement #<N> (`<mir_stmt>`), <file>:<line> (`<rt_line>`), LLVM block <bb>, instruction #<i>: `<llvm_inst>`` in `Place::Display`, falling back cleanly when `lines.sha256` is absent (and reading `Whole.metadata.spans` item spans as a fallback if present once [`spanned-translator-diagnostics.md`](/quest/m13/spanned-translator-diagnostics.md) lands).
- **Real `.rt` parameter names & decoded counterexamples in [`mir2llvm-tv/src/lockstep.rs`](/mir2llvm-tv/src/lockstep.rs) (line 189), [`mir2llvm-tv/src/module.rs`](/mir2llvm-tv/src/module.rs) (lines 254–273), and [`mir2llvm-tv/src/verdict.rs`](/mir2llvm-tv/src/verdict.rs) (lines 117–130):**
  - Look up `.rt` parameter names from `Lines` (or crate `Interface` signatures when `Lines` is absent) in `Walk::enters`, naming symbolic inputs `param_name` (falling back to `_0`, `_1` only when unavailable or arity differs).
  - Annotate byte-offset loads (`bytes 8..16 of param`) in `Module::describe` with the matching MIR struct field index/name (from `Interface` shapes + layout offsets) when the parameter has a known struct type.
  - In `verdict::finding`, decode SMT bitvector literals (`#x...` / `#b...`) alongside their raw value using the variable's MIR scalar type: show unsigned decimal, signed decimal (for signed ints), `true`/`false` (for `bool`), or decoded `f32`/`f64` value (for floats) so agents and humans do not hand-decode 64-bit hex bitvectors.
- **Remove leaked Rust `Debug` reprs:**
  - Replace `{op:?}` / `{scalar:?}` in [`mir2llvm-tv/src/source.rs`](/mir2llvm-tv/src/source.rs) (line 672) and `{:?}` LLVM `Type_` dumps in [`mir2llvm-tv/src/lockstep.rs`](/mir2llvm-tv/src/lockstep.rs) (lines 212, 235) with proper MIR operator/type syntax and LLVM IR type syntax.

### CLI ergonomics, `--json`, and `--dump-repro`

- **[`mir2llvm-tv/src/main.rs`](/mir2llvm-tv/src/main.rs) (lines 141–205) and [`mir2llvm-tv/src/subject.rs`](/mir2llvm-tv/src/subject.rs) (lines 22–75):**
  - Allow passing any crate folder or `.mir` file path on the command line even when absent from `coverage.toml` (only checking `coverage.toml` expectation diffs when the target is in `coverage.toml` or when running the full default suite).
  - Define an explicit, non-vacuous entry set for arbitrary inputs outside `coverage.toml`:
    - Add repeatable `--entry PATH` to select explicit entry points on standalone `.mir` files (or override exports on a crate).
    - When `--entry` is omitted on a standalone `.mir` file, automatically derive the entry set from all non-generic functions in `program.functions` (`function.generics.parameters == 0`); on an arbitrary crate directory, use `[rs].exports` from `snek.toml` as `Subject::of_crate` already does.
    - Add repeatable `--fn PREFIX` to filter the selected entry/checked functions by prefix/substring.
    - Fail loudly with a non-zero exit status whenever the resulting selected set is empty (printing fuzzy nearest-path hints when `--fn PREFIX` or `--entry` matches nothing, or hinting `--entry` if a `.mir` file contains only generic functions), so `mir2llvm-tv` never vacuously succeeds without checking any function.
  - Add `--json [FILE]` outputting structured per-function results (`crate`, `function`, `verdict`, `elapsed_ms`, `findings: [{ kind, why, mir_function, mir_statement_index, mir_statement, rt_location, rt_source_line, llvm_block, llvm_inst_index, llvm_inst, model: [{ name, raw, decoded }] }]`), keeping existing `--report FILE` TSV unchanged for CI/scripts.
  - Add `--dump-repro FOLDER` writing one subdirectory per failing or timed-out function containing: `<fn>.ll` (the exact `-O0` LLVM IR module or function+decls validated), `<fn>.smt2` (the solver query), `<fn>.mir` (the single-file `.mir` source — using `rattle_ir::pkg::slice` if [`minimal-mir-reproducer-export.md`](/quest/m13/minimal-mir-reproducer-export.md) has landed, otherwise `text::some`/source text), and `repro.json` recording the exact `mir2llvm-tv` invocation and decoded finding.

### Verification (proven vs tested)

- **Proven:** only 64-bit Rattle MIR. **SMT-validated:** `mir2llvm-tv` validates `MIR → -O0 LLVM IR` (leaving `opt`, `llc`, `crossing.rs` C ABI, and `runtime.c` tested only). **Tested only:** `rattle-ir` statement formatting, `mir2llvm-tv` reporting/decoding/CLI, and `--dump-repro`.
- Add unit tests in `rattle-ir` and `mir2llvm-tv` covering: `Place::Display` containing MIR statement text + `.rt` excerpt + LLVM instruction, decoded signed/unsigned/float counterexamples with named parameters and struct field offsets, zero `{:?}` Debug output on unsupported unary/parameter-type errors, standalone `.mir` invocation outside `coverage.toml` (auto-deriving non-generic entries, explicit `--entry`, `--fn PREFIX` filtering, and failing non-zero on empty selection), `--json` schema parsing, and `--dump-repro` emitting re-runnable `.ll`/`.smt2`/`.mir` files on a planted mismatch fixture.
- Run `just ci` on `linux` or `macos`.

## Related

- [Eliminate IR indexing panics, add MIR parser recovery, and enrich opaque callback/pointer errors](/quest/m12/ir-parser-recovery-and-panic-hardening.md) - sibling bounds-checking hardening in `mir2llvm-tv/src/lockstep.rs` and `target.rs`
- [Export minimal standalone MIR and rpkg reproducers and preserve failing backend artifacts](/quest/m13/minimal-mir-reproducer-export.md) - provides transitive MIR slicing so `--dump-repro` can shrink multi-crate packages to minimal single-file `.mir` slices
- [Add .rt item spans in Whole.metadata and monomorphization call chains to diagnostics](/quest/m13/spanned-translator-diagnostics.md) - provides `Whole.metadata.spans` fallback when `lines.sha256` is absent

## Hosts

- linux - runs from unit `.mir` fixtures and fetched MIR without Rattle, so `azure-arm`, `fedora`, or `desktop`
- macos - `mini`, for the same checks
