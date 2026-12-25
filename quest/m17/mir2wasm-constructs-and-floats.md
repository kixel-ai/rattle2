# [L] Extend mir2wasm with #217 constructs, floats, and kuic_base varints

## Goal

[`rattle/mir2wasm`](/rattle/mir2wasm) compiles and proves soundness (`Means.IsRight`) for functions using shifts, saturating arithmetic, `truncating_cast`, `impl`-named types/witnesses, `u128`, and IEEE-754 floats (`f32`/`f64`), covering `comb` and `kuic_base`'s non-allocating varint exports plus any remaining scalar/niche constructs needed by the four `wasm2lean` leaves (`varint`, `packet`, `auth`, `lite`).

## Plan

**Constructs and soundness proof**

- **From [#217](https://github.com/kixel-ai/rattle2/issues/217):**
  - Types and methods named through `impl` witnesses (resolved during monomorphization in `parse.rt`/`types.rt`, lowering to ordinary calls with no theorem change).
  - Shifts (`shl`, `shr` in strict/wrapping modes), saturating arithmetic (`add.saturating`, `sub.saturating`), and `truncating_cast` — extend `ops.rt`, `lower.rt`, `cover.rt`, and `Means.antt` / `Operators.antt`.
  - `u128`/`i128` as `(i64, i64)` local pairs (or document any unproved ops explicitly in `cover.rt`, keeping unsupported constructs refused by name).
- **IEEE-754 floats (`comb`):** [`rattle/wasm/specs/Run.antt`](/rattle/wasm/specs/Run.antt) already formalizes `float_compares`, `float_computes` (`RattleIeee.Arithmetic`), and `some_nan`. Extend `Holds`, `covers_binary`, `lays_scalar`, and `cover.rt` in [`Means.antt`](/rattle/mir2wasm/specs/Means.antt) so `comb` moves from tested to `--covered` proven.
- **Leaf audit:** check `kuic_wire::leaf::header`, `moq_auth::leaf::{asked, ends, due}`, `moq_wire::leaf::{group, datagram}`, and `kuic_base` varints (including `transmute` for `write_varint` and multi-variant niche enums if reached); add and prove each scalar/layout construct they require, while leaving heap allocation (`map_pages`), atomics, and `swap` explicitly refused by name.

**Checks and measurements**

- Verify `--covered` reports full coverage for `spike`, `varint`, `comb`, and the covered `kuic_base` varint exports (listing every construct as proven vs tested vs refused).
- Plant bugs for the new constructs (wrong shift direction/mask, wrapping instead of saturating, wrong float comparison, wrong `u128` carry) in [`bugs.py`](/rattle/mir2wasm/bugs.py) and verify Rattle rejects each.
- Compare compiled outputs against Rattle's interpreter in wasmtime and V8 on all recorded inputs, and benchmark size and speed beside `mir2rs` wasm32. Update [`README.md`](/README.md#straight-to-webassembly).

**Decisions**

- Decided 2026-12-25: ✅ extend `rattle/mir2wasm` with `#217` constructs plus floats to close the verified WASM chain without `rustc`/LLVM/Lean (rejected: keeping `mir2wasm` frozen in `m17` and maintaining Lean byte proofs in `wasm2lean`).

## Closes

- [mir2wasm: add the five constructs that stop most programs, and compile kuic_base](https://github.com/kixel-ai/rattle2/issues/217)

## Related

- [Retire wasm2lean](/quest/m17/retire-wasm2lean.md) - builds on this construct coverage to replace all four Lean leaf proofs

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
