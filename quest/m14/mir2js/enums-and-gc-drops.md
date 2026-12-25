# [L] Active-variant enums, GC drop elimination, and JS-specific lowering in mir2js

## Goal

Eliminate the largest JS-specific non-map bundle-size and allocation multipliers in `mir2js` on top of verified [`rattle/miropt`](/quest/m14/miropt/README.md) output by representing multi-variant data enums as 1-slot active-variant tagged arrays, deleting GC-dead pure-deallocation `Drop` chains and their drop flags, and scalarizing read-only small `&T` arguments and small constant-indexed fixed arrays.

Non-goals: duplicating generic MIR→MIR inlining, copy/constant folding, DCE, syntactic function deduplication, or non-escaping `with_storage` SROA (all owned as verified passes in [`rattle/miropt`](/quest/m14/miropt/README.md)), replacing Rattle's `BTreeMap` (covered by [the `RawMap` B-tree quest](/quest/m14/mir2js/rawmap-btree.md)), changing Rattle's MIR proof boundary, or altering `mir2rs` / `mir2llvm`.

## Plan

Static analysis of the cached MIR for MoQ's seven cores after [PR #272](https://github.com/kixel-ai/rattle2/pull/272) showed JS-specific multipliers that generic linear-memory MIR optimization cannot remove because JavaScript is garbage-collected and lacks unboxed unions:

- **Consume `rattle/miropt` output first:**
  - Run `mir2js` over [`rattle/miropt`](/quest/m14/miropt/inline-and-sroa.md)-optimized MIR so general small/single-caller inlining, constant/construct-extract folding, DCE, function dedup, and non-escaping `with_storage` SROA are already applied once and proven semantics-preserving.
  - Keep every JS-specific pass below behind `--no-js-opt` for differential testing against unoptimized `mir2js` lowering on the same `miropt` input.
- **Active-variant 1-slot enum representation (`mir2js` layout/lowering over shared `rattle-ir` `flow`/`form`):**
  - Today [`mir2js/src/form.rs`](/mir2js/src/form.rs) lays out every enum as `1 + sum(variant_slots)`, inflating `moq_wire::drafts::DraftRead` to 406 slots (vs 48 max), `moq_wire::messages::Read` to 384 (vs 29), `moq_wire::messages::Message` to 383 (vs 28), `kuic_frame::frame::Frame` to 104 (vs 17), `moq_wire::messages::Announce` to 91 (vs 23), and `moq_route::node::Msg` to 42 (vs 12). Every `construct`, call, and return emits hundreds of zeroed locals and array slots.
  - Keep fieldless enums as a single `number` and tiny enums (`sum_slots <= 4`, such as `Option<usize>` or `Result<usize, usize>`) as flat unboxed locals so inlining removes them completely.
  - Represent any larger multi-variant enum (`variants.len() > 1 && sum_slots > 4`) in `mir2js`'s JS lowering layer (without disturbing `rattle-ir`'s shared `flow`/`form` model used by other backends) as 1 slot holding `[variantTag, ...activeVariantSlots]`. Interior field pointers stay compatible with `[block, idx]` (`address_of *(p: Enum).v.f` yields `[block[idx], 1 + field_slot_within_v]`).
  - Preserve value semantics for `Copy` enums: statically track whether an enum type is ever field-mutated through an interior pointer; clone the active-variant array on store/load when field-mutated, and skip cloning for read-only enums. Refuse uninitialized field-by-field construction of boxed enums loudly if any MIR produces it.
