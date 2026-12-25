# [S] Allow snek ffi no_foreign_callback for recursive functions without callbacks

## Goal

Drop `EffectFlags::RECURSES` from `unsure` in [`snek-ffi/src/collect.rs`](/snek-ffi/src/collect.rs) (and remove the unused `RECURSES` bit from [`rattle-ir/src/mono/effects.rs`](/rattle-ir/src/mono/effects.rs) — or `rattle-lower` if [`split-rattle-ir-layers`](/quest/m9/dag-and-conflicts/split-rattle-ir-layers.md) has already landed — if nothing else reads it) so `EffectTable`'s exact cycle-aware effect summary marks callback-free recursive functions `no_foreign_callback: true`, audit every newly promoted function across `moq_wire`, `slab`, `ffi`, and the replay crates, and refresh the committed `api.json` locks.

Non-goals: changing `no_block` classification (recursive functions still carry `LOOPS_OR_RECURSES`), gating Go's `#cgo nocallback` directives (owned by [`ffi-go-nocallback-and-python-abi3t`](/quest/m13/ffi-go-nocallback-and-python-abi3t.md)), or migrating `mir2rs` onto `rattle-ir` (owned by [`mir2rs-on-rattle-ir`](/quest/m13/mir2rs-on-rattle-ir.md)).

## Plan

Culprit PR: [PR #336](https://github.com/kixel-ai/rattle2/pull/336) intentionally left `EffectFlags::RECURSES` in `unsure` solely to keep `api.json` locks byte-identical during the `EffectTable` migration.

Decided 2026-12-25:
- ✅ Trust `EffectTable`'s SCC fixpoint for recursive functions (`MAY_CALLBACK` already propagates across every call cycle, stand-in, closure, and `dyn` call), remove `EffectFlags::RECURSES` from `unsure` (and delete `EffectFlags::RECURSES` if unused anywhere else), audit all ~42 newly promoted functions explicitly before refreshing `api.json` locks, and add regression tests for both callback-free recursion (`true`) and recursion reaching a callback/stand-in/`dyn` (`false`) (rejected: keeping `RECURSES` conservatively in `unsure` forever; rejected: refreshing `api.json` without manually auditing every newly promoted export for deadlock risk).

Implementation:

- **Refine `no_foreign_callback` and clean up `EffectFlags` ([`snek-ffi/src/collect.rs`](/snek-ffi/src/collect.rs), [`rattle-ir/src/mono/effects.rs`](/rattle-ir/src/mono/effects.rs)):**
  - Change `let unsure = EffectFlags::MAY_CALLBACK | EffectFlags::RECURSES;` in [`snek-ffi/src/collect.rs`](/snek-ffi/src/collect.rs) to `EffectFlags::MAY_CALLBACK`.
  - Check all references to `EffectFlags::RECURSES` across the workspace (including `rattle-lower` if [`split-rattle-ir-layers`](/quest/m9/dag-and-conflicts/split-rattle-ir-layers.md) has already moved `mono/effects.rs`); if nothing else reads it, delete `EffectFlags::RECURSES` while keeping `EffectFlags::LOOPS_OR_RECURSES` intact for `no_block`.
- **Audit promotions and refresh committed `api.json` locks:**
  - Regenerate the committed `api.json` locks across `rattle/moq_wire`, `rattle/slab`, `ffi`, and the replay crates and verify `no_block` is unchanged across every export.
  - Audit every function whose `no_foreign_callback` flips from `false` to `true` (~42 functions) and record the audit summary in the PR body, confirming each call cycle contains zero foreign callbacks, stand-ins, or `dyn` calls (since a false `true` can deadlock Python GIL/Go cgo re-entry).
- **Regression tests & verification (proven vs tested):**
  - **Proven:** only input 64-bit Rattle MIR. **Tested only:** `rattle-ir` `EffectTable`, `snek-ffi` collector, `api.json` locks, and C/C++/Go/Python FFI test suites.
  - Add unit tests in `rattle-ir` (or `rattle-lower`) and `snek-ffi` covering: (1) a self- or mutually-recursive function with no callbacks -> `no_foreign_callback == true`, `no_block == false`; (2) a recursive cycle that invokes a callback, stand-in, or `dyn` method -> `no_foreign_callback == false`.
  - Run `cargo test -p rattle-ir -p snek-ffi` and `just ci`.

## Closes

- [Let snek ffi say no_foreign_callback of functions that recurse](https://github.com/kixel-ai/rattle2/issues/338)

## Related

- [Gate Go #cgo nocallback and fix snek-python abi3t type-data UB and init race](/quest/m13/ffi-go-nocallback-and-python-abi3t.md) - gates Go `#cgo nocallback` on `no_foreign_callback`
- [Split rattle-ir into core, rattle-typed, and rattle-lower crates](/quest/m9/dag-and-conflicts/split-rattle-ir-layers.md) - moves `mono/effects.rs` into `rattle-lower` if landed first

## Hosts

- linux - runs from fetched MIR on `azure-arm`, `fedora`, or `desktop`
- macos - `mini`, for the same checks
