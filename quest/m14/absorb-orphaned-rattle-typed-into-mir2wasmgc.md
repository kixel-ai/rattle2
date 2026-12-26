# [S] Absorb orphaned rattle-typed into mir2wasmgc and delete dead mir2js abstractions

## Goal

Delete the orphaned single-consumer workspace crate [`rattle-typed`](/rattle-typed/Cargo.toml) by folding its surviving modules directly into [`mir2wasmgc`](/mir2wasmgc/Cargo.toml), and delete the dead `mir2js`-era abstractions (`trait Unit` slot-slicing and JavaScript-string `Facts`) that no remaining backend uses.

Non-goals: rewriting [`mir2wasmgc/src/host.rs`](/mir2wasmgc/src/host.rs) or [`mir2wasmgc/src/describe.rs`](/mir2wasmgc/src/describe.rs) onto `rattle-lower::ExportSchema` (avoiding speculative churn across 7 active `m14` WasmGC quests while pointer-graph `Var` polymorphism is still evolving), or changing WasmGC runtime ABI/enum layout.

Proven vs tested: Rattle proves 64-bit MIR; `mir2wasmgc` and its absorbed analyses are **tested** only against Rattle's interpreter and JS/WasmGC engines.

## Plan

### Why this pays back immediately

- [`rattle-typed`](/rattle-typed/Cargo.toml) existed solely to share pointer-flow and value-fact passes between `mir2js` and `mir2wasmgc`. After `mir2js` was deleted, `mir2wasmgc` is its **sole consumer** in the entire workspace, yet every `m14` WasmGC change still crosses a dead crate boundary and carries two `mir2js`-only abstractions:
  - [`rattle-typed/src/vars.rs`](/rattle-typed/src/vars.rs) defines a generic `trait Unit` (`const COUNTS_TELL: bool`, `fn slots()`, `fn starts()`) plus multi-slot prefix-splitting (`short_counts`) built exclusively for `mir2js`'s flat typed-array slot slicing. Its only impl in [`mir2wasmgc/src/shape.rs`](/mir2wasmgc/src/shape.rs) hardcodes `COUNTS_TELL = true`, `slots() = 1`, and `starts() = (self == other)`.
  - [`rattle-typed/src/facts.rs`](/rattle-typed/src/facts.rs) tracks value provenance via JavaScript expression strings (`pub const ADDRESS: &str = "rs.ADDRESS"`, `is_plain()` checking `_`, `$`, `.`), forcing [`mir2wasmgc/src/ir.rs`](/mir2wasmgc/src/ir.rs) to carry `Val { name: String, code: Vec<Expr> }` solely to stringify WasmGC locals for `Facts`.

### Implementation

1. **Move `rattle-typed` into `mir2wasmgc` and remove all `rattle-typed` crate references:**
   - Move `flow.rs`, `fold.rs`, `instead.rs`, `instead.mir`, `vars.rs`, and `facts.rs` from `rattle-typed/src/` into `mir2wasmgc/src/` (and `rattle-typed/tests/flow.rs` into `mir2wasmgc/tests/`).
   - Remove `rattle-typed` from [`mir2wasmgc/Cargo.toml`](/mir2wasmgc/Cargo.toml) and root [`Cargo.toml`](/Cargo.toml), and delete `rattle-typed/`.
   - Remove `../rattle-typed` from `lib.fileset.unions` in [`snek/package.nix`](/snek/package.nix).
   - Remove `"rattle-typed"` from `embedded_rattle_paths()` in [`snek/src/tester/test.rs`](/snek/src/tester/test.rs).
   - Remove `"rattle-typed/**"` from setup `inputs`, `[tests.tools]` `paths`, and `[tests.mir2wasmgc]` `paths`, and remove `-p rattle-typed` from `[tests.tools]` `run` in [`quest.toml`](/quest.toml).
   - Update links to `rattle-typed` and `rattle-typed/src/instead.mir` in [`README.md`](/README.md) (pointing to `mir2wasmgc` and `mir2wasmgc/src/instead.mir`), and update any remaining open quest links referencing `rattle-typed/` (such as `quest/m14/wasmgc-pointer-arithmetic-and-bulk-copy.md` if still open when implemented).
2. **Delete dead `mir2js` abstractions in the absorbed modules:**
   - In `vars.rs`, delete `trait Unit` (`COUNTS_TELL`, `slots()`, `starts()`) and multi-slot prefix splitting (`short_counts`), operating directly on `mir2wasmgc`'s concrete pointer-graph node type.
   - In `facts.rs`, [`mir2wasmgc/src/ir.rs`](/mir2wasmgc/src/ir.rs), and [`mir2wasmgc/src/body.rs`](/mir2wasmgc/src/body.rs), replace JS expression strings (`ADDRESS = "rs.ADDRESS"`, `is_plain()`, `Val.name: String`) with a typed `FactKey` enum (`Local(usize)`, `Address`, etc.) so WasmGC locals are no longer stringified into JS identifiers.

### Checks

- Verify `rattle-typed/` is removed from the workspace, `snek/package.nix` evaluates cleanly, and `snek`'s `tools` test suite (`snek/src/tester/test.rs`) passes.
- Run the full `mir2wasmgc` test suite (`programs`, `crates`, `web`, `refuse`, plus absorbed `flow` tests) comparing every translated export against Rattle's interpreter across configured JS engines, and run `quest check`.
- Confirm `grep -rn 'rs\.ADDRESS\|COUNTS_TELL\|short_counts\|rattle-typed\|rattle_typed' mir2wasmgc/ snek/ quest.toml README.md` returns zero stale references.

## Related

- [Retire mir2wasmgc pure-WasmGC mode and collapse 4-mode test matrix](/quest/m14/retire-wasmgc-pure-mode.md) - complementary dead-code removal in `mir2wasmgc`
- [Wrap and verify MoQ's proven cores for the web](/quest/m14/web-cores.md) - primary consumer of `mir2wasmgc`

## Hosts

- linux - runs `mir2wasmgc` suites against committed/fetched MIR (`azure-arm`, `fedora`, or `desktop`)
