# [XS] Delete wasm2lean and fix README provenance

## Goal

Remove the broken, unshipped `wasm2lean/` proofs and their leaf-only shims (`rattle/{moq_auth,kuic_wire,moq_wire}/src/leaf.rt`), and update [`README.md`](/README.md) so no claim rests on modules `main` no longer produces. Automated translation validation on the shipping `mir2llvm` backend replaces `wasm2lean`.

## Plan

Decided 2026-12-24: ✅ delete `wasm2lean/` and replace it with automated `mir2llvm` translation validation (`MIR` ↔ `-O0` LLVM IR SMT bisimulation + Alive2 on `opt -O3`) (rejected: repairing `auth`/`packet` on `mir2rs`+`rustc` with a CI hash gate; retargeting minimal leaves onto `mir2wasm`; deleting without replacement TV).

Culprit of the #255 drift: commit `527b8781` introduced `rt::TwoBytes` in `mir2rs` for 2-byte enums (`Option<u8>`), invalidating the pinned `auth` and `packet` `.wasm` hashes and breaking `wasm2lean/auth/Proof.lean` and `wasm2lean/packet/Reader.lean` without CI noticing. Because nothing ships standalone `mir2rs`+`rustc` `.wasm` leaves (`mir2llvm` owns native FFI, `mir2js` owns web, and `moq_auth` is scheduled to graduate out of `rattle2`), maintaining brittle LLVM-pattern Lean proofs slows `mir2rs` without protecting shipping artifacts.

- Delete [`wasm2lean/`](/wasm2lean) completely.
- Remove the `wasm2lean` and `wasm2lean-bugs` recipes from [`justfile`](/justfile).
- Remove the `wasm2lean`-only leaf shims and recorded `leaf_cases` artifacts:
  - [`rattle/moq_auth/src/leaf.rt`](/rattle/moq_auth/src/leaf.rt) (and its `pub mod leaf`, `snek.toml` exports, `mir/leaf_cases.txt`, and `generated/moq_auth/tests/interpreter.rs` entry).
  - [`rattle/kuic_wire/src/leaf.rt`](/rattle/kuic_wire/src/leaf.rt) (and its `pub mod leaf`, `snek.toml` exports, `mir/leaf_cases.txt`, and `generated/kuic_wire/tests/cases.rs` `leaf_cases` test).
  - [`rattle/moq_wire/src/leaf.rt`](/rattle/moq_wire/src/leaf.rt) (and its `pub mod leaf`, `snek.toml` exports, `mir/leaf_cases.txt`, `api.json`, `generated/moq_wire/tests/interpreter.rs`, `generated/moq_wire/tests/miri/leaf_cases.txt`, and the `moq_wire::leaf::leaf_cases` call in [`mir2llvm/bench/bench_moq_wire/src/main.rt`](/mir2llvm/bench/bench_moq_wire/src/main.rt)).
  - **Keep [`rattle/varint`](/rattle/varint)** — it is still used by `rattle/mir2wasm`, `mir2llvm`, and `mir2js`.
- Re-prove and upload updated MIR for `moq_auth`, `kuic_wire`, and `moq_wire` (`just mir` + `just upload`), update [`rattle/stdlib32/catalog.txt`](/rattle/stdlib32/catalog.txt) (`just stdlib32-programs`), and check [`rattle/moq_wire/api.json`](/rattle/moq_wire/api.json) (`snek-ffi` tests).
- Update [`README.md`](/README.md): remove the "A proof of compiled bytes" section and its row in "What is proven, and what is only tested", and note clearly that `mir2rs`, `mir2llvm`, and `mir2js` are tested today while automated `mir2llvm` translation validation is tracked under `quest/m12/mir2llvm-tv/`.
- Update [`quest/m12/README.md`](/quest/m12/README.md), [`quest/m13/README.md`](/quest/m13/README.md) (updating its `/wasm2lean` reference), and [`quest/README.md`](/quest/README.md) to reflect that `wasm2lean` has been removed.
- Run `just ci` and confirm zero stale `wasm2lean` or `leaf_cases` references remain across `rattle/`, `generated/`, `mir2llvm/`, `quest/`, and `README.md`.

## Closes

- [#255](https://github.com/kixel-ai/rattle2/issues/255)

## Related

- [Validate mir2llvm opt -O3 passes with Alive2](/quest/m12/mir2llvm-tv/alive2-opt-gate.md) - automated optimization-pass validation replacing `wasm2lean`
- [SMT translation validation for mir2llvm MIR to LLVM IR](/quest/m12/mir2llvm-tv/mir-ir-bisim.md) - automated lowering validation replacing `wasm2lean`
- [Retire moq_auth shadow port after moq graduation](/quest/m14/retire-moq-auth.md) - no longer needs to repoint `wasm2lean/auth`

## Hosts

- linux - re-proving `moq_auth`, `kuic_wire`, and `moq_wire` after removing `leaf.rt` requires x86-64 Linux
- x86_64
