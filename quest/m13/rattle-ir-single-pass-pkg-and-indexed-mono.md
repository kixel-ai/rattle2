# [M] Single-pass rpkg JSON parsing and trait-indexed vtable fixpoint in rattle-ir

## Goal

Eliminate two verified super-linear/redundant compiler-pipeline bottlenecks in [`rattle-ir`](/rattle-ir): remove the redundant second full-document JSON parse in [`rattle-ir/src/pkg.rs`](/rattle-ir/src/pkg.rs), and replace the global `O(|Items| * |VTables|^2)` vtable fixpoint re-walk and linear `candidates()` scan in [`rattle-ir/src/mono/lower.rs`](/rattle-ir/src/mono/lower.rs) with incremental per-trait vtable indexing and targeted waiter wakeups while keeping lowered `MonoProgram` output deterministic and byte-identical for all backends.

Non-goals: changing the `.rpkg.zst` JSON wire format or relaxing `#[serde(deny_unknown_fields)]`, splitting `rattle-ir` into `rattle-typed`/`rattle-lower` (owned by [`split-rattle-ir-layers.md`](/quest/m9/dag-and-conflicts/split-rattle-ir-layers.md)), replacing `*const` AST maps or untyped payloads (owned by [`rattle-ir-typed-invariants-and-ids.md`](/quest/m13/rattle-ir-typed-invariants-and-ids.md)), or touching `mir2rs` (which inherits these speedups automatically after [`mir2rs-on-rattle-ir.md`](/quest/m13/mir2rs-on-rattle-ir.md)).

## Plan

