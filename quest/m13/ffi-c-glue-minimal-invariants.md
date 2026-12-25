# [XS] Emit only referenced ffi_runtime parametricity proofs in snek ffi C glue

## Goal

Fix `snek ffi CRATE --lang c` ([`snek-ffi/src/rattle.rs`](/snek-ffi/src/rattle.rs)) so generated `<crate>_c` Rattle crates prove cleanly with `snek prove` even when the source crate exports only plain-value functions or uses only a subset of `ffi_runtime`'s `cross::Packed`, `cross::Single`, and `object::Shared` types, and add automated regression tests covering plain-value and partial-subset crates.

Non-goals: changing `rattle/ffi_runtime` contracts or C ABI behavior (covered by [`ffi-std-header-contract`](/quest/m13/ffi-std-header-contract.md), [`ffi-runtime-free-during-hold`](/quest/m13/ffi-runtime-free-during-hold.md), and [`ffi-runtime-fast-handle-calls`](/quest/m13/ffi-runtime-fast-handle-calls.md)).

## Plan

Culprit PR: [PR #333](https://github.com/kixel-ai/rattle2/pull/333) (surfaced while testing [PR #332](https://github.com/kixel-ai/rattle2/pull/332)).

Implementation:

- **Emit only needed `is_parametric` proofs in [`snek-ffi/src/rattle.rs`](/snek-ffi/src/rattle.rs):**
  - Currently `snek-ffi/src/rattle.rs:305,558-579` unconditionally emits `{name}/proofs/Invariants.antt` importing all three goals (`ffi_runtime-cross-Packed-is_parametric-goal`, `ffi_runtime-cross-Single-is_parametric-goal`, `ffi_runtime-object-Shared-is_parametric-goal`), which Rattle rejects as missing whenever the generated C wrapper functions do not instantiate one or more of those types.
  - Determine which of `cross-Packed` (borrowed slices/refs via `Borrow`/`Near`), `cross-Single` (single-object/`&str` borrows via `Nearby::Lent`/`Text`), and `object-Shared` (handles/`Nearby::Whole`) the generated functions actually instantiate (confirming exact goal emission rules against Rattle on x86-64 Linux for all four combinations: plain-value-only, handles-only, borrows-only, and full).
  - Emit `{name}/proofs/Invariants.antt` containing only the goals and imports (`from native.List use length-map` only when `cross-Single` is included) for the instantiated types, and omit `{name}/proofs/Invariants.antt` completely (along with any unused `ffi_runtime`/`history` imports in `src/lib.rt` if unneeded) when none of the three are instantiated.
  - Verify existing checked-in `<crate>_c` glue crates that instantiate all three types stay byte-identical (or refresh + re-prove via `just mir --upload` if formatting/imports intentionally tighten).
- **Add regression tests and verify with Rattle:**
  - Add unit tests in `snek-ffi` checking emitted `proofs/Invariants.antt` (presence/absence and exact goals) for a plain-value-only export (`fn double(x: u32) -> u64`), a handle-only export, and a borrow-only export.
  - Add an end-to-end proof test (under `just test-prove` or `snek-ffi/test.sh` on x86-64 Linux) generating and proving a plain-value-only crate (`snek ffi <crate> --lang c` followed by `snek prove`).
- **Verification (proven vs tested):**
  - **Proven:** generated plain-value and partial-subset `<crate>_c` Rattle glue crates pass `snek prove` on 64-bit x86-64 Linux. **Tested only:** `snek-ffi` code generator unit tests and C/C++/Go/Python FFI test suites.
  - Run `cargo test -p snek-ffi`, `just test-prove`, and `just ci` on x86-64 Linux.

## Closes

- [#383](https://github.com/kixel-ai/rattle2/issues/383)

## Related

- [Run snek alone in any repository, from Nix or a release](/quest/m9/graduate/snek-standalone.md) - PR #332 surfaced this failure when testing standalone `snek ffi` on a plain-value crate

## Hosts

- linux - verifying generated `<crate>_c` proofs with `snek prove` requires Rattle on x86-64 Linux
- x86_64