- **GC-aware pure-free `Drop` elimination and post-drop `with_storage` cleanup:**
  - `rattle/miropt` must preserve `heap::deallocate` for linear-memory backends (`mir2llvm`, `mir2wasm`), whereas `mir2js` already lowers `heap::deallocate` and `Block::free` to no-ops because JavaScript is garbage-collected. Yet 440 of 444 custom `impl-Drop` functions across MoQ's seven cores (plus all `Vec::drop`, `String::drop`, `BTreeMap::drop`, `BTreeSet::drop`, and `Box::drop`) still emit recursive traversal loops and force `with_storage` heap allocations + boolean drop flags in callers (266 of 1,904 `with_storage` blocks in `moq_wire` and 234 of 1,801 in `moq_route` take `address_of` solely to call `drop`).
  - Run a fixed-point effect analysis over reachable monomorphized MIR functions in `mir2js`: mark a function `noop_under_gc` if it only reads, writes dead memory reachable solely from its dropped receiver, calls `deallocate` / `Block::free` / other `noop_under_gc` functions, never panics or calls syscalls, and does not mutate an `Arc` refcount when any `Arc` count observer (`strong_count`, `weak_count`, `get_mut`, `try_unwrap`, `make_mut`) is reachable in the program.
  - Replace calls to `noop_under_gc` with unit no-ops, fold newly-dead boolean drop flags and empty `cond` blocks, and let `flow` promote `with_storage` blocks whose only `address_of` was the deleted `drop`. Keep all side-effecting drops intact (for example `moq_track::edge::Engine::drop`, `track_ledger::table::Place::drop`, `qmux_half::outbox::Outlet::drop`, and `qmux_half::inbox::Inlet::drop`, plus `Arc::drop` when refcounts are observed).
- **JS-specific value/array scalarization:**
  - Lower read-only small `&T` parameters by value in `mir2js` so callers avoid allocating a `[block, idx]` fat pointer for tiny non-mutated borrows.
  - Scalarize small constant-indexed fixed arrays (`[u8; N]`, `N <= 16`) by relaxing `flow`'s `Part::Array` exclusion in `mir2js` when every access has a statically known index, so functions like `varint::write_quic` allocate no JS array.
- **Proven vs tested & checks:**
  - **Proven** by Rattle: the input MIR (and `rattle/miropt`'s verified passes on covered functions). **Tested only:** active-variant enum lowering, GC drop elimination, JS-specific scalarization, and emitted TypeScript.
  - Replay all recorded interpreter calls and inputs for all seven MoQ cores, `varint`, `boundary`, `kuic_base`, and `collections` in Node, Bun, headless Chromium, and Node debug builds, plus `--no-js-opt` vs optimized differential checks.
  - Add targeted unit and differential tests covering active-variant field slots, side-effecting `Drop` preservation, observed `Arc::drop` preservation, `Copy` boxed enum aliasing, escaping `with_storage` past `drop`, and dynamically indexed `[u8; N]` preservation (without `mir2js/tests/planted.py`, deleted by [`delete-mutants`](/quest/m9/test-purge/delete-mutants.md)).
  - Report minified+gzipped sizes, function counts, V8/Bun times, and `mir2js` CI gate replay CPU-seconds before vs after in [`README.md`](/README.md).

**Decisions**

- Decided 2026-12-25: ✅ optimize `mir2js` directly with active-variant 1-slot enums, GC-aware pure-free drop elimination, and JS-specific scalarization on top of verified `rattle/miropt` rather than replacing `Slot[]` with a packed `ArrayBuffer` linear arena or duplicating generic MIR passes in `mir2js` (rejected: linear arena requiring manual `.free()` and boundary byte copies; private generic inliner/SROA duplicating `rattle/miropt`).

## Required

- [Prove MIR→MIR small inlining and non-escaping WithStorage SROA](/quest/m14/miropt/inline-and-sroa.md) - provides verified general inlining, copy/const folding, DCE, function dedup, and non-escaping `WithStorage` SROA so this quest adds only JS-specific passes

## Related

- [Compile MoQ's proven cores to TypeScript](/quest/m14/mir2js-collections-and-moq.md) - measures final bundle sizes and `moq/js` parity
- [Single-copy JS B-tree at the RawMap boundary](/quest/m14/mir2js/rawmap-btree.md) - eliminates the separate 415 kB `BTreeMap` tax
- [Scalarized stdlib byte scans and fast 64-bit arithmetic in mir2js](/quest/m14/mir2js/simd-and-wide-ops.md) - complements enum/drop lowering on hot loops and wide integers
- [Shared range analysis and verified scalar-peer selection in rattle-ir](/quest/m13/rattle-ir-ranges-and-peers.md) - coordinates extracting `flow`/`form` into `rattle-ir`

## Hosts

- linux - from committed or fetched MIR, so `azure-arm`, `fedora` or `desktop`
- macos - `mini`, for the same checks
