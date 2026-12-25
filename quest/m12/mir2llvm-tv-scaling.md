# [M] Scale mir2llvm-tv fact slicing, wide SIMD swizzles, and periodic large aggregates

## Goal

Remove three concrete scaling ceilings in [`mir2llvm-tv`](/mir2llvm-tv) so SMT translation validation scales cleanly to large codec and protocol functions: replace `smt::question`'s `O(G * F * |DAG| + G * F^2 * U)` uncached fact slicing with memoized term-unknowns and inverted-index BFS slicing, replace `Terms::look_up`'s `O(W * T)` per-lane nested ITE explosion with a shared-table `Node::LookUp` representation, and validate periodic or uniform >4 KiB aggregates (zeroed buffers, decoder workspaces) in `O(1)` / `O(period)` in `walk::same_bytes` instead of generating thousands of 8-byte goals or refusing at 4 KiB.

Non-goals: validating post-`opt` LLVM IR, upgrading uninterpreted floats to `QF_FPBV`, closing `@memcmp`/`llvm.memcpy`/`roundeven` soundness gaps (owned by [`mir2llvm-soundness-and-tv.md`](/quest/m12/mir2llvm-soundness-and-tv.md)), or changing failure diagnostics and typed opcodes (owned by [`mir2llvm-tv-diagnostics.md`](/quest/m12/mir2llvm-tv-diagnostics.md)).

## Plan

Decided 2026-12-25:
- ✅ Keep `mir2llvm-tv`'s SMT queries logically equivalent and deterministic: memoize `unknowns(T)` over `Terms`'s append-only hash-consed arena and slice facts via an inverted `atom -> Vec<fact_idx>` index + BFS queue (sorting used fact indices by original position in `facts`) (rejected: dropping relevant facts or introducing non-deterministic assertion ordering that breaks `verdict::settle` query deduplication).
- ✅ Introduce a first-class `Node::LookUp(Rc<[T]>, T)` term (still constant-folding known indices to `table[i]`) emitted once per distinct table in `smt::Writer`, benchmarking pure-`QF_BV` shared `(define-fun ...)` vs `QF_ABV` `(Array ...)` `store`/`select` on both Z3 and Bitwuzla over 16-byte and 32-byte swizzles and keeping whichever solves faster while cross-checking equivalence against reference ITE chains in `mir2llvm-tv/tests/terms.rs` (rejected: keeping `O(W * T)` duplicated ITE chains per swizzle; rejected: committing blindly to `QF_ABV` without measuring Z3 + Bitwuzla on mixed bitvector queries).
- ✅ Coalesce uniform-byte constant `Piece::Term`s into `Piece::Fill` in `Rope::push_term` and add structural period rules in `walk::same_bytes` for `(Piece::Fill, Piece::Cycle)` and `(Piece::Cycle, Piece::Cycle)` (when `lcm(a.len(), b.len()) <= 4096`), keeping a fail-closed refusal (naming both `Piece` kinds) for genuinely non-periodic >4 KiB byte-by-byte mismatches (rejected: raising the 4 KiB cap blindly and emitting thousands of 8-byte SMT obligations).

Implementation:

- **Memoized `unknowns` and inverted-index BFS fact slicing ([`mir2llvm-tv/src/smt.rs`](/mir2llvm-tv/src/smt.rs), [`mir2llvm-tv/src/walk.rs`](/mir2llvm-tv/src/walk.rs)):**
  - Because `Terms` is an append-only hash-consed table (`T(u32)` -> `(Node, u32)`), add a side cache (on `Walk` or a `FactCache` passed into `smt::question`) storing memoized, deduplicated `Rc<[T]>` unknowns per `T` so each term node's unknowns are computed once instead of re-traversing every fact's DAG on every goal.
  - In `smt::question`: compute `runs` over the cached unknown atoms, normalize each fact's atoms via `one(it)`, build an inverted adjacency list `atom -> Vec<usize>` (fact indices), collect zero-unknown contradiction facts directly, and run a BFS worklist starting from `goal`'s normalized atoms (`visited_atoms`, `used_facts: Vec<bool>`) in `O(sum |fact_unknowns|)` instead of `loop { left.retain(...) }`.
  - Collect selected `used` facts in original `facts` index order so generated SMT-LIB2 text remains deterministic and cache-friendly across obligations.
