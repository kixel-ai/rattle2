# [M] Redesign mir2llvm-tv pointer provenance around explicit MIR bases

## Goal

Close the pointer-provenance soundness holes introduced in [PR #915](https://github.com/kixel-ai/snek/pull/915) by replacing `mir2llvm-tv`'s byte-shape and additive-term provenance inference with explicit MIR-side base tracking:

1. **Carry an explicit MIR base on the MIR side** and grant pointer provenance only where MIR performs a pointer-typed load or store (keeping `Piece::Slice` loads from opaque memory working without defaulting arbitrary `Piece::Term`, `Piece::Fill`, or partial `Piece::Hole` bytes to unconditionally valid provenance).
2. **Compare MIR bases with LLVM origins by identity and delete the additive `Node::Sum` branch in `Terms::match_origin`** ([`mir2llvm-tv/src/term.rs:288-323`](/mir2llvm-tv/src/term.rs#L288-L323)), closing both arbitrary-summand origin matching (`p + q - r` accepting `q` or `r`) and retaining the MIR base across `with_addr` for bulk memory accesses ([#963](https://github.com/kixel-ai/snek/issues/963)).
3. **Restrict `Walk::payload`** ([`mir2llvm-tv/src/lockstep/provenance.rs:224-251`](/mir2llvm-tv/src/lockstep/provenance.rs#L224-L251)) to enum variants whose overlapping field actually carries a pointer so fixing default byte provenance does not trigger false refusals on mixed `enum E { Int(u64), Ptr(raw_pointer) }` loops.
4. **Re-run learning when `notes.pairs` grows** ([`mir2llvm-tv/src/lockstep.rs:108-112`](/mir2llvm-tv/src/lockstep.rs#L108-L112)) and **correlate initialized non-hole scalar leaves of joined `Value::Bytes` locals in `Walk::join_pointers`** ([`mir2llvm-tv/src/lockstep/provenance.rs:64-137`](/mir2llvm-tv/src/lockstep/provenance.rs#L64-L137)) so empty bulk runs pass without fabricating constraints on padding or `Piece::Hole` bytes ([#964](https://github.com/kixel-ai/snek/issues/964)).
5. **Lock every hole with a planted-bug negative control** in [`mir2llvm-tv/tests/controls.rs`](/mir2llvm-tv/tests/controls.rs) (each demonstrated to pass before this fix and fail after it) and verify [`docs/mir2llvm.md`](/docs/mir2llvm.md) matches the hardened behavior accurately.

Non-goals: fixing Tier 2 fuzz seed 1 `compare_exchange` loop-local tracking ([#969](https://github.com/kixel-ai/snek/issues/969)), changing `mir2llvm`'s emitted LLVM IR, or extending translation validation past pre-`opt` LLVM IR.

## Plan

Decided 2027-01-02 (Orchestrator, `/quest-plan` PR audit + `--role advice`, updated via `/quest-import` for `#964`):
- ✅ Fix the root cause of `#915`'s soundness holes by tracking explicit MIR pointer bases, granting provenance only on MIR pointer-typed loads/stores, comparing MIR bases against LLVM origins by identity, and deleting additive `Terms::match_origin` — folding in `#963` cleanly (rejected: patching `Piece::Term` / `Node::Sum` coefficients symptom-by-symptom, which still accepts `q` in `p + q - r` and risks breaking valid `Piece::Slice` loads from opaque memory).
- ✅ Promote [`#964`](https://github.com/kixel-ai/snek/issues/964) from "evaluate" to a required deliverable in this quest: correlate initialized non-hole scalar leaves of joined `Value::Bytes` locals in `Walk::join_pointers` alongside `tags` so empty bulk runs on joined slice structs pass without fabricating constraints on padding or `Piece::Hole` bytes (rejected: standalone `[S]` fix PR now that would merge-conflict with this `provenance.rs` redesign and risk baking `#915`'s broken byte-shape assumptions into leaf correlation; separate queued quest duplicating `join_pointers` review).

Verified baseline on `main`:
- `Rope::push_pointer` ([`mir2llvm-tv/src/rope.rs:212-220`](/mir2llvm-tv/src/rope.rs#L212-L220)) collapses un-offset valid pointers to `Piece::Term(address)`, and `Rope::provenance` ([`mir2llvm-tv/src/rope.rs:184-190`](/mir2llvm-tv/src/rope.rs#L184-L190)) defaults every non-`Piece::Pointer` rope (`Piece::Term`, `Piece::Slice`, `Piece::Fill`, partial `Piece::Hole`) to `Some(Provenance::new(terms, address))`. That allows:
  - Type-punned provenance forgery (`ptrtoaddr` -> `store i64` -> `load ptr` bypassing `ptrtoint`/`inttoptr` exposure checking);
  - Missed join/loop tracking for un-offset `Option<raw_pointer>` (`Piece::Term` vs `Piece::Hole` leaves `slots()` empty);
  - `llvm.memset(0)` (`Piece::Fill(0)`) producing valid provenance;
  - Partial-hole pointer loads in [`mir2llvm-tv/src/walk.rs:1016-1022`](/mir2llvm-tv/src/walk.rs#L1016-L1022) receiving `Some(Provenance)`.
- `Terms::match_origin` ([`mir2llvm-tv/src/term.rs:313-320`](/mir2llvm-tv/src/term.rs#L313-L320)) ignores `Node::Sum` coefficients and ORs across all summands, letting `p + q - r` match provenance `q` or `r`.
- `Walk::payload` ([`mir2llvm-tv/src/lockstep/provenance.rs:224-251`](/mir2llvm-tv/src/lockstep/provenance.rs#L224-L251)) includes non-pointer enum variants covering `[start, start+len)`, which passes today only because plain bytes default to valid provenance and would falsely reject valid loops once byte provenance is tightened.
- `Walk::join_pointers` ([`mir2llvm-tv/src/lockstep/provenance.rs:64-137`](/mir2llvm-tv/src/lockstep/provenance.rs#L64-L137)) ties each predecessor selector `choice.take` to `Value::Scalar` locals (`L103-110`), enum discriminants (`tags` via `self.shape(self.types[local])?.tag` at `L76-89`, `L111-119`), and `tracked` pointer slots (`L123-139`), but ignores non-tag scalar leaves of single-variant `Value::Bytes` locals such as slice structs `type t::S { variant(raw_pointer, usize) }`. When `Walk::run_pointer` ([`mir2llvm-tv/src/target.rs:1447-1491`](/mir2llvm-tv/src/target.rs#L1447-L1491)) checks `empty || (p.valid && allowed)`, the solver can pair the null arm's `p.valid = false` with `size != 0` and falsely reject valid empty bulk copies ([#964](https://github.com/kixel-ai/snek/issues/964)). Note that `Walk::parts_of` ([`mir2llvm-tv/src/walk.rs:1066-1074`](/mir2llvm-tv/src/walk.rs#L1066-L1074)) returns `Part::Whole` when `form.leaves` is `None` for larger aggregates, so leaf collection must walk `self.shape(ty)` / `types.variants` recursively, skip pointer slots already handled by `tracked`, and skip any leaf with `!holes.is_empty()`.

Implementation steps:

1. **Redesign provenance representation (`mir2llvm-tv/src/{rope,term,walk,source,target}.rs`, `lockstep/provenance.rs`):**
   - Carry an explicit pointer base on the MIR side (retaining the MIR base across `with_addr` per [#963](https://github.com/kixel-ai/snek/issues/963)) rather than recovering provenance from address arithmetic.
   - Distinguish pointer-bearing bytes from integer/fill/hole bytes in `Rope` so `Piece::Term`, `Piece::Fill`, and partial `Piece::Hole` never forge valid pointer provenance while `Piece::Slice` loads from opaque memory continue granting provenance only when the MIR access itself is pointer-typed.
   - Keep `slots()` tracking joins/loops for un-offset pointers paired with holes/nulls (no collapsing valid pointers into untagged `Piece::Term`).
   - Delete the additive `Node::Sum` fallback in `Terms::match_origin` and compare MIR bases to LLVM origins by identity (recursing cleanly through `Node::If` selections).
   - Restrict `Walk::payload` to variants whose overlapping field contains a pointer, and re-run learning when `notes.pairs` grows in `lockstep.rs:108-112`.
   - Correlate initialized non-hole scalar leaves of joined `Value::Bytes` locals in `Walk::join_pointers` (`mir2llvm-tv/src/lockstep/provenance.rs:64-137`) so empty bulk runs on joined slice-like aggregates pass ([#964](https://github.com/kixel-ai/snek/issues/964)): walk aggregate shapes recursively for scalar leaves (handling aggregates whose `form.leaves` is `None`), skip pointer slots already tied by `tracked`, and equate a leaf to its predecessor only when `holes.is_empty()` in both joined and incoming states (never fabricating constraints on padding or `Piece::Hole` bytes).
2. **Planted-bug negative controls & docs (`mir2llvm-tv/tests/controls.rs`, `docs/mir2llvm.md`):**
   - Add one negative control per hole — (a) `ptrtoaddr` -> `store i64` -> `load ptr` type-punning forgery, (b) un-offset `Option<raw_pointer>` join/loop with uninitialized arm, (c) `memset(0)` pointer load, (d) partial-hole pointer load, (e) additive `p + q - r` mismatched origin — plus a positive test for `enum E { Int(u64), Ptr(raw_pointer) }` loops and `with_addr` bulk accesses ([#963](https://github.com/kixel-ai/snek/issues/963)). Confirm each negative control passes on `main` today and fails after the fix.
   - Add `#964` controls in [`mir2llvm-tv/tests/controls.rs`](/mir2llvm-tv/tests/controls.rs) alongside `bulk_runs_require_provenance_only_when_nonempty` (`controls.rs:423-453`) and `joined_addresses_can_be_loaded_or_derived` (`controls.rs:479-495`): a positive joined-slice empty bulk copy test, a length-1 null-arm negative control, an unrelated non-null pointer negative control, nested-aggregate (`Option<&[T]>` / nested struct) controls, and reversed-arm controls (confirming padding/hole bytes remain unconstrained).
   - Confirm [`docs/mir2llvm.md`](/docs/mir2llvm.md) accurately documents explicit MIR-base pointer provenance without overstating coverage.
3. **Verification (proven vs SMT-validated vs tested):**
   - **Proven (64-bit Rattle MIR):** unchanged.
   - **SMT-validated (`mir2llvm-tv`):** re-run `mir2llvm-tv --check-coverage` across all covered permanent crates and targets (`x86_64-linux`, `aarch64-linux`, `wasm32`) to confirm zero false refusals and stronger pointer-provenance validation.
   - **Tested only:** `cargo test -p mir2llvm-tv`, `just fix`, and `nix develop --command just ci`.

## Closes

- [mir2llvm-tv: retain the MIR base of with_addr when checking bulk memory accesses](https://github.com/kixel-ai/snek/issues/963) - explicit MIR base tracking resolves `with_addr` bulk accesses cleanly
- [mir2llvm-tv: correlate a joined slice length with its pointer for empty bulk runs](https://github.com/kixel-ai/snek/issues/964) - correlating initialized non-hole scalar leaves of joined `Value::Bytes` locals in `Walk::join_pointers` resolves empty bulk runs cleanly

## Related

- [Diagnose and fix mir2llvm-tv loop-local pairing around compare_exchange](/quest/m9/fix-mir2llvm-tv-loop-cmpxchg-pairing.md) - separate Tier 2 fuzz seed 1 (`#969`) loop-local pairing issue overlapping `lockstep.rs:108-112`
- [Push mir2llvm local fastcc ABI, IR facts, ThinLTO internalization, and wasm32 linking to hardware limits](/quest/m23/mir2llvm-local-abi-facts-and-thinlto-limits.md) - requires this quest before adding `noalias`/`inbounds` facts validated by `mir2llvm-tv`
- [Scale mir2llvm-tv solvers, memoize goal extraction, and deduplicate package loads](/quest/m9/scale-mir2llvm-tv-solvers-and-dedup-loads.md) - sibling `mir2llvm-tv` work touching `lockstep.rs` / `walk.rs`

## Hosts

- linux - runs `cargo test -p mir2llvm-tv`, full `mir2llvm-tv --check-coverage`, and `just ci`
- x86_64
- aarch64
