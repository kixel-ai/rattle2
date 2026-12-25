# [S] Upgrade mir2llvm-tv diagnostics, solver error reporting, and typed LLVM opcodes

## Goal

Make `mir2llvm-tv` counterexamples, timeouts, lockstep mismatches, and SMT solver errors diagnosable in one shot, and parse LLVM opcodes in `mir2llvm-tv/src/llvm.rs` into typed enums while preserving `mir2llvm-tv`'s complete independence from `mir2llvm`'s runtime declaration and metadata allowlist.

Non-goals: sharing runtime `DECLARATIONS` or metadata node IDs from `mir2llvm` (the validator must keep its independent allowlist per [`mir2llvm-tv/src/llvm.rs`](/mir2llvm-tv/src/llvm.rs)), generating `lines.sha256` for crates that lack it, changing `mir2llvm-tv`'s uninterpreted-float SMT model, or closing `memcmp`/`memcpy` modeling gaps (owned by [`mir2llvm-soundness-and-tv.md`](/quest/m12/mir2llvm-soundness-and-tv.md)).

## Plan

Decided 2026-12-25:
- ✅ Report all refuted and timed-out obligations per function with function path, MIR statement index, LLVM block/instruction (plus `.rt` `file:line` only when `lines.sha256` / `Lines` is present for that crate), captured solver stderr, recursive S-expression counterexample parsing, and opt-in `--dump-smt <dir>` reproducer output, while keeping `mir2llvm-tv/src/llvm.rs`'s runtime `DECLARATIONS` and metadata node checks completely independent of `mir2llvm` (rejected: keeping single-worst truncation and `Stdio::null()` stderr; sharing `DECLARATIONS` or `!0`/`!1` constants from `mir2llvm`, which would silently weaken the validator's independent contract check).

Implementation:

- **Multi-obligation verdicts & reproducer dumps ([`mir2llvm-tv/src/verdict.rs`](/mir2llvm-tv/src/verdict.rs), [`mir2llvm-tv/src/main.rs`](/mir2llvm-tv/src/main.rs), [`mir2llvm-tv/src/walk.rs`](/mir2llvm-tv/src/walk.rs)):**
  - Record every refuted and timed-out obligation per function (instead of overwriting `worst` and discarding the rest), attaching the function path, MIR statement index, and LLVM block label + instruction index (plus resolved `.rt` `file:line` opportunistically when `Lines` data is already present for the crate, never failing when absent).
  - Add an opt-in `--dump-smt <dir>` CLI flag writing standalone SMT-LIB2 reproducer files for refuted/timed-out goals so failures can be replayed directly in `z3` or `bitwuzla`.
- **Solver stderr capture & proper S-expr model parsing ([`mir2llvm-tv/src/smt.rs`](/mir2llvm-tv/src/smt.rs)):**
  - Pipe and capture solver `stderr` instead of `Stdio::null()` and include it in solver failure diagnostics when Z3/Bitwuzla exits abnormally or rejects a query.
  - Replace the brittle `text.split(&format!("({name} "))...split(')')` model extractor with a recursive S-expression parser that preserves nested SMT terms (e.g., `(_ bv0 64)`, `(- 1)`) instead of truncating at the first `)` or returning `?`.
- **Actionable lockstep mismatch locations & typed opcodes ([`mir2llvm-tv/src/lockstep.rs`](/mir2llvm-tv/src/lockstep.rs), [`mir2llvm-tv/src/target.rs`](/mir2llvm-tv/src/target.rs), [`mir2llvm-tv/src/llvm.rs`](/mir2llvm-tv/src/llvm.rs)):**
  - Include function path, MIR statement index, and LLVM basic block label + instruction index (with `.rt` `file:line` only when `Lines` is present) in lockstep/target `Stop` variants as structured fields instead of checking `!why.contains(" at `")`.
  - Replace raw `String` opcodes in `mir2llvm-tv/src/llvm.rs` (`Binary(String, ...)`, `Compare(String, ...)`, `Cast(String, ...)`) with typed enums validated at parse time, leaving `mir2llvm-tv`'s independent `DECLARATIONS` and `!nonnull`/`!range` checks intact.
- **Proven vs tested & verification:**
  - **Proven:** only input Rattle MIR (64-bit). **SMT-validated (pre-`opt`, uninterpreted floats):** `mir2llvm-tv` targets. **Tested only:** `mir2llvm-tv` and its SMT parsers/reporters.
  - Add unit tests for: multi-obligation failure reporting, `--dump-smt` output, nested S-expr counterexample parsing (`(_ bv0 64)`), captured solver stderr on malformed SMT input, and verifying `mir2llvm-tv` still refuses a modified `mir2llvm` declaration attribute independently.
  - Run `cargo test -p mir2llvm-tv` and relevant `just ci` checks.

## Related

- [Close mir2llvm, runtime.c, and mir2llvm-tv UB and float-rounding gaps](/quest/m12/mir2llvm-soundness-and-tv.md) - complementary `mir2llvm-tv` soundness checks
- [Replace mir2llvm IR text rewriting with typed emission, fix atomic pointer Fetch, and add SIMD fallback diagnostics](/quest/m12/mir2llvm-builder-and-simd-diagnostics.md) - hardens `mir2llvm` IR emission independently

## Hosts

- linux - runs from fetched MIR on `azure-arm`, `fedora`, or `desktop`
- macos - `mini`, for the same checks
