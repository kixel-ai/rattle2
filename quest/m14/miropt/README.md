# Self-hosting verified MIR→MIR optimizer (`rattle/miropt`)

## Goal

A standalone Rattle crate `rattle/miropt` takes `mirtext` MIR, runs semantics-preserving MIR→MIR optimization passes proven against Rattle's own MIR denotation (`Within orig → Within opt`), reports per-function proof coverage (`--covered`), and prints valid `mirtext` MIR back out so `mir2wasm`, `mir2wasmgc`, `mir2js`, and `mir2llvm` all benefit from one verified optimizer.

Non-goals: proving optimizations over uncovered constructs (`vector`, `atomic`, `dyn`, `bulk`), which pass through untouched as opaque barriers; full interprocedural integer range analysis (only `mir2js` needs 53-bit float ranges).

## Plan

- **Why MIR→MIR:** Rattle's printed MIR is unoptimized (un-inlined 1-line `core` wrappers like `RefSlice::len`, dead `.strict` bounds-check residue, statically-zero drop flags, non-escaping `with_storage`, and tens of thousands of duplicate monomorphized functions). Proving refinement passes where source and target share `RattleLanguage.Syntax` and `RattleDenotation` avoids all byte-layout and stack-machine proof overhead, composes transitively across passes, and plugs directly in front of [`rattle/mir2wasm`](/rattle/mir2wasm)'s `IsRight` theorem.
- **Opaque-op barriers:** functions containing constructs outside the proven subset (`vector`, `atomic`, `bulk`, `dyn`, floats before float coverage) preserve those statements verbatim as barriers so local passes still shrink real crates like `moq_wire` and `moq_route`, while `--covered` marks only fully covered functions as proven-refining.
- **Explicit trust boundary:** `rattle/miropt` proves refinement on its internal MIR representation under [`Runs.antt`](/rattle/mir2wasm/specs/Runs.antt)'s `Within` predicate (which is not yet tied to Rattle's own contract-verification judgment); `mirtext` parsing/printing, `Runs.antt`, and downstream non-verified backends (`mir2wasmgc`, `mir2js`, `mir2llvm`) stay tested/trusted.
