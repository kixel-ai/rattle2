# [S] Index mirtext units by ItemId and name for O(F) MIR serialization

## Goal

Eliminate the `O(F^2)` reachable-item scan and `O(W * F)` export-name scan in [`rattle/mirtext/src/print.rt`](/rattle/mirtext/src/print.rt) by indexing `Unit` functions and declarations once per `print()` call, producing byte-for-byte identical `.rpkg.zst` output with zero `.rpkg.sha256` churn or AnTT proof re-runs.

Non-goals: changing the `.rpkg.zst` JSON schema or wire format, altering `rattle/mirtext/src/interface.rt` (covered by [`mir2rs-mirtext-and-rattle-ir-soundness.md`](/quest/m12/mir2rs-mirtext-and-rattle-ir-soundness.md)), or proving `mirtext` in AnTT (it remains `#![dialect(Rust)]`, tested only).

## Plan

Decided 2026-12-25: ✅ build read-only `HashMap` indices over `units` at the start of `print()` in [`rattle/mirtext/src/print.rt`](/rattle/mirtext/src/print.rt) while keeping exact BFS `Queue` traversal order and wire-format output unchanged (rejected: rewriting the `.rpkg.zst` wire format or binary encoding, which would churn every committed `.rpkg.sha256` across repositories; rejected: leaving `reached()` scanning all `units` and `unit.functions()` per item, which scales quadratically to millions of scans on large codec crates).

Implementation:

- **Pre-index `units` in [`rattle/mirtext/src/print.rt`](/rattle/mirtext/src/print.rt):**
  - At the start of `print(units, hints, wanted)`, build three maps in a single `O(F + D)` pass over `units`:
    - `functions_by_id: HashMap<u64, Vec<(usize, usize)>>` mapping `ItemId::to_bits()` to `(unit_idx, func_idx)` (preserving multi-hit iteration order if any `ItemId` ever appears in more than one unit).
    - `decls_by_id: HashMap<u64, Vec<usize>>` mapping declaration `ItemId::to_bits()` to `unit_idx` (so neither `reached()` nor `reached_type()` iterates every `unit` in `units`).
    - `functions_by_name: HashMap<String, Vec<ItemId>>` mapping `printer.names.get(it.id())` to matching function `ItemId`s so resolving `wanted` is `O(W)` instead of `O(W * F)`, preserving the exact `"the program has {} functions named {name}"` error when `found.len() != 1`.
  - Replace the nested `for unit in units { for it in unit.functions() { if it.id() == id ... } }` scan in `Printer::reached()` and the `for unit in units` scan in `Printer::reached_type()` with `O(1)` map lookups over the prebuilt indices.
  - Keep `Queue` insertion order, item JSON ordering, and `slice()` filtering semantics untouched so emitted JSON and `.slice` outputs remain byte-for-byte identical.
- **Proven vs tested & verification:**
  - **Proven:** nothing new (`rattle/mirtext` is `#![dialect(Rust)]`, outside Rattle's AnTT proofs; no `.rt` crate contracts or proofs change). **Tested only:** `mirtext` serialization and `rattle-ir` decoding.
  - Run `just prove --check` on x86-64 Linux (confirming `mirtext` rebuilds, `print` steps pass, and zero committed `rattle/**/mir/rpkg.sha256` files change).
  - Time `mirtext package` before and after on large crates (`moq_session`, `kuic_endpoint`, `kuic_connection`) and run `just test-prove` and `just ci`.

## Related

- [Single-pass rpkg JSON parsing and trait-indexed vtable fixpoint in rattle-ir](/quest/m13/rattle-ir-single-pass-pkg-and-indexed-mono.md) - complementary linear-time package decoding and monomorphization in `rattle-ir`
- [Close mir2rs, rattle/mirtext, and rattle-ir soundness and parity gaps](/quest/m12/mir2rs-mirtext-and-rattle-ir-soundness.md) - fixes `rattle/mirtext/src/interface.rt` independently

## Hosts

- linux - `rattle/mirtext` is `#![dialect(Rust)] #![targets("x86_64-linux")]` and builds via Rattle on x86-64 Linux
- x86_64
