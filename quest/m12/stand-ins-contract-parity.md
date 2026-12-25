# [S] Align stand-ins/provider.rs and codec.rs with Rattle contracts

## Goal

Eliminate Rust panics unwinding across `mir2rs` frames from `stand-ins/src/provider.rs`, reconcile `rattle/kuic_provider`'s pure-function `ensures` clauses with mutable key lifetimes (`end()`), and make `stand-ins/src/codec.rs::write_hex` zero-allocation so the stand-ins uphold the `#![never_panics]`, `#![total]`, and functional contracts proved against their Rattle models.

Non-goals: retiring the `stand-ins/src/provider.rs` global ID-table design in favor of opaque handles or dropping `#![never_panics]`/`#![total]` from `rattle/kuic_provider`.

## Plan

Culprit PR for `stand-ins/src/codec.rs`: [PR #52](https://github.com/kixel-ai/rattle2/pull/52). Note open [PR #327](https://github.com/kixel-ai/rattle2/pull/327) (`kuic-endpoint`) adds additional `panic!` sites in `stand-ins/src/provider.rs`; handle all `provider.rs` entrypoints uniformly so none can unwind.

Decided 2026-12-25: ✅ keep `#![never_panics]`/`#![total]` on `rattle/kuic_provider`, abort instead of unwinding in `stand-ins/src/provider.rs`, fix pure-function `ensures` across `end()`, and make `stand-ins/src/codec.rs::write_hex` zero-alloc (rejected: dropping `#![never_panics]`/`#![total]` from `kuic_provider`; retiring the ID-table stand-in seam altogether).

- **Prevent unwinding in [`stand-ins/src/provider.rs`](/stand-ins/src/provider.rs):**
  - Remove `panic!` on missing/ended IDs (e.g. `random` returning `high` matching [`rattle/kuic_provider/src/lib.rt`](/rattle/kuic_provider/src/lib.rt), or aborting explicitly via `std::process::abort()` where no safe fallback exists and documenting the precondition).
  - Wrap calls into user-supplied `Session`/`HeaderKey`/`PacketKey`/`Tokens`/`Random` trait callbacks in `std::panic::catch_unwind` -> `std::process::abort()` (matching the repo's rule in [`quest/README.md`](/quest/README.md) that caller panics inside callbacks abort because Rattle has no unwinding).
- **Reconcile pure-function `ensures` in [`rattle/kuic_provider/src/lib.rt`](/rattle/kuic_provider/src/lib.rt):**
  - `is_retry` (`specs.is_right`) and `open` (`specs.opens`) currently state referentially transparent equality on `(id, inputs)`, which `stand-ins/src/provider.rs::end(id)` (and `&mut self` on `Session::is_retry`) breaks once a key/session is ended or mutated.
  - Scope those `ensures` clauses so callers do not assume identical `(id, inputs)` before and after `end(id)` produce identical results (either weaken/remove cross-`end` purity in `kuic_provider` specs/proofs or thread explicit key-state/liveness ghost state through callers such as `kuic_connection`/`kuic_endpoint`).
- **Make [`stand-ins/src/codec.rs`](/stand-ins/src/codec.rs) `write_hex` zero-allocation:**
  - Check `let room = out.len() / 2; if bytes.len() > room { return Err(room); }` before writing, and encode lowercase hex nibbles directly into `out` without allocating an intermediate `String` (matching [`rattle/codec/src/lib.rt`](/rattle/codec/src/lib.rt)).
- **Proven vs tested & verification:**
  - **Proven** by Rattle (64-bit MIR): updated `rattle/kuic_provider` and dependent `kuic_*` proofs; run `just mir --upload kuic_provider` (and affected dependents).
  - **Tested only:** `stand-ins/src/{provider.rs,codec.rs}` parity tests (including missing/ended ID behavior, panicking callback abort test via subprocess, and zero-allocation `write_hex` oversized-input test).
  - Run `just ci` on x86-64 Linux.

## Related

- [Port and prove kuic's connection](/quest/m10/kuic-connection.md) - calls `kuic_provider`
- [Port and prove kuic's endpoint](/quest/m10/kuic-endpoint.md) - adds provider table entries in PR #327

## Hosts

- linux - `rattle/kuic_provider` proofs run on x86-64 Linux
- x86_64
