# [M] Opt-in structural Clone, Eq, and Hash snapshots in mir2rs

## Goal

Add an opt-in emission mode (`#[cfg(feature = "klaw")]` / `model`, zero cost in default builds) to [`mir2rs`](/mir2rs) that generates structural `Clone`, `PartialEq`, `Eq`, and canonical `Hash` for acyclic owned `Drop` types, letting `klaw` explore translated Rattle state machines directly in $O(1)$ per step with exact state merging and ≥10x faster search than full-history replay.

## Plan

Decided 2026-12-24: ✅ add opt-in structural `Clone + Eq + Hash` snapshot emission in `mir2rs` so `klaw` explores translated cores directly with exact state merging (rejected: continuing with full-history replay `told: [Vec<Input>; 2]` or hand-written `.key()`/`probe()` wrappers per crate).

- **Structural MIR graph walker in [`mir2rs`](/mir2rs) ([`mir2rs/src/boundary.rs`](/mir2rs/src/boundary.rs), [`mir2rs/src/emit.rs`](/mir2rs/src/emit.rs), [`mir2rs/src/rt.rs`](/mir2rs/src/rt.rs)):**
  - Behind an opt-in flag (`snek rs emit --model` / Cargo feature `klaw`), generate `Clone`, `PartialEq`, `Eq`, and `Hash` for owned `Drop` types (`UnsafeCell<mir::T>`) by walking MIR's exact type graph:
    - Primitives, arrays, tuples, and structs: field-by-field in declaration order.
    - Enums: dispatch via `rt::Enum::variant` and compare/clone/hash only active variant fields (never uninitialized padding or niche garbage bytes!).
    - Owned heap containers (`Vec`, `String`, `Box`, `BTreeMap`, `BTreeSet`, `VecDeque`, `Slots`): clone via `rt::allocate` with exact logical length, compare/hash logical elements/entries only — **ignoring raw pointer addresses and spare `Vec` capacity** so equal logical states always produce identical hashes.
    - `HashMap`/`HashSet`: canonicalize by sorting entries (or hashing with order-independent combining after sorting) so bucket layout and probe order never split equal states.
    - **Fail loud (refuse by name):** refuse snapshot emission for any type reaching cyclic raw pointers, atomics, `Mutex`/`RwLock`, `Rc`/`Arc` shared mutation, floats with non-canonical NaN (`MaybeNan`), or thread-locals — never emit an unsound `Eq`/`Hash`.
- **Soundness verification & proving grounds:**
  - Add planted-bug tests in `mir2rs` (e.g., skipping one field in `Hash`/`Eq`, hashing spare `Vec` capacity, leaking cloned allocations) and run snapshot cloning/equality under AddressSanitizer and Miri to prove zero leaks, zero uninit reads, and zero UB.
  - Migrate [`generated/moq_session/tests/model.rs`](/generated/moq_session/tests/model.rs) (replacing `told: [Vec<Input>; 2]` replay) and [`generated/qmux/tests/endpoints.rs`](/generated/qmux/tests/endpoints.rs) (replacing manual `probe()` fingerprinting) onto direct snapshotted `Endpoint` state, passing `klaw::Checker::audit()` and `.exact()` on small scenes.
  - Measure before/after distinct state counts and wall time on `moq_session` and `qmux` (targeting ≥10x speedup and exact state merging across independent event orders) and verify standalone `snek` ([`/quest/m9/graduate/snek-standalone.md`](/quest/m9/graduate/snek-standalone.md)) exposes the opt-in flag for graduated downstream crates in `moq` and `kodecs`.

## Related

- [Reusable dual-engine sim/ harness (klaw + seeded adversarial sim)](/quest/m12/protocol-liveness/sim-harness.md) - pairs snapshotted cores with shared fault injectors and invariants
- [Package snek as a standalone multi-repo toolchain](/quest/m9/graduate/snek-standalone.md) - carries opt-in snapshot emission to graduated crates in `moq` and `kodecs`
