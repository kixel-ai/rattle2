# [M] Drop from snek ffi what no proven crate exports

## Goal

`snek ffi` and [`snek-std`](/snek-std) support values that any thread may use, and borrows from one handle. They refuse every other shape by its name. What then remains of the runtime is what [the next quest](/quest/m13/ffi-runtime.md) proves.

## Plan

- **Why:** `snek-std` has 5,018 lines. `refs.rs`, `lend.rs` and `thread.rs`, 2,161 of them, are mostly for shapes that only [`boundary`](/rattle/boundary/src/owned.rt) and [a library written for the tests](/snek-ffi/replay/src/lent.rs) export. `slab`, `moq_wire`, `moq_auth`, `moq_mux_core` and `moq_track` export values that are `Send`, and lend bytes of one handle.
- **Delete, and refuse:**
  - a value that isn't `Send`, with its home threads and the `_homed` functions
  - a borrow of a borrow, one from several lenders, and a `&mut` out of a `&mut`
- **Keep:** `slab`'s `chunk`, `get` and `tail`, and `moq_track`'s `bytes`, with a status for a borrow that was kept too long. A value that is `Send` but not `Sync` is used by one call at a time.
- First look through what each crate here exports and what the quests of [m11](/quest/m11/README.md) plan. A shape that one of them needs stays.
- Do it in C, C++, Python and Go. Each shape that goes leaves a test that it is refused. The functions that stay keep their names, types and answers.
- Say how many lines went, and what the tests of the four languages take in CPU time before and after.

Decided 2026-12-24: ✅ bring a shape back when a proven crate exports it (rejected: proving all of them now).

## Related

- [Go](https://github.com/kixel-ai/rattle2/pull/210) and [Python](https://github.com/kixel-ai/rattle2/pull/212) - land first, as this changes both

## Hosts

- linux - from committed or fetched MIR, so `azure-arm`, `fedora` or `desktop`
- macos - `mini`, for the same checks