- **Shared-table `Node::LookUp` for wide SIMD swizzles ([`mir2llvm-tv/src/term.rs`](/mir2llvm-tv/src/term.rs), [`mir2llvm-tv/src/smt.rs`](/mir2llvm-tv/src/smt.rs), [`mir2llvm-tv/src/source.rs`](/mir2llvm-tv/src/source.rs), [`mir2llvm-tv/src/target.rs`](/mir2llvm-tv/src/target.rs)):**
  - Add `Node::LookUp(Rc<[T]>, T)` (with `Terms::look_up` folding constant indices directly to `lanes[idx]` and collapsing identical-lane tables to the single constant/term, returning `Node::LookUp` otherwise) and update `parts()` in `smt.rs` to visit the table elements and index.
  - Share one `Rc<[T]>` per swizzle table across all `N` output lanes in `source.rs` (`Vector::Swizzle`) and `target.rs` (`x86.ssse3.pshuf.b.128`, plus any NEON/AVX2 swizzle intrinsics once added by [`mir2llvm-simd-dispatch-and-wide-swizzle.md`](/quest/m13/mir2llvm-simd-dispatch-and-wide-swizzle.md)).
  - In `smt::Writer`, deduplicate distinct `Rc<[T]>` tables (by content/identity) so all `N` lanes of a swizzle reference a single emitted SMT table helper (selecting pure-`QF_BV` `define-fun` vs `QF_ABV` `Array` based on measured Z3 + Bitwuzla solve times on `wire_simd` and a 32-byte swizzle benchmark).
  - Add randomized equivalence checks in `mir2llvm-tv/tests/terms.rs` proving `Node::LookUp` matches the reference nested-ITE chain under both Z3 and Bitwuzla.
- **Periodic and uniform >4 KiB aggregate equality ([`mir2llvm-tv/src/rope.rs`](/mir2llvm-tv/src/rope.rs), [`mir2llvm-tv/src/walk.rs`](/mir2llvm-tv/src/walk.rs)):**
  - In [`mir2llvm-tv/src/rope.rs`](/mir2llvm-tv/src/rope.rs) (`push_term`), when a `Node::Constant(v)` has all bytes equal (`b`, e.g., `0u64`, `0u128`, `u64::MAX`), push `Piece::Fill(terms.constant(b, 8))` so zero-initialized or splat-initialized words coalesce directly with `memset` / `Repeat`.
  - In [`mir2llvm-tv/src/walk.rs`](/mir2llvm-tv/src/walk.rs) (`same_bytes`), before the 8-byte fallback:
    - Handle `(Piece::Fill(byte), Piece::Cycle(cycle))` and `(Piece::Cycle(cycle), Piece::Fill(byte))` by comparing one full `cycle` period (rotated to the current cursor phase if unaligned) against a uniform `Fill(byte)` rope of length `cycle.len()` once, advancing by `count` (or the remaining bytes when `count < cycle.len()`).
    - Handle `(Piece::Cycle(a), Piece::Cycle(b))` with unequal period lengths when `lcm(a.len(), b.len()) <= 4096` by verifying one aligned `lcm` window once instead of re-emitting goals every 8 bytes across the full aggregate.
    - Keep the fail-closed >4 KiB guard for genuinely non-periodic symbolic mismatches, reporting both `Piece` kinds clearly.
- **Proven vs tested & verification:**
  - **Proven:** only input 64-bit Rattle MIR (unchanged). **SMT-validated (pre-`opt`, uninterpreted floats):** `mir2llvm-tv` target crates. **Tested only:** `mir2llvm-tv` itself and its solver encodings.
  - Add unit tests verifying: (1) BFS + cached-`unknowns` `smt::question` produces the exact same selected fact set as the reference loop across overlapping `runs`, transitive chains, and zero-unknown contradictions; (2) `Node::LookUp` matches reference nested-ITE semantics in Z3 and Bitwuzla on 8-, 16-, and 32-byte tables; (3) `same_bytes` validates a 16 KiB `Repeat(0)` vs `memset(0)` and a 16 KiB mismatched-period `(Fill, Cycle)` / `(Cycle(4), Cycle(8))` aggregate in constant obligations while still refuting a 1-byte discrepancy in a periodic buffer.
  - Report before/after `mir2llvm-tv` wall time on the `coverage.toml` suite and on a synthetic 500-fact / 32-byte-swizzle / 16 KiB-state test, and run `just ci`.

## Related

- [Upgrade mir2llvm-tv diagnostics, solver error reporting, and typed LLVM opcodes](/quest/m12/mir2llvm-tv-diagnostics.md) - also edits `mir2llvm-tv/src/smt.rs` and `walk.rs` independently
- [Close mir2llvm, runtime.c, and mir2llvm-tv UB and float-rounding gaps](/quest/m12/mir2llvm-soundness-and-tv.md) - complementary `mir2llvm-tv` soundness checks
- [Add leaf-outlined runtime AVX2+FMA dispatch and 32-byte hardware swizzles to mir2llvm](/quest/m13/mir2llvm-simd-dispatch-and-wide-swizzle.md) - adds 32-byte swizzle intrinsics validated by `mir2llvm-tv`

## Hosts

- linux - runs from fetched MIR on `azure-arm`, `fedora`, or `desktop`
- macos - `mini`, for the same checks
