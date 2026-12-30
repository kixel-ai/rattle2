# [M] Spike pure-Rust typed mir2llvm-ir AST shared with mir2llvm-tv and precompiled runtime.bc

## Goal

Run a time-boxed spike replacing raw-text LLVM IR string templates and post-hoc text rewrites in [`mir2llvm`](/mir2llvm) with a pure-Rust typed `mir2llvm-ir` AST shared directly with [`mir2llvm-tv`](/mir2llvm-tv), precompiling target-neutral `runtime.bc` once per target, and profiling subprocess/text-I/O cost on `moq_wire` to determine whether in-process `libLLVM` is justified.

Non-goals: adding `llvm-sys` / C++ `libLLVM` build dependencies in this spike (deferred unless measurements prove subprocess/text I/O exceeds 20% of build time), rewriting all of `mir2llvm` and `mir2llvm-tv` in one PR before the AST shape is proven, or coupling `mir2llvm-tv`'s semantic checker to `mir2llvm`'s lowering rules (only the IR syntax AST is shared).

## Plan

Decided 2026-12-28 (maintainer, `/quest-plan`):
- ✅ Keep the spike pure-Rust: prototype a typed `mir2llvm-ir` AST shared between `mir2llvm` and `mir2llvm-tv` plus precompiled `runtime.bc`, and defer in-process `libLLVM` C API unless profiling proves subprocess/text I/O exceeds 20% of `moq_wire` build time (rejected: linking `libLLVM` via C API immediately).

Spike plan (time-boxed):

1. **Prototype `mir2llvm-ir` pure-Rust typed AST and eliminate fragile text rewrites:**
   - Create a lightweight pure-Rust `mir2llvm-ir` crate representing LLVM types, linkage/attributes, functions, basic blocks, instructions, and module flags, with a canonical `.ll` pretty-printer.
   - Migrate the highest-fragility raw-text/rewrite modules onto `mir2llvm-ir` first to validate ergonomics:
     - [`mir2llvm/src/whole.rs:58-76`](/mir2llvm/src/whole.rs#L58-L76) (`without_processor` string-splitting `attributes #` lines).
     - [`mir2llvm/src/node.rs:234-300,868-881`](/mir2llvm/src/node.rs#L234-L300) and [`mir2llvm/src/python.rs:530-607,970-1090`](/mir2llvm/src/python.rs#L530-L607) (`.replace("SYMBOL", ...)`, `.replace("sret([4 x i64]) align 8", ...)`, `.replace("BOOL", ...)`).
     - [`mir2llvm/src/emit.rs:1118`](/mir2llvm/src/emit.rs#L1118) (scanning emitted IR lines for `@mir2llvm_`) and hardcoded crate renames in [`mir2llvm/src/web.rs:208-210`](/mir2llvm/src/web.rs#L208-L210).
   - Emit core function bodies for `spike` and `moq_wire` through `mir2llvm-ir` (or a vertical slice covering all MIR ops used by `spike` + `moq_wire`) and assert byte-for-byte or LLVM-verifier-equivalent `.ll` output.

2. **Direct `mir2llvm-ir` → `mir2llvm-tv` handoff (bypassing the 1,390-line text parser):**
   - Add a `mir2llvm-tv` adapter converting `mir2llvm-ir` directly into `mir2llvm-tv`'s internal representation without running the text parser in [`mir2llvm-tv/src/llvm.rs`](/mir2llvm-tv/src/llvm.rs) (keeping `mir2llvm-tv`'s semantic interpretation in `target.rs` and lockstep checker completely independent of `mir2llvm`'s lowering).
   - Verify all `spike` and `moq_wire` functions validate identically (same SMT goals/verdicts and negative-control refutations) while quantifying how much of `mir2llvm-tv/src/llvm.rs` can be deleted after full migration.

3. **Precompiled `runtime.bc` + build-time breakdown (`moq_wire` and hosted `rattle`):**
   - Replace per-build `clang -S -emit-llvm` + `without_processor` text rewriting with cached/precompiled target-neutral bitcode `runtime.bc` (still enforcing `check_opaque` so `allockind`/`alloc-family` never leak in and `fallible_allocations` stays sound).
   - Profile wall time, CPU time, and peak RSS of `moq_wire` (1 unit and 64 units) broken down by: (a) MIR decode/lower, (b) IR formatting & disk write, (c) `clang` runtime compile, (d) `llvm-link` / `opt` `.ll` text parsing vs bitcode, and (e) LLVM optimization + `llc` codegen.
   - Record the go/no-go recommendation on (1) full `mir2llvm` + `mir2llvm-tv` migration to `mir2llvm-ir` and (2) whether subprocess/text-I/O exceeds the 20% threshold to justify an in-process `libLLVM` spike.

4. **Proven vs validated vs tested:** Rattle's 64-bit MIR proofs are unchanged; `mir2llvm-tv` SMT-validates pre-`opt` IR semantics on covered crates; `mir2llvm-ir` printing, `runtime.bc` compilation, and build benchmarks are **tested only**.

### Current status

The initial spike landed its pure-Rust AST, canonical attribute handling, a direct MIR-to-AST vertical slice, the typed validator adapter, and cached runtime bitcode. The remaining work stays owned by this quest because the current adapter and direct parity evidence are still a vertical slice.

- Extend the adapter and typed emitter together for the instruction families used by the selected `spike` and `moq_wire` subjects, including aggregate and ABI cases.
- Run the accepted real functions through both the typed adapter and the independent text parser, compare SMT verdicts and negative controls, and record the parser lines that can then be retired.
- Migrate the remaining `node.rs`, `python.rs`, and `web.rs` helper templates only after each family has direct-adapter and LLVM-verifier evidence.

The current report in [`docs/mir2llvm-ir-spike.md`](/docs/mir2llvm-ir-spike.md) records the tested slice, the explicit full-migration NO-GO, and the subprocess/libLLVM decision.

## Related

- [C and web wrapper validation](/docs/mir2llvm.md#each-function-against-its-mir)

## Hosts

- linux - runs `mir2llvm-tv`, LLVM toolchain benchmarks, and `just ci`
