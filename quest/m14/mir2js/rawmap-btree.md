# [L] Single-copy JS B-tree at the RawMap boundary

## Goal

Eliminate `BTreeMap` monomorphization bloat (415 kB / 53% of `moq_route`, 84 kB of `qmux`, 54 kB of `moq_track`, and 64 kB of `moq_wire` gzipped) and close the 3–18× performance gap to `rust2`'s TypeScript B-tree by plugging one ~250-line monomorphic JS B-tree in `js_std` into Rattle's internal `RawMap` boundary.

Non-goals: replacing `HashMap` or `dyn` (still refused by name until a shipping crate uses them), or proving the JS B-tree in Rattle.

## Plan

Decided 2026-12-25: ✅ replace Rattle's internal `RawMap` core (~12–15 primitives) with one monomorphic JS B-tree in `js_std`, keeping `BTreeSet`, `Entry`, `Keys`, `Values`, and thin outer wrappers as translated MIR (updating the 2026-12-24 translated-maps decision if `mir2js` stays after [the WasmGC spike](/README.md#straight-to-webassembly-gc); rejected: keeping 74 monomorphized Rattle `BTreeMap` copies per [PR #272](https://github.com/kixel-ai/rattle2/pull/272)'s advisor note; single-copy stride-erased Rattle MIR `BTreeMap`; proving a new `rattle/js_btree`; running a throwaway spike before locking).

- **Why the `RawMap` boundary stays small:**
  - [PR #272](https://github.com/kixel-ai/rattle2/pull/272) deferred replacing `BTreeMap` assuming 72 handwritten JS functions would be needed. Auditing `moq_route`, `qmux`, `moq_track`, and `moq_wire`'s MIR shows Rattle already funnels `BTreeMap`, `BTreeSet`, `Entry`, and iterators through `std::collections::btree_map::RawMap`.
  - Intercepting the ~12–15 `RawMap` operations (`new`, `len`, `get`/`get_by`, `get_mut`/`get_mut_by`, `insert`/`insert_by`, `remove`/`remove_by`, `pop_first`, `first_key_value`, `get_key_value`, `remove_entry`, `duplicate`, `hold`/`hold_by`/`insert_at`/`remove_at`, and range/cursor iteration `iter`/`iter_mut`/`range_by`/`into_iter` with `next` and `next_back`) eliminates all 322 monomorphized `btree_map::*` functions (`row`, `room`, `block`, `search`, `node`, `position`, `shifting`, `leaves`, `edges`, `ranges`, `walks`, `runs`, `editing`, `lending`) and deletes `rattle-ir/src/typed/instead.mir`'s `Block`/`shifting` B-tree shims.
- **Zero-copy `[block, idx]` value storage:**
  - Implement a single monomorphic JS B-tree (`B=11` or `B=16`, separate `keys` and `vals` arrays and optional `children` on a monomorphic `Node` class) in `mir2js/runtime/rs/` (shipped in `js_std`), taking a comparator function `cmp(a, b) -> -1 | 0 | 1` (using fast direct JS `<` for scalar keys and the translated `Ord::cmp` for compound/string keys).
  - Store each multi-slot value `V` in its own `Slots` array (`node.vals[i]`, or inline in `node.vals` for 1-slot scalars) so `get_mut` returns `[node.vals[i], 0]` (or `[node.vals, i]`) with zero copies and full compatibility with `mir2js`'s `[block, idx]` interior pointers and `Entry` mutations.
  - Pin every intercepted `std::collections::btree_map::*` MIR item by hash (as `rattle-ir/src/typed/instead.rs` does today) so an upstream Rattle stdlib change fails translation loudly until audited.
- **Exported map surface:**
  - Expose a `BTreeMap<K, V>` handle class in `js_std`'s `values.ts` (aligned with [the unified `Api` quest](/quest/m14/mir2js/unified-api-and-js-std.md), including `[Symbol.dispose]()`) for crates whose public API crosses a map (such as `moq_auth`'s `Grant` holding `BTreeMap<String, String>`).
- **Extend `rattle/collections` coverage for multi-slot, nested, and `Arc` map values:**
  - Every map in [`rattle/collections/src/maps.rt`](/rattle/collections/src/maps.rt) currently holds only `u32` values (`Arc` and `swap` live outside maps in `shared.rt`), leaving the multi-slot `node.vals[i]` path, nested-map mutations, and map-value drops untested there.
  - Add proven scripts and recorded calls in `rattle/collections` exercising maps with multi-slot struct values (including `get_mut` in-place field mutation and `swap`), nested maps (`BTreeMap<K, BTreeMap<...>>`), and `Arc` values inside maps (verifying refcounts across overwrite, `remove`, `pop_first`, and map drop). Prove `rattle/collections`, regenerate (`just mir collections`), and upload (`just upload collections`) its MIR.
- **Proven vs tested & checks:**
  - **Proven** by Rattle: every caller's MIR against `BTreeMap`'s contracts and the new `rattle/collections` test scripts. **Tested only:** the JS `RawMap` B-tree, comparator bridge, and cursor/iterator adapters.
  - Replay all recorded calls and random scripts of the extended `rattle/collections` (`u64`, `(i64, u64)`, `String`, multi-slot structs, nested maps, `Arc` values, swapped values) and all seven MoQ cores in Node, Bun, headless Chromium, and Node debug builds.
  - Add differential and unit tests for the JS B-tree covering node splits, forward/backward iteration order, duplicate key overwrites returning old values, live `get_mut` slots for multi-slot values, inclusive/exclusive range bounds, `pop_first` rebalancing, and `Arc` value drop counts (without `mir2js/tests/planted.py`, deleted by [`delete-mutants`](/quest/m9/test-purge/delete-mutants.md)).
  - Run `mir2js/bench/maps.py` against `rust2`'s TS tree and report V8/Bun ns/entry and `moq_route`/`qmux`/`moq_track`/`moq_wire` gzipped size deltas in [`README.md`](/README.md).

## Related

- [Compile MoQ's proven cores to TypeScript](/quest/m14/mir2js-collections-and-moq.md) - supersedes the 74-copy map measurement from PR #272
- [Active-variant enums, GC drop elimination, and JS-specific lowering in mir2js](/quest/m14/mir2js/enums-and-gc-drops.md) - optimizes the remaining non-map half of each package
- [Unified Api TypeScript surface, Symbol.dispose, and layout-erased Vec](/quest/m14/mir2js/unified-api-and-js-std.md) - exposes `BTreeMap` cleanly in the shared `.d.ts`

## Hosts

- linux - editing and proving `rattle/collections` requires x86-64 Linux
- x86_64