Decided 2026-12-25:
- ✅ Keep `#[serde(deny_unknown_fields)]` on `Whole` and every nested struct in [`rattle-ir/src/pkg.rs`](/rattle-ir/src/pkg.rs), deserialize `Whole`/`Bare` (carrying `schema_version: u32`) in a **single** `serde_json` pass on the happy path, and invoke `deserialize::<Version>(json)` **only on error** so unsupported `schema_version` packages still report the exact schema-version mismatch error (rejected: always running two full `serde_json` passes over multi-MB packages; rejected: writing a bespoke manual `MapAccess` visitor that duplicates `serde` derive logic and weakens `no_field_can_be_left_out_or_added`).
- ✅ Index discovered `VTable`s incrementally by `(trait_name, Option<part_index>)` inside `Lowerer::table()` and subscribe each `Item` only to the exact `(trait_name, part)` keys it queries in `candidates()`, waking only subscribed items in original discovery order when matching tables are added (rejected: re-running every `dyn`-touching item whenever any unrelated trait's vtable is discovered; rejected: changing `MonoProgram.items` or ID numbering order).

Implementation:

- **Single-pass `.rpkg` JSON deserialization ([`rattle-ir/src/pkg.rs`](/rattle-ir/src/pkg.rs)):**
  - Keep `schema_version: u32` on `Whole` (and add `schema_version: u32` to `Bare`, using a small private `trait HasVersion { fn schema_version(&self) -> u32; }` implemented by `Whole` and `Bare`).
  - In `parse<'a, T: Deserialize<'a> + HasVersion>(json: &'a [u8]) -> Result<T>`:
    1. Run `deserialize::<T>(json)` once.
    2. On `Ok(value)`: if `value.schema_version() != SCHEMA_VERSION`, return the exact `"this package has the schema version {}, and this only reads {SCHEMA_VERSION}"` error; otherwise return `Ok(value)`.
    3. On `Err(err)`: fall back to `deserialize::<Version>(json)` solely on the error path; if that parses a `version.schema_version != SCHEMA_VERSION`, return the exact version-mismatch error before returning `damaged(err)` (preserving `rattle-ir/tests/pkg.rs::another_version_is_refused_whatever_it_has` for v0/v2 packages with unknown or changed fields).
  - Compatible in either landing order with [`packaging-and-rpkg-compat.md`](/quest/m9/consumer-seams/packaging-and-rpkg-compat.md)'s optional `Whole.metadata` field.
- **Trait-indexed vtable map and targeted fixpoint wakeup ([`rattle-ir/src/mono/lower.rs`](/rattle-ir/src/mono/lower.rs), or `rattle-lower/src/mono/lower.rs` if [`split-rattle-ir-layers.md`](/quest/m9/dag-and-conflicts/split-rattle-ir-layers.md) has landed):**
  - When `Lowerer::table(witness)` registers a new `VTableId`:
    - Record `(trait_of(witness), None) -> (id, witness)` in `tables_by_trait: HashMap<(String, Option<usize>), Vec<(VTableId, Id)>>` (already resolved cleanly because `table()` calls `self.types.part(witness, 0, 0)`).
    - Inspect the impl's `parts` (`0..parts.len()`): for each part index `idx` whose resolved `part(witness, idx, 0)` is a `Type::Witness(..)`, resolve `trait_of(part_witness)` and append `(id, part_witness)` under `(super_trait_name, Some(idx))` (recording any `Err` for `Some(idx)` so broken supertrait witnesses propagate the exact same error on lookup).
  - Replace `Lowerer`'s single `listed: Option<usize>` watermark with per-item subscriptions: during `read(item)`, record each `(trait_name, part)` key queried via `candidates()` alongside the slice length observed at that call, and register `item`'s index in `waiters: HashMap<(String, Option<usize>), Vec<usize>>` (deduplicated per item/key).
  - In `candidates(trait_name, part)`, return the pre-indexed matching entries in `O(|matching|)` instead of linearly scanning `0..self.tables.len()`.
  - In `Lowerer::run()`, whenever `table()` appends to `tables_by_trait[key]`, mark only `waiters[key]` indices dirty (in a `Vec<bool>` / `BTreeSet<usize>`). On each outer fixpoint iteration, re-read only dirty item indices in original `read` order (draining `self.queue` first just as today) until no dirty items remain — preserving exact `MonoProgram.items`, `MonoFuncId`, `DispatchId`, and `VTableId` ordering.
- **Proven vs tested & verification:**
  - **Proven:** only input 64-bit Rattle MIR (unchanged). **Tested only:** `rattle-ir` package decoding and monomorphization.
  - Verify `rattle-ir/tests/pkg.rs` (including `another_version_is_refused_whatever_it_has`, `json_that_is_cut_or_goes_on_is_refused`, and `no_field_can_be_left_out_or_added`) passes unchanged, and add a regression test confirming `pkg::program` (`Bare`) rejects missing or non-1 `schema_version` identically.
  - Add a unit test in `rattle-ir/src/mono/test.rs` with many independent traits/vtables verifying that adding a vtable for trait `A` does not re-read functions/dispatches querying trait `B`, and verifying identical `MonoProgram` output (functions, dispatches, vtables, item order) and supertrait-part error parity against existing crates (`mir2llvm`, `mir2js`, `snek-ffi`).
  - Measure `.rpkg` parse time and `mono::lower` time before and after on large crates (`moq_session`, `kuic_endpoint`, and a synthetic multi-trait MIR fixture), and run `just ci`.

## Related

- [Index mirtext units by ItemId and name for O(F) MIR serialization](/quest/m9/mirtext-linear-indexing.md) - complementary `O(F)` serialization on the producer side
- [Split rattle-ir into core, rattle-typed, and rattle-lower crates](/quest/m9/dag-and-conflicts/split-rattle-ir-layers.md) - moves `mono/lower.rs` into `rattle-lower` if landed first
- [Harden crates.io materialization, translator cache keys, and rpkg metadata envelope](/quest/m9/consumer-seams/packaging-and-rpkg-compat.md) - adds `Whole.metadata` to `rattle-ir/src/pkg.rs` independently
- [Make rattle-ir invariants unrepresentable, replace pointer maps with dense IDs, and centralize stdlib paths](/quest/m13/rattle-ir-typed-invariants-and-ids.md) - later post-graduation AST/ID refactor over `rattle-ir`

## Hosts

- linux - runs from fetched MIR on `azure-arm`, `fedora`, or `desktop`
- macos - `mini`, for the same checks
