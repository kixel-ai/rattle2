# [L] Active-variant enums, GC drop elimination, and MIR-opt in mir2js

## Goal

Eliminate the largest non-map bundle-size and allocation multipliers in `mir2js` by representing multi-variant data enums as 1-slot active-variant tagged arrays, deleting GC-dead pure-deallocation `Drop` chains and their drop flags, and adding MIR-level inlining, constant-branch pruning, and post-inlining SROA before JavaScript emission.

Non-goals: replacing Rattle's `BTreeMap` (covered by [the `RawMap` B-tree quest](/quest/m14/mir2js-rawmap-btree.md)), changing Rattle's MIR proof boundary, or altering `mir2rs` / `mir2llvm`.

## Plan

Static analysis of the cached MIR for MoQ's seven cores after [PR #272](https://github.com/kixel-ai/rattle2/pull/272) showed three structural multipliers behind `moq_wire`'s 538 kB gz (without maps) and `moq_route`'s 367 kB gz (without maps):

- **Active-variant 1-slot enum representation ([`mir2js/src/form.rs`](/mir2js/src/form.rs), [`body.rs`](/mir2js/src/body.rs)):**
  - Today `form.rs` lays out every enum as `1 + sum(variant_slots)`, inflating `moq_wire::drafts::DraftRead` to 406 slots (vs 48 max), `moq_wire::messages::Read` to 384 (vs 29), `moq_wire::messages::Message` to 383 (vs 28), `kuic_frame::frame::Frame` to 104 (vs 17), `moq_wire::messages::Announce` to 91 (vs 23), and `moq_route::node::Msg` to 42 (vs 12). Every `construct`, call, and return emits hundreds of zeroed locals and array slots.
  - Keep fieldless enums as a single `number` and tiny enums (`sum_slots <= 4`, such as `Option<usize>` or `Result<usize, usize>`) as flat unboxed locals so inlining removes them completely.
  - Represent any larger multi-variant enum (`variants.len() > 1 && sum_slots > 4`) as 1 slot holding `[variantTag, ...activeVariantSlots]`. Interior field pointers stay compatible with `[block, idx]` (`address_of *(p: Enum).v.f` yields `[block[idx], 1 + field_slot_within_v]`).
  - Preserve value semantics for `Copy` enums: statically track whether an enum type is ever field-mutated through an interior pointer; clone the active-variant array on store/load when field-mutated, and skip cloning for read-only enums. Refuse uninitialized field-by-field construction of boxed enums loudly if any MIR produces it.
- **GC-aware pure-free `Drop` elimination and dead drop-flag sweeping:**
  - `mir2js` already lowers `heap::deallocate` and `Block::free` to no-ops because JavaScript is garbage-collected, yet 440 of 444 custom `impl-Drop` functions across MoQ's seven cores (plus all `Vec::drop`, `String::drop`, `BTreeMap::drop`, `BTreeSet::drop`, and `Box::drop`) still emit recursive traversal loops and force `with_storage` heap allocations + boolean drop flags in callers (266 of 1,904 `with_storage` blocks in `moq_wire` and 234 of 1,801 in `moq_route` take `address_of` solely to call `drop`).
  - Run a fixed-point effect analysis over reachable monomorphized MIR functions before [`flow.rs`](/mir2js/src/flow.rs): mark a function `noop_under_gc` if it only reads, writes dead memory reachable solely from its dropped receiver, calls `deallocate` / `Block::free` / other `noop_under_gc` functions, never panics or calls syscalls, and does not mutate an `Arc` refcount when any `Arc` count observer (`strong_count`, `weak_count`, `get_mut`, `try_unwrap`, `make_mut`) is reachable in the program.
  - Replace calls to `noop_under_gc` with unit no-ops, then eliminate dead boolean drop flags and empty `cond` blocks. Keep all side-effecting drops intact (for example `moq_track::edge::Engine::drop`, `track_ledger::table::Place::drop`, `qmux_half::outbox::Outlet::drop`, and `qmux_half::inbox::Inlet::drop`, plus `Arc::drop` when refcounts are observed).
- **MIR inlining, constant-branch pruning, and post-inlining SROA:**
  - 38–47% of MIR functions across MoQ's crates have 10 or fewer statements, and `mir2js` currently ignores `Function::hint` (`inline` / `inline_always`) and never prunes constant `cond`/`switch` arms (emitting dead branches such as `is_like_number<K>()` / `is_like_text<K>()` and multi-element return arrays on every call).
  - Run a MIR-level pass (behind `--no-mir-opt` for differential testing) performing: (1) bottom-up inlining of single-caller functions, pure layout/constant predicates (`size_of`, `align_of`, `is_like_number`, `is_like_text`), and small `inline` / `inline_always` callees within a size-neutral statement budget; (2) constant propagation and `cond true`/`false` + constant `switch` dead-branch pruning; (3) post-inlining SROA on non-escaping `with_storage` blocks, read-only small `&T` pass-by-value lowering, and small constant-indexed fixed-array scalarization (`[u8; N]`, `N <= 16`, relaxing `flow.rs`'s `Part::Array` exclusion so `varint::write_quic` needs no heap array).
  - If a shared MIR middle-end (`rattle-ir` or `rattle/miropt`, proposed in [PR #288](https://github.com/kixel-ai/rattle2/pull/288) and [PR #285](https://github.com/kixel-ai/rattle2/pull/285)) lands first, reuse its general inlining/SROA/const-folding passes and keep GC pure-free drop elimination and active-variant enum lowering in `mir2js`.
- **Proven vs tested & checks:**
  - **Proven** by Rattle: the input MIR. **Tested only:** active-variant enum lowering, GC drop elimination, MIR-opt passes, and emitted TypeScript.
  - Replay all recorded interpreter calls and inputs for all seven MoQ cores, `varint`, `boundary`, `kuic_base`, and `collections` in Node, Bun, headless Chromium, and Node debug builds, plus `--no-mir-opt` vs optimized differential checks.
  - Plant one bug per transformation (wrong active-variant field slot, deleting a side-effecting `Drop`, deleting an observed `Arc::drop`, aliased mutation of a `Copy` boxed enum, folding `cond` to the wrong arm, promoting an escaping `with_storage`) and confirm `mir2js/tests/planted.py` catches each one.
  - Report minified+gzipped sizes, function counts, V8/Bun times, and `mir2js` CI gate replay CPU-seconds before vs after in [`README.md`](/README.md).

**Decisions**

- Decided 2026-12-25: ✅ optimize `mir2js` directly with active-variant 1-slot enums, GC-aware pure-free drop elimination, and MIR-level inlining/const-pruning/SROA rather than replacing `Slot[]` with a packed `ArrayBuffer` linear arena (rejected: linear arena requiring manual `.free()` and boundary byte copies; narrowing scope to omit compiler passes).

## Related

- [Compile MoQ's proven cores to TypeScript](/quest/m14/mir2js-collections-and-moq.md) - measures final bundle sizes and `moq/js` parity
- [Single-copy JS B-tree at the RawMap boundary](/quest/m14/mir2js-rawmap-btree.md) - eliminates the separate 415 kB `BTreeMap` tax
- [Scalarized stdlib byte scans and fast 64-bit arithmetic in mir2js](/quest/m14/mir2js-simd-and-wide-ops.md) - complements MIR-opt on hot loops and wide integers

## Hosts

- linux - from committed or fetched MIR, so `azure-arm`, `fedora` or `desktop`
- macos - `mini`, for the same checks
