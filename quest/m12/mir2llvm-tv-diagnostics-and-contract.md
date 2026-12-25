# [S] Upgrade mir2llvm-tv diagnostics, solver error reporting, and shared LLVM contract

## Goal

Make `mir2llvm-tv` counterexamples, timeouts, lockstep mismatches, and SMT solver errors diagnosable in one shot, and eliminate duplicated LLVM runtime declarations, magic metadata node IDs, and stringly opcodes between `mir2llvm` and `mir2llvm-tv`.

Non-goals: changing `mir2llvm-tv`'s uninterpreted-float SMT model or closing `memcmp`/`memcpy` modeling gaps (owned by [`mir2llvm-soundness-and-tv.md`](/quest/m12/mir2llvm-soundness-and-tv.md)).

## Plan

Decided 2026-12-25:
- ✅ Report all refuted and timed-out obligations per function with MIR statement index, `.rt` line, LLVM block/instruction, captured solver stderr, recursive S-expression counterexample parsing, and opt-in `--dump-smt <dir>` reproducer output, while sharing runtime `DECLARATIONS` and metadata constants directly from `mir2llvm` (rejected: keeping single-worst truncation, `Stdio::null()` stderr, and copy-pasted strings/magic `!0`/`!1` metadata IDs in `mir2llvm-tv/src/llvm.rs`).

Implementation:

- **Multi-obligation verdicts & reproducer dumps ([`mir2llvm-tv/src/verdict.rs`](/mir2llvm-tv/src/verdict.rs), [`mir2llvm-tv/src/main.rs`](/mir2llvm-tv/src/main.rs), [`mir2llvm-tv/src/walk.rs`](/mir2llvm-tv/src/walk.rs)):**
  - Record every refuted and timed-out obligation per function (instead of overwriting `worst` and discarding the rest), attaching the MIR statement index, resolved `.rt` `file:line`, and LLVM block label + instruction index to each obligation.
  - Add an opt-in `--dump-smt <dir>` CLI flag writing standalone SMT-LIB2 reproducer files for refuted/timed-out goals so failures can be replayed directly in `z3` or `bitwuzla`.
- **Solver stderr capture & proper S-expr model parsing ([`mir2llvm-tv/src/smt.rs`](/mir2llvm-tv/src/smt.rs)):**
  - Pipe and capture solver `stderr` instead of `Stdio::null()` and include it in solver failure diagnostics when Z3/Bitwuzla exits abnormally or rejects a query.
  - Replace the brittle `text.split(&format!("({name} "))...split(')')` model extractor with a recursive S-expression parser that preserves nested SMT terms (e.g., `(_ bv0 64)`, `(- 1)`) instead of truncating at the first `)` or returning `?`.
- **Actionable lockstep mismatch locations ([`mir2llvm-tv/src/lockstep.rs`](/mir2llvm-tv/src/lockstep.rs), [`mir2llvm-tv/src/target.rs`](/mir2llvm-tv/src/target.rs)):**
  - Include MIR statement index, `.rt` line, and LLVM basic block label + instruction index in lockstep/target `Stop` variants as structured fields instead of checking `!why.contains(" at `")`.
- **Single source of truth for LLVM contract & typed opcodes ([`mir2llvm/src/emit.rs`](/mir2llvm/src/emit.rs), [`mir2llvm-tv/src/llvm.rs`](/mir2llvm-tv/src/llvm.rs)):**
  - Export runtime `DECLARATIONS` and metadata node IDs (`NONNULL_MD`, `BOOL_RANGE_MD`, or parsed metadata-table lookup) from `mir2llvm` and consume them in `mir2llvm-tv` instead of copying the declaration block and hardcoding `!nonnull !0` / `!range !1`.
  - Replace raw `String` opcodes in `mir2llvm-tv/src/llvm.rs` (`Binary(String, ...)`, `Compare(String, ...)`, `Cast(String, ...)`) with typed enums validated at parse time.
- **Proven vs tested & verification:**
  - **Proven:** only input Rattle MIR (64-bit). **SMT-validated (pre-`opt`, uninterpreted floats):** `mir2llvm-tv` targets. **Tested only:** `mir2llvm`, `mir2llvm-tv`, and the SMT parsers/reporters.
  - Add unit tests for: multi-obligation failure reporting, `--dump-smt` output, nested S-expr counterexample parsing (`(_ bv0 64)`), captured solver stderr on malformed SMT input, and shared `mir2llvm` declaration/metadata parity.
  - Run `cargo test -p mir2llvm -p mir2llvm-tv` and relevant `just ci` checks.

## Related

- [Close mir2llvm, runtime.c, and mir2llvm-tv UB and float-rounding gaps](/quest/m12/mir2llvm-soundness-and-tv.md) - complementary `mir2llvm-tv` soundness checks
- [Replace mir2llvm IR text rewriting with typed emission, close safety gaps, and add SIMD fallback diagnostics](/quest/m12/mir2llvm-builder-and-simd-diagnostics.md) - cleans up `mir2llvm` IR emission

## Hosts

- linux - runs from fetched MIR on `azure-arm`, `fedora`, or `desktop`
- macos - `mini`, for the same checks
