# [S] Unlock per-crate unchecked 32-bit arithmetic in mir2rs

## Goal

Emit unchecked `.strict` arithmetic (`unchecked_add`/`sub`/`mul` and `assert_unchecked`) on `wasm32` and `armv7` in [`mir2rs`](/mir2rs) **only** for crates with a verified `verdict32` certificate (reclaiming ~1/6 of `moq_wire`'s `wasm32` size), while keeping the safe checked `overflow()` fallback for crates without one.

## Plan

Decided 2026-12-24: ✅ gate unchecked 32-bit lowering in `mir2rs` per crate on a verified `verdict32` certificate, keeping checked fallback for unverified 64-bit-only crates (`fanout`, `lock_free`, `loudness`, `boundary`, `spike`) (rejected: unchecked fixed-width arithmetic without a 32-bit verdict; accepting checked arithmetic permanently on 32-bit).

- **Per-crate gating in `mir2rs` ([`mir2rs/src/rt.rs`](/mir2rs/src/rt.rs), [`mir2rs/src/boundary.rs`](/mir2rs/src/boundary.rs), `snek rs emit`):**
  - Thread a verified-32-bit flag from `snek`'s `verdict32` artifact into `mir2rs` emission (hashed into `snek`'s emission cache key and `snek rs materialize` output for graduated `crates.io` tarballs).
  - When a crate has a verified `wasm32` / `armv7` verdict, emit `unchecked_add`/`sub`/`mul` and `core::hint::assert_unchecked` in `rt::Int` and `rt::must` for that target (preserving Rust's `ub_checks` under `debug_assertions`).
  - When a crate lacks a verified 32-bit verdict (or its `verdict32` hash is stale/missing), keep the checked `overflow()` abort path and fail loudly if unchecked 32-bit emission is explicitly requested without a valid verdict.
- **Verification & measurements:**
  - Add negative tests in [`mir2rs/tests/refuse.rs`](/mir2rs/tests/refuse.rs) confirming missing/stale `verdict32` cannot produce unchecked 32-bit output, and verify differential parity plus `debug_assertions`/`ub_checks` arithmetic tests on 32-bit.
  - Run full `snek test` across `wasm32` (`wasmtime`) and `armv7` (`qemu-user`, debug + release) on all verified crates.
  - Run `just size` and benchmark `moq_wire`, `moq_route`, and `rangemap` in `wasmtime`, recording the before/after `wasm32` byte size (expecting ~1/6 savings on `moq_wire`) and speed delta in [`README.md`](/README.md).
  - Update [`README.md`](/README.md), [`rattle/stdlib32/README.md`](/rattle/stdlib32/README.md), and [`quest/README.md`](/quest/README.md) with the exact 32-bit proven-conditional vs. tested boundary.

## Required

- [Zero-patch AnTT 32-bit verdict linker (verdict32)](/quest/m12/verdict32/linker.md) - produces the verified 32-bit verdict that gates unchecked 32-bit lowering

## Related

- [Remove 64-bit Step::greatest loops from moq_wire, moq_model, and moq_session](/quest/m12/verdict32/remove-64bit-range-loops.md) - enables `moq_wire`, `moq_model`, and `moq_session` to qualify for unchecked 32-bit lowering
- [Materialize plain generated Rust into crates.io tarballs](/quest/m9/graduate/crates-io-materialize.md) - includes the verified-32-bit flag in `snek rs emit`'s cache key
