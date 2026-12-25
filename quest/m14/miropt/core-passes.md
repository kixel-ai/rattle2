# [L] Prove MIR→MIR DCE, copy/constant folding, and function deduplication

## Goal

`rattle/miropt` reads `mirtext` MIR, runs three verified MIR→MIR passes (dead-code/dead-drop elimination, copy/constant/construct-extract folding, and syntactic function deduplication) with a proven refinement theorem (`Within orig → Within opt` on covered functions), and emits valid `mirtext` MIR consumable by `rattle/mir2wasm`, `mir2js`, `mir2wasmgc`, and `mir2llvm`.

## Plan

**Refinement harness and MIR round-trip**

- Define `rattle/miropt` in native Rattle, sharing or extending [`rattle/mir2wasm/src/mir.rt`](/rattle/mir2wasm/src/mir.rt) and reusing [`Runs.antt`](/rattle/mir2wasm/specs/Runs.antt)'s `Within` predicate against `RattleDenotation`.
- State compositional refinement: `Refines orig opt` says every finite, fault-free run of `orig` meeting `Ensures` under `Aborts` implies the same for `opt` (so deleting a dead `.strict` op whose overflow would have been `fault` strictly refines semantics). Prove transitivity so passes compose without extra work.
- Preserve uncovered statements/items (`vector`, `atomic`, `bulk`, `dyn`, `transmute`, `thread_local`, `statics`) verbatim as opaque barriers in the `mirtext` round-trip printer so real crates (`moq_wire`, `moq_route`) pass through cleanly, while `--covered` accurately reports which functions have a complete refinement proof.

**Verified passes**

- **Pass 1 — Dead code, dead drops, and empty calls:** remove unused pure/`.strict` `Assign`s, prune statements after `return`/`exit`/`abort`/`unreachable`, fold `cond 0:bool`/`cond 1:bool` (eliminating statically-zero drop flags), and delete calls to empty `return 0:unit` destructors. Prove via live-variable agreement induction.
- **Pass 2 — Copy propagation and constant / construct-extract folding:** substitute `_a = _b` copies, fold constant unary/binary/cast/switch ops, and fold `extract (construct ty v args) v i → args[i]` and `variant_of (construct ty v args) → v`.
- **Pass 3 — Syntactic MIR function deduplication:** partition alpha-equivalent functions (mirroring `fold.rs` at the MIR level) and rewrite calls to one representative; prove via step-indexed bisimulation on `calls`.

**Checks and measurements**

- Compose `rattle/miropt` directly before [`rattle/mir2wasm`](/rattle/mir2wasm) and prove the combined pipeline still satisfies `Means.IsRight` on `spike` and `varint`.
- Plant unsound bugs in each pass (e.g., deleting a live store, folding `cond` to the wrong branch, merging two non-equivalent functions, folding a wrapping op wrongly) and verify Rattle refuses every proof.
- Run differential parity on `spike`, `varint`, `comb`, `moq_auth`, and `moq_wire` (comparing unoptimized vs `miropt`-optimized MIR through `mir2wasm`, `mir2js`, and `mir2llvm`), and report function-count reduction, code-size delta, `mir2llvm` compile-time delta, and AnTT proof lines/CPU seconds in [`README.md`](/README.md).

**Decisions**

- Decided 2026-12-25: ✅ build `rattle/miropt` as a full MIR→MIR pipeline (`mirtext` in → verified passes with opaque-op barriers → `mirtext` out) shared across all backends (rejected: keeping optimization internal to `rattle/mir2wasm` only; relying solely on unverified Binaryen `wasm-opt`).

## Related

- [Spike mir2wasmgc](/quest/m14/mir2wasmgc-spike.md) - consumes `miropt` output
- [Close parse.rt trust gap](/quest/m17/mir2wasm-canonical-mir.md) - shares canonical binary MIR encoding with `miropt`

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
