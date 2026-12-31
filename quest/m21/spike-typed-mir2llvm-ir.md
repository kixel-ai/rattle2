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

This PR completes the tested load/return/GEP vertical slice and the report's
subprocess/runtime measurements. `mir2llvm-ir` prints the typed syntax used by
the slice, and `mir2llvm-tv::from_ir` converts that syntax without invoking the
text parser. The production `spike::impl-Rect::width`,
`moq_coding::hop::impl-Hop::id`, and nonzero-field fixture run through both
representations, with equal settled checker verdicts and wrong-module
refutations. Node pointer-array wrappers remain emitter-only because the
independent parser still refuses pointer steps. The full migration remains
NO-GO, and no public wire or API schema changed.

Remaining work stays in this quest for a later increment with a real producer
and parity evidence for each family

- Extend the adapter and typed emitter together for an accepted aggregate, ABI,
  arithmetic, cast, or control-flow production function. Keep each family
  fail-closed and add a direct-versus-text parser parity test, LLVM verifier
  check, settled SMT verdict comparison, and a wrong-module refutation before
  retaining it.
- Migrate the remaining `node.rs`, `python.rs`, and `web.rs` helper templates
  only after their instruction families have direct-adapter and verifier
  evidence. Add the JNI pointer-step rule in its owning quest before bringing
  the Node pointer-array wrapper into the direct adapter.
- Retire text-parser lines only after the typed path covers every producer that
  uses them and the real-subject coverage gate records the new boundary.

The report in [`docs/mir2llvm-ir-spike.md`](/docs/mir2llvm-ir-spike.md) records
the tested slice, the explicit full-migration NO-GO, and the subprocess/libLLVM
decision.

## Related

- [C and web wrapper validation](/docs/mir2llvm.md#each-function-against-its-mir)

## Hosts

- linux - runs `mir2llvm-tv`, LLVM toolchain benchmarks, and `just ci`
