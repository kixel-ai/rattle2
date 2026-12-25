# [M] Close the parse.rt trust gap with canonical binary MIR

## Goal

Eliminate the fragile text-parsing and unverified enum-layout trust gap in [`rattle/mir2wasm/src/parse.rt`](/rattle/mir2wasm/src/parse.rt) by emitting a canonical, compact binary MIR format (including compiler-checked layouts or verified layout computation) directly from [`rattle/mirtext`](/rattle/mirtext), shared by both `rattle/mir2wasm` and `rattle/miropt`, so the two parser bugs that Rattle previously failed to catch in [`bugs.py`](/rattle/mir2wasm/bugs.py) can no longer bypass the soundness proof.

## Plan

- **Attack the real trust gap ([`README.md`](/README.md#what-the-modules-compute)):** `Means.IsRight` currently trusts `parse.rt` to parse text MIR, monomorphize generics, and compute enum tags/niches (`lt` read as `<=` and enum fields overlapping a tag are both still proved by Rattle and caught only by tests).
- **Canonical binary MIR from `mirtext`:** add a canonical binary export mode to [`rattle/mirtext`](/rattle/mirtext) (small integer opcodes, indexed type/function tables, explicit discriminants/niches/offsets straight from Rattle's compiler structures) — far smaller, faster, and less bug-prone than text lexing/parsing.
- **Prove layout placement & decoder invariants in Rattle:**
  - Extend `layout.rt`'s proven field placement (`place_in_order`) to cover enum tag/niche placement (so overlapping enum fields over a tag is refused by proof, not just tests), OR validate compiler-emitted layouts against `Means.Shaped` / `lays_variants`.
  - Write a clean, total binary decoder crate shared by `rattle/mir2wasm` and `rattle/miropt` (keeping text MIR for human inspection, `rattle-ir` / `mir2rs` / `mir2js` / `mir2llvm`, and `mir2wasm`'s text-fuzzing safety checks).
- **Verify planted parser bugs:** move the two unproved parser bugs in [`bugs.py`](/rattle/mir2wasm/bugs.py) (`lt` as `<=` via opcode enum rather than string matching, and enum field-over-tag via proven layout checks) under proven/structural guarantees and test that damaged binary inputs still produce valid modules or clean refusals in V8/wasmtime.
- Document the shortened TCB explicitly in [`README.md`](/README.md#what-the-modules-compute) (what stays trusted: Rattle's compiler, `mirtext`'s binary emitter, `rattle/wasm/specs/Run.antt`, and the Wasm engine).

**Decisions**

- Decided 2026-12-25: ✅ close the `parse.rt` trust gap via canonical binary MIR + proven layout checks before retiring `wasm2lean` (rejected: retiring `wasm2lean` while leaving `parse.rt`'s text parser and unproved enum layouts in the TCB).

## Related

- [Core MIR→MIR passes](/quest/m14/miropt/core-passes.md) - can share the canonical binary MIR reader
- [Retire wasm2lean](/quest/m17/retire-wasm2lean.md) - requires this trust gap closed before removing Lean byte proofs

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
