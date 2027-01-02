# [L] Decode and lower Rattle Coroutine (async fn) MIR through rattle-ir, rattle-lower, mir2llvm, and mir2llvm-tv

## Goal

Decode and lower Rattle `Coroutine` MIR (`Function.entry` resume header + `Statement::Label(u64)`) through [`rattle-ir`](/rattle-ir), [`rattle-lower`](/rattle-lower), [`mir2llvm`](/mir2llvm) (native hosted executables on `x86_64-linux`/`aarch64-linux`/`aarch64-darwin` plus `wasm32`/`snek js`), and [`mir2llvm-tv`](/mir2llvm-tv), backed by a deterministic poll/wake/cancellation/drop/panic conformance suite comparing every lowered coroutine against Rattle's MIR interpreter — keeping unsupported async boundary exports fail-closed by target and keeping optional `wasm32.c` panic diagnostic text separate so `.wasm` size budgets do not regress.

Non-goals: lifting upstream `async fn` contract/clause ceilings in `kixel-ai/rattle` (tracked upstream in [`kixel-ai/rattle#93`](https://github.com/kixel-ai/rattle/issues/93)), bundling optional `wasm32.c` panic diagnostic strings into the core coroutine lowering (keep separate so `.wasm` gzipped budgets stay intact), exposing unsound/unmodeled async FFI boundary exports without explicit target support, or shipping syntax-only lowering without `mir2llvm-tv` SMT validation and interpreter parity.

## Plan

Verified baseline on `main`:
- [`rattle-ir/src/pkg/wire.rs#L25`](/rattle-ir/src/pkg/wire.rs#L25) (`pub entry: Option<(Place<'a>, usize, u64)>`) and [`#L146`](/rattle-ir/src/pkg/wire.rs#L146) (`Statement::Label(u64)`) already model coroutine MIR on the wire, and [`rattle-ir/src/pkg/text.rs#L132-L137`](/rattle-ir/src/pkg/text.rs#L132-L137) + [`#L278`](/rattle-ir/src/pkg/text.rs#L278) already format `entry resume ...` and `label N`.
- [`rattle-ir/src/pkg/decode.rs#L219`](/rattle-ir/src/pkg/decode.rs#L219), [`#L307`](/rattle-ir/src/pkg/decode.rs#L307), [`rattle-ir/src/parse.rs#L521`](/rattle-ir/src/parse.rs#L521), and [`#L560`](/rattle-ir/src/parse.rs#L560) hard-refuse `"a coroutine"`, blocking any `async fn` crate (such as `klaw::Tasks` and the `snek js` playground) from reaching `rattle-lower`, `mir2llvm`, or `mir2llvm-tv`.
- [`mir2llvm/src/wasm32.c#L19-L21`](/mir2llvm/src/wasm32.c#L19-L21) traps via `__builtin_trap()`; keep any future panic-string diagnostic hook strictly separate/opt-in so `messages_fit_their_budget` ([`mir2llvm/tests/web.rs#L1305`](/mir2llvm/tests/web.rs#L1305), which enforces the 40 kB gzipped budget across 14 `moq_wire` `.wasm` + JS exports) is unaffected.
- **Coordination note:** [`/quest/m24/rattle-ir-and-fixtures.md`](/quest/m24/rattle-ir-and-fixtures.md) (PR `#1000`) ports `rattle-ir` to native Rattle; coordinate IR schema changes with it (or mirror any new `rattle-ir` representation cleanly in both crates) so Wave 2 parity never drifts.

Implementation steps:

1. **Decode, parse, and validate `Coroutine` MIR in [`rattle-ir`](/rattle-ir) and [`rattle-lower`](/rattle-lower):**
   - Lift the `"a coroutine"` refusals in [`rattle-ir/src/pkg/decode.rs#L219,L307`](/rattle-ir/src/pkg/decode.rs#L219) and [`rattle-ir/src/parse.rs#L521,L560`](/rattle-ir/src/parse.rs#L521), representing `entry` resume dispatch (`state` place, resume local, label count) and `Statement::Label(u64)` in `rattle-ir`'s typed AST/IR.
   - Enforce structural invariants fail-closed during decode/validation: unique contiguous `Label(0..labels)` matching `entry`, valid `state` place/type, no `Label` outside coroutine functions, no out-of-range resume state, and round-trip text print ↔ parse fidelity.
   - Thread coroutine functions through [`rattle-lower`](/rattle-lower) (monomorphization, effect analysis, deduplication keys, liveness/SSA/live-across-suspend locals, and surface classification — keeping unsupported async exports across C/JS/Rust FFI boundaries fail-closed by target with clear diagnostics).

2. **Lower coroutine resume dispatch and labels in [`mir2llvm`](/mir2llvm):**
   - Lower `entry` to an explicit LLVM `switch` dispatch on the coroutine state discriminant to entry + `Label(k)` basic blocks, with an explicit fail-closed trap/unreachable path on invalid/completed/panicked re-poll states matching Rattle's interpreter semantics exactly.
   - Ensure locals live in the coroutine state struct vs stack frame preserve exact alignment, aliasing, drop-on-cancel, and unwind/panic behavior across `-O0`..`-O3` on `x86_64-linux`, `aarch64-linux`, `aarch64-darwin`, and `wasm32` (`snek js`).
   - Keep `mir2rs` explicitly fail-closed (or clearly scoped) if `mir2rs` coroutine lowering is not part of this slice, rather than silently emitting broken Rust.

3. **Validate coroutine lowering in [`mir2llvm-tv`](/mir2llvm-tv):**
   - Extend [`mir2llvm-tv`](/mir2llvm-tv) (`source.rs`, `target.rs`, `lockstep.rs`, and `coverage.toml`) to model `entry` resume dispatch and `Statement::Label(u64)` control flow and SMT-validate pre-`opt` LLVM IR against Rattle MIR on both `x86_64-linux` and `wasm32`.
   - Add planted-bug negative controls in `mir2llvm-tv/tests/controls.rs` (e.g., swapped label target, missing state-discriminant update, broken re-poll trap) proving `mir2llvm-tv` catches mis-lowered coroutines.

4. **Deterministic conformance suite & verification (proven vs SMT-validated vs tested):**
   - **Proven (64-bit Rattle MIR):** Rattle MIR proofs of `async fn` fixtures in pinned `kixel-ai/rattle`.
   - **SMT-validated (`mir2llvm-tv`, pre-`opt` LLVM IR):** coroutine state-dispatch and label control-flow lowering on `x86_64-linux` and `wasm32`, plus negative controls.
   - **Tested only:**
     - Build a deterministic coroutine conformance suite exercising multi-yield poll/wake loops, nested `async fn` calls, early drop/cancellation at every yield point, re-poll after completion, panic/trap handling, and `klaw::Tasks`-style executor polling.
     - Compare every lowered coroutine function against Rattle's MIR interpreter (`mir/cases.txt`) across native hosted (`x86_64-linux`, `aarch64-linux`, `aarch64-darwin`) and `wasm32` (`snek js` Node + browser tests), verifying existing `moq_wire` web budget checks (`messages_fit_their_budget` at [`mir2llvm/tests/web.rs#L1305`](/mir2llvm/tests/web.rs#L1305)) remain green AND recording a gzipped `.wasm` + JS size baseline for a coroutine web package so coroutine codegen bloat is measured directly.
     - Add negative controls for malformed coroutine MIR (duplicate/missing/out-of-range labels, `Label` in non-coroutine function) and unsupported async FFI boundary exports.
     - Pass `just fix` and `nix develop --command quest gate just ci`.

## Closes

- [rattle-ir & mir2llvm: lower Rattle Coroutine (async fn) MIR (for klaw::Tasks and snek js playground)](https://github.com/kixel-ai/snek/issues/950)

## Related

- [Port rattle-ir and its fixture corpus to native Rattle](/quest/m24/rattle-ir-and-fixtures.md) - concurrent Wave 2 port of `rattle-ir` (PR `#1000`); keep coroutine IR representation synchronized
- [`kixel-ai/rattle#93`](https://github.com/kixel-ai/rattle/issues/93) - upstream `async fn` contract/clause limits (not a blocker for basic MIR lowering)

## Hosts

- linux
- macos - verifies hosted `aarch64-darwin` coroutine execution
- x86_64 - runs `mir2llvm-tv` SMT validation, native hosted + `wasm32`/`snek js` coroutine conformance suite, and `just ci`
- aarch64 - verifies native hosted `aarch64-linux` coroutine execution
