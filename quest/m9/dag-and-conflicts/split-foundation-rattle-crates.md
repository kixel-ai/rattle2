# [M] Split slab_store from slab and kuic_varint from kuic_base

## Goal

Cut proof and MIR rebuild fan-out across the two widest bundled foundation crates in `rattle/` without breaking any generated Rust, FFI, or JS public API: extract `rattle/slab_store` (`store`, zero dependencies) from [`rattle/slab`](/rattle/slab) (`arena` + `cache` + `policy` — cutting `arena`/`cache`/`policy` edit blast radius ~10× from 44 crates / 12 MIR programs to ~2 crates / 1 MIR since all 6 direct Rattle dependents import only `slab::store`), and extract `rattle/kuic_varint` (`varint` + `coding`, zero dependencies) from [`rattle/kuic_base`](/rattle/kuic_base) (`range_set` + `array_range_set` + `store` — removing `rangemap` from 25+ varint/coding-only QUIC and MoQ crates).

Non-goals: changing the generated Rust package names (`generated/slab`, `generated/kuic_base`), breaking any exported Rust/C/C++/Go/Python/TypeScript symbol or signature, adding `program-deps` (owned by [`snek-program-deps`](/quest/m9/dag-and-conflicts/snek-program-deps.md)), or splitting `rattle/moq_session`.

## Plan

Decided 2026-12-25:
- ✅ Keep `rattle/slab` and `rattle/kuic_base` as the `[rs]`/`[js]` program facades that depend on `slab_store` and `kuic_varint` respectively and re-export their public items (using `mir2rs`'s existing multi-crate `[rs] exports` support and `kuic_base/src/plain.rt`'s existing wrappers), so zero downstream Rust, `ffi/`, `snek-ffi`, `mir2js`, or `moq` consumers break (rejected: creating new `generated/slab_store` / `generated/kuic_varint` packages or renaming public Rust/FFI symbols).
- ✅ Update only `rattle/slab/api.json`'s `"crates"` provenance array if `snek-ffi` records `"slab_store"` alongside `"slab"`, verifying that all exported record/object/function paths (`["slab", "StreamSlab"]`, `["slab", "SliceRef"]`, etc.) and generated C/C++/Go/Python/TypeScript APIs stay identical.

Implementation:

- **Extract `rattle/slab_store` from [`rattle/slab`](/rattle/slab):**
  - Move only `store.rt` (which has zero `crate::` imports) and its corresponding `specs/` and `proofs/` files (`Stores.antt`, `Zeroed.antt`, `Readers.antt`, etc.) from `rattle/slab` into new library crate `rattle/slab_store` (`deps = []`, `#![never_panics]`, no `#![targets(..)]` so 32-bit proofs remain valid). Promote `SliceRef::slab(&self) -> u32` from `pub(crate)` to `pub` inside `slab_store` so `slab::cache` can still read it across the crate boundary while keeping it unexported in `rattle/slab/snek.toml` `[rs] exports`.
  - Keep `arena.rt` (which imports `policy::{Pool, Weight}`), `cache.rt`, and `policy.rt` in `rattle/slab`, have `rattle/slab` depend on `slab_store` (`deps = ["slab_store", ...]` — keeping `record` in `deps` or `program-deps` depending on whether [`snek-program-deps`](/quest/m9/dag-and-conflicts/snek-program-deps.md) has landed), re-export `pub use slab_store::store;` if internal modules expect it, and update `rattle/slab/snek.toml` `[rs] exports` to reference `slab_store::store::impl-SliceRef::len` and `slab_store::store::impl-StreamSlab::*`.
  - Switch all 6 direct Rattle dependents that import only `slab::store` (`rattle/cancellation`, `rattle/kuic_buffer`, `rattle/track_datagrams`, `rattle/track_engine`, `rattle/track_parts`, `rattle/worker`) from `slab` to `slab_store` (updating `use slab::store` -> `use slab_store::store` in `.rt` and `.antt` imports).
  - Update `[oracle.files]` in `rattle/slab_store/snek.toml` and `rattle/slab/snek.toml` so `just drift` tracks each original `moq-net` file under the crate that owns it.
- **Extract `rattle/kuic_varint` from [`rattle/kuic_base`](/rattle/kuic_base):**
  - Move `varint.rt`, `coding.rt`, and their corresponding `specs/`, `lemmas/`, and `proofs/` files into new library crate `rattle/kuic_varint` (`deps = []`, `#![never_panics]`, no `#![targets(..)]`).
  - Have `rattle/kuic_base` depend on `kuic_varint` and `rangemap` (and `record` or `program-deps = ["record"]`), keeping `range_set`, `array_range_set`, `store`, `plain`, `script`, and `calls` in `rattle/kuic_base` (its `[rs] exports` in `kuic_base::plain::*` and `kuic_base::script::*` stay path-identical).
  - Switch all direct Rattle dependents of `kuic_base` that use only `varint` and/or `coding` (and never `range_set`/`array_range_set`/`store`) to depend on `kuic_varint` instead of `kuic_base`, dropping `kuic_base` (and transitive `rangemap` where otherwise unused) from their `snek.toml` chains.
  - Update `[oracle.files]` in `rattle/kuic_varint/snek.toml` and `rattle/kuic_base/snek.toml` so `just drift` covers every ported `kuic` file with zero duplicates or omissions.
- **Prove, refresh MIR, and verify parity:**
  - Run `just prove slab_store slab kuic_varint kuic_base` and `just mir --upload slab_store slab kuic_varint kuic_base` (plus all affected downstream MIR programs).
  - If `rattle/slab/api.json` changes its `"crates"` metadata field, refresh it and confirm via `snek-ffi/tests/committed.rs` and `diff` on generated C/C++/Go/Python headers that zero public API symbols changed.
- **Verification (proven for Rattle MIR; tested for generated Rust/FFI/JS):**
  - Verify Rattle dependency fan-out after the split: `slab` has 0 downstream Rattle crates outside its own tests/programs, and `kuic_base` + `rangemap` no longer appear in `snek list` for varint/coding-only crates (e.g., `moq_wire`, `kuic_fields`, `kuic_tokens`).
  - Run `just drift`, `just prove --check`, and `just ci`.

## Hosts

- linux - requires Rattle on x86-64 Linux to prove new library crates, re-prove dependents, refresh `mir/`, and upload MIR
- x86_64

## Related

- [Add program-deps to snek.toml and prune redundant Rattle deps](/quest/m9/dag-and-conflicts/snek-program-deps.md) - complementary Rattle DAG cleanup; lands cleanly in either order
- [Several paths, as kuic has them](/quest/m10/kuic-connection.md) - touches `kuic_connection` (verify clean merge if `kuic_connection` updates `kuic_base` imports)
