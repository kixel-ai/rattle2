# [S] Add with_storage non-wrap invariant in mir2llvm-tv and fix f107_51 uninitialized-byte fuzz failure

## Goal

Add the sound non-wrapping live-allocation invariant for `with_storage` in [`mir2llvm-tv`](/mir2llvm-tv) (paired with boundary positive and negative controls) and fix the `f107_51` uninitialized-byte read failure in [`mir2llvm-fuzz`](/mir2llvm-fuzz) (or `mir2llvm-tv` if the byte is defined in MIR), retaining both minimized seeds as permanent `mir2llvm-tv` regression tests without weakening fail-closed checks or hiding functions behind blanket `is_modeled = false`.

Non-goals: weakening `memcmp` null-pointer checks in `mir2llvm-tv`, blanket-excluding `bytes()` or `shape()` fuzzers from `is_modeled`, or altering Rattle's 64-bit MIR semantics or permanent `coverage.toml` fail-closed guarantees.

## Plan

Decided 2026-12-30 (`/quest-import` triage for [`#779`](https://github.com/kixel-ai/snek/issues/779)):
- ✅ Fix `mir2llvm-tv`'s missing `with_storage` non-wrap invariant and the `f107_51` uninitialized-byte generator or TV failure with permanent minimized regression seeds and negative controls (rejected: marking `bytes()`/`shape()` `is_modeled = false`, which hides real bulk/aggregate translation bugs; adding non-wrap only inside `Bulk::Compare`, which misses `!nonnull` loads and `reaches`/`may_touch` on interior pointers).

Verified baseline on `main`:
- **Failure 1 (`fuzz::f22_43: not \`memcmp\`'s first pointer isn't null`):**
  - `Walk::storage` ([`mir2llvm-tv/src/lockstep.rs:1139-1181`](/mir2llvm-tv/src/lockstep.rs#L1139-L1181)) creates a fresh symbolic `address = self.m.terms.any_word()` and asserts `given_aligned` and `given_not_zero` ([`mir2llvm-tv/src/lockstep.rs:1173-1174`](/mir2llvm-tv/src/lockstep.rs#L1173-L1174)), without asserting that a live `with_storage` allocation of `shape.size` bytes cannot wrap around the top of the address space.
  - `Walk::bulk` for `Bulk::Compare` ([`mir2llvm-tv/src/lockstep.rs:1307-1316`](/mir2llvm-tv/src/lockstep.rs#L1307-L1316)) already calls `self.given(state, is_empty || address != 0)` for `[first, second]`, while `Walk::known_call` ([`mir2llvm-tv/src/target.rs:1030-1055`](/mir2llvm-tv/src/target.rs#L1030-L1055)) still checks ``"`memcmp`'s first pointer isn't null"`` at [`mir2llvm-tv/src/target.rs:1038`](/mir2llvm-tv/src/target.rs#L1038).
  - `mir2llvm-fuzz` generates `with_storage` buffers with interior `address_of` element pointers passed to `bulk compare_bytes` in [`mir2llvm-fuzz/src/mir.rs:1021-1080`](/mir2llvm-fuzz/src/mir.rs#L1021-L1080).
- **Failure 2 (`fuzz::f107_51: LLVM computes with 1 bytes of memory … which may have no value`):**
  - The diagnostic originates from `Walk::is_set` / `Walk::is_marked` ([`mir2llvm-tv/src/walk.rs:584-642`](/mir2llvm-tv/src/walk.rs#L584-L642)) and `Module::describe` ([`mir2llvm-tv/src/module.rs:259-278`](/mir2llvm-tv/src/module.rs#L259-L278)).
  - Note that `Writer::shape` ([`mir2llvm-fuzz/src/mir.rs:858-859`](/mir2llvm-fuzz/src/mir.rs#L858-L859)) already sets `self.is_modeled &= own.variants.iter().all(is_flat)`, excluding nested `Field::Shape` shapes before `own.variants.len() == 1` at [`mir2llvm-fuzz/src/mir.rs:932`](/mir2llvm-fuzz/src/mir.rs#L932) is reached; the root cause of `f107_51` is therefore open until seed 107 is minimized and inspected.

Implementation steps:

1. **Inspect minimized `f22_43` MIR and establish the exact `with_storage` non-wrap predicate:**
   - Reproduce and minimize `fuzz::f22_43` (`just fuzz-mir --tier1 --start 22 --functions 96`) and inspect its MIR and SMT query first.
   - Confirm why [`mir2llvm-tv/src/target.rs:1038`](/mir2llvm-tv/src/target.rs#L1038) still failed despite [`mir2llvm-tv/src/lockstep.rs:1307-1316`](/mir2llvm-tv/src/lockstep.rs#L1307-L1316) (for example, LLVM eager evaluation order or symbolic pointer equivalence) before editing the model.
   - Verify the exact live-allocation non-wrap rule against Rattle's `logic/semantics`, explicitly checking zero-sized allocations (`shape.size == 0`) and whether one-past-the-end `address + shape.size == 2^W` is allowed across both 64-bit and 32-bit (`wasm32`) word widths (`self.m.terms.word()`).

2. **Assert the sound live-allocation non-wrap invariant in `Walk::storage` ([`mir2llvm-tv/src/lockstep.rs:1139-1181`](/mir2llvm-tv/src/lockstep.rs#L1139-L1181)):**
   - Add the verified non-wrap fact alongside `given_aligned` and `given_not_zero` ([`mir2llvm-tv/src/lockstep.rs:1173-1174`](/mir2llvm-tv/src/lockstep.rs#L1173-L1174)) so every interior pointer into a live `with_storage` allocation is known not to wrap to null, benefiting `memcmp`, `!nonnull` loads, and `reaches`/`may_touch` uniformly.
   - Add positive boundary fixtures near the address-space limit and negative controls in [`mir2llvm-tv/tests/controls.rs`](/mir2llvm-tv/tests/controls.rs) proving a genuinely nullable `memcmp` pointer (or out-of-bounds wrapping pointer) is still refuted.

3. **Inspect minimized `f107_51` and fix the uninitialized-byte failure:**
   - Minimize `fuzz::f107_51` (reproducing seed 107 from `#768`'s generator or capturing its exact MIR against `main`'s `mir2llvm-tv`) and leave the cause open until its minimized MIR and SMT query show whether the generator reads an unwritten padding/variant byte or reads a MIR-defined byte whose mark `mir2llvm-tv` lost across a bulk copy or aggregate access.
   - Fix the proven root cause: if the generator emits a read of an unwritten byte, fix [`mir2llvm-fuzz/src/mir.rs`](/mir2llvm-fuzz/src/mir.rs) to read only written bytes (or fail closed with an explicit unmodeled classification strictly for that uninitialized-byte pattern); if MIR defined the byte, fix byte-mark tracking in [`mir2llvm-tv/src/walk.rs`](/mir2llvm-tv/src/walk.rs). Do not blanket-set `is_modeled = false` on `bytes()` or `shape()`.
   - Add a negative control in [`mir2llvm-tv/tests/controls.rs`](/mir2llvm-tv/tests/controls.rs) proving genuinely uninitialized byte reads remain refuted with `"which may have no value"`.

4. **Retain minimized seeds as permanent fixtures and verify:**
   - Check in both minimized `f22_43` and `f107_51` programs as permanent `mir2llvm-tv` regression tests (including `wasm32` where valid), ensuring future model changes cannot silently accept invalid inputs or regress either seed.
   - Run `just fuzz-mir --tier1 --start 22 --functions 96`, `just fuzz-mir --tier1 --start 107 --functions 96`, `just tv-unit`, `just tv --check-coverage --all-targets`, and `just ci`.

5. **Verification (proven vs validated vs tested):**
   - **Proven:** Rattle's 64-bit MIR proofs are unchanged.
   - **SMT-validated:** Pre-`opt` LLVM IR across all permanent crates in [`mir2llvm-tv/coverage.toml`](/mir2llvm-tv/coverage.toml) (`just tv --check-coverage --all-targets`) and the minimized `f22_43` / `f107_51` fixtures (`just tv-unit`).
   - **Tested only:** Negative controls in [`mir2llvm-tv/tests/controls.rs`](/mir2llvm-tv/tests/controls.rs), `just fuzz-mir --tier1` differential runs, and `just ci`.

## Closes

- [mir2llvm-tv fails random programs whose storage may wrap, or that read a byte without a value](https://github.com/kixel-ai/snek/issues/779)

## Related

- [Type mir2llvm options, tie modules to them, and guard ABI helpers](https://github.com/kixel-ai/snek/pull/768) - PR `#768` edits `mir2llvm-fuzz/src/mir.rs` and produced seed 107

## Hosts

- linux - runs `mir2llvm-tv` (`nix develop .#tv` with Z3 and Bitwuzla), `just fuzz-mir`, and `just ci`
