# [M] Parameterize mir2llvm-tv for 32-bit targets and wasm32 IR

## Goal

Parameterize [`mir2llvm-tv`](/mir2llvm-tv) by pointer width (`32 | 64`) so it parses `wasm32-unknown-unknown` `-O0` LLVM IR and computes independent 32-bit layouts, calling forms, pointer/index widths, and bulk intrinsics without sharing layout code with [`rattle-ir`](/rattle-ir).

Non-goals: 32-bit MIR `.strict` trap-on-overflow semantics, `llvm.trap` / shared `trap:` block CFG matching, and `wasm32` entries in [`mir2llvm-tv/coverage.toml`](/mir2llvm-tv/coverage.toml) (owned by [`mir2llvm-tv-wasm32-traps.md`](/quest/m12/mir2llvm-tv-wasm32-traps.md)); 32-bit Rattle `core`/`alloc`/`std` proofs (tracked in [`kixel-ai/rattle#11`](https://github.com/kixel-ai/rattle/issues/11)); or gating [`#568`](https://github.com/kixel-ai/rattle2/issues/568) (`snek js` starts tested only on `wasm32` per [`VISION.md`](/VISION.md)).

## Plan

Decided 2026-12-27 (maintainer, `/quest-plan` on [`#569`](https://github.com/kixel-ai/rattle2/issues/569)):
- ✅ Split `#569` into two independently landable `[M]` quests in `quest/m12/`, gated on PR `#558` landing `mir2llvm`'s `wasm32` target and non-blocking for `#568`. Preserve `mir2llvm-tv`'s independent layout and form implementations rather than reusing `rattle-ir`'s `LayoutTable`, so a layout bug must exist in both readings to go unseen (rejected: reusing `rattle-ir` layouts inside `mir2llvm-tv`; gating `#568` on `#569`; leaving `wasm32` permanently tested only).

Implementation steps:

1. **Parameterize LLVM IR parsing and target headers ([`mir2llvm-tv/src/llvm.rs`](/mir2llvm-tv/src/llvm.rs))**
   - Add a pointer-width / target field on `llvm::Module` (e.g., `ptr_bits: u32` or a `Target` enum covering `X64`, `Arm64`, and `Wasm32`). Note that `mir2llvm-tv` already accepts both `x86_64-unknown-linux-gnu` (`X64`) and `aarch64-unknown-linux-gnu` (`ARM64`) 64-bit Linux headers ([`llvm.rs:999-1010`](/mir2llvm-tv/src/llvm.rs#L999-L1010), exercised by [`mir2llvm-tv/tests/bits.rs`](/mir2llvm-tv/tests/bits.rs)) — add `wasm32-unknown-unknown` `target datalayout` / `target triple` acceptance alongside them, plus 32-bit runtime `WASM32_DECLARATIONS` (`i32` sizes/alignments, without thread/wait/write hooks) alongside `DECLARATIONS` ([`llvm.rs:322-335`](/mir2llvm-tv/src/llvm.rs#L322-L335)).
   - Parameterize `Ty::lane_bits`, `stored_bytes`, and `own_align` ([`llvm.rs:23-32,976-996`](/mir2llvm-tv/src/llvm.rs#L23-L32)) by pointer width so `Ty::Pointer` yields `32` vs `64` bits (`4` vs `8` bytes and alignment) instead of hardcoding `64`.
   - Parse `getelementptr` index operands in both instructions ([`llvm.rs:766-776`](/mir2llvm-tv/src/llvm.rs#L766-L776)) and global initializers ([`llvm.rs:953-963`](/mir2llvm-tv/src/llvm.rs#L953-L963)) with the module's word integer type (`i32` on 32-bit, `i64` on 64-bit) rather than requiring `i64`.

2. **Parameterize independent layouts and calling forms ([`mir2llvm-tv/src/layout.rs`](/mir2llvm-tv/src/layout.rs), [`mir2llvm-tv/src/form.rs`](/mir2llvm-tv/src/form.rs), [`mir2llvm-tv/tests/layouts.rs`](/mir2llvm-tv/tests/layouts.rs))**
   - Strictly preserve the independence invariant in [`mir2llvm-tv/tests/layouts.rs:1-3`](/mir2llvm-tv/tests/layouts.rs#L1-L3): do **not** reuse `rattle-ir`'s `LayoutTable`.
   - Parameterize `Layouts` ([`layout.rs:395-466`](/mir2llvm-tv/src/layout.rs#L395-L466)) by pointer width (`4` vs `8` bytes): size/align of `Type::Usize`, `Type::Isize`, `Type::RawPointer`, and `Type::NonNull` (`from_zero(ptr_bytes, ...)` for `RawPointer`/`NonNull` niches), and max object size `i32::MAX` vs `i64::MAX` ([`layout.rs:464`](/mir2llvm-tv/src/layout.rs#L464)).
   - Parameterize `Module::scalar` and `Module::form` ([`form.rs:84,111-125,151-169`](/mir2llvm-tv/src/form.rs#L111-L169)) by `ptr_bytes` (`4` vs `8`): scalar widths for `Usize`/`Isize`/`RawPointer`/`NonNull`, register-passed word budget `2 * ptr_bytes` (`8` vs `16` bytes), `step_by(ptr_bytes as usize)`, and pointer-slot checks `bytes == ptr_bytes && pointers.contains(&at)`.
   - Extend [`mir2llvm-tv/tests/layouts.rs`](/mir2llvm-tv/tests/layouts.rs) (`two_readings_of_the_rules_agree` and `what_is_too_large`) to check `Layouts` against `rattle_ir::types::Types::layout` for both `Width::Bits64` and `Width::Bits32` (including 32-bit `> i32::MAX` size refusal).

3. **Parameterize pointer/`usize`/`isize` widths and bulk intrinsics across symbolic execution**
   - [`mir2llvm-tv/src/term.rs`](/mir2llvm-tv/src/term.rs): parameterize `Terms` with the module's pointer/word width so `Terms::number` ([`term.rs:158-159`](/mir2llvm-tv/src/term.rs#L158-L159)) produces `32`- or `64`-bit constants and `Terms::split_address` ([`term.rs:247-250`](/mir2llvm-tv/src/term.rs#L247-L250)) uses `self.width(address)` rather than hardcoding `64`.
   - [`mir2llvm-tv/src/module.rs`](/mir2llvm-tv/src/module.rs): initialize `Terms` and `Layouts` from `llvm.ptr_bits`; parameterize `Module::number` (`Node::Address` width at [`module.rs:163`](/mir2llvm-tv/src/module.rs#L163)), vtable layout (`{ i32, i32, i32 }` aligned to 4 vs `{ i32, i64, i64 }` aligned to 8 at [`module.rs:483-506`](/mir2llvm-tv/src/module.rs#L483-L506)), static address stride `at += ptr_bytes` ([`module.rs:716`](/mir2llvm-tv/src/module.rs#L716)), pointer variables in `dispatch`/`export`/`explores` ([`module.rs:588,899,1124`](/mir2llvm-tv/src/module.rs#L588)), and `by_value` narrow-integer extension rules ([`module.rs:948-956`](/mir2llvm-tv/src/module.rs#L948-L956)) for `wasm32`.
   - [`mir2llvm-tv/src/walk.rs`](/mir2llvm-tv/src/walk.rs): thread pointer width through `bytes_of` / `register_of` ([`walk.rs:826-895`](/mir2llvm-tv/src/walk.rs#L826-L895)) and memory bounds checks (`touches`, `may_touch`, `accessed` at [`walk.rs:725-815`](/mir2llvm-tv/src/walk.rs#L725-L815), masking address offset deltas to pointer width).
   - [`mir2llvm-tv/src/source.rs`](/mir2llvm-tv/src/source.rs): parameterize `table_field` and `measure` ([`source.rs:341-359`](/mir2llvm-tv/src/source.rs#L341-L359): table size `3 * ptr_bytes`, alignment `ptr_bytes`, field offsets `ptr_bytes` and `2 * ptr_bytes`), handle 64-bit two's-complement negative `isize` MIR constants when narrowing to 32-bit in `constant` ([`source.rs:157-166`](/mir2llvm-tv/src/source.rs#L157-L166)), and audit `zero_extend` / pointer-width calls (`Vector::ToBitmask` at [`source.rs:1114`](/mir2llvm-tv/src/source.rs#L1114) remains `u64`).
   - [`mir2llvm-tv/src/target.rs`](/mir2llvm-tv/src/target.rs): parameterize `WRITERS` ([`target.rs:13-17`](/mir2llvm-tv/src/target.rs#L13-L17): `.i32` and `.i64` variants of `llvm.memcpy`/`llvm.memmove`/`llvm.memset`), bulk copy/fill length width ([`target.rs:229,798`](/mir2llvm-tv/src/target.rs#L229)), `Instruction::Step` index width ([`target.rs:365`](/mir2llvm-tv/src/target.rs#L365)), `number_of` / `stored_bytes` / `own_align` ([`target.rs:321-355,569`](/mir2llvm-tv/src/target.rs#L569)), and `fill` loop index type ([`target.rs:1221-1237`](/mir2llvm-tv/src/target.rs#L1221-L1237): `Ty::Int(ptr_bits)`).
   - [`mir2llvm-tv/src/lockstep.rs`](/mir2llvm-tv/src/lockstep.rs): parameterize storage address width ([`lockstep.rs:1072`](/mir2llvm-tv/src/lockstep.rs#L1072): `variable(ptr_bits)`), bulk intrinsics ([`lockstep.rs:1234-1237`](/mir2llvm-tv/src/lockstep.rs#L1234-L1237): `.i32` vs `.i64`), and runtime call result width ([`lockstep.rs:1503`](/mir2llvm-tv/src/lockstep.rs#L1503)).

4. **Verification (proven vs tested)**
   - **Proven:** nothing new (Rattle proofs cover only 64-bit MIR).
   - **SMT-validated (`mir2llvm-tv`):** existing 64-bit x86-64/ARM64 `mir2llvm-tv` checks ([`coverage.toml`](/mir2llvm-tv/coverage.toml), [`tests/bits.rs`](/mir2llvm-tv/tests/bits.rs), [`tests/controls.rs`](/mir2llvm-tv/tests/controls.rs)) stay green without regressions, plus targeted unit tests validating trap-free 32-bit `wasm32` functions (pointer arithmetic, slices, statics, `dyn` dispatch, bulk copies). Leave 32-bit `.strict` overflow traps and `wasm32` `coverage.toml` entries to [`mir2llvm-tv-wasm32-traps.md`](/quest/m12/mir2llvm-tv-wasm32-traps.md).
   - **Tested only:** [`mir2llvm-tv/tests/layouts.rs`](/mir2llvm-tv/tests/layouts.rs) for both `Width::Bits64` and `Width::Bits32`, [`mir2llvm-tv/tests/terms.rs`](/mir2llvm-tv/tests/terms.rs), and `just ci`.

## Waiting

- kixel-ai/rattle2: [PR #558](https://github.com/kixel-ai/rattle2/pull/558) lands `mir2llvm`'s `wasm32` target on `main` (check via `gh pr view 558 --json state,mergedAt`; tracked by [`mir2llvm-wasm32-spike.md`](/quest/m14/mir2llvm-wasm32-spike.md), which sits in later milestone `m14` and therefore cannot be listed under `## Required` from `m12`).

## Related

- [Spike mir2llvm to wasm32 to replace mir2wasmgc](/quest/m14/mir2llvm-wasm32-spike.md) - PR #558 lands the `mir2llvm` `wasm32` target this quest validates
- [`kixel-ai/rattle2#569`](https://github.com/kixel-ai/rattle2/issues/569) - tracked to completion by [`mir2llvm-tv-wasm32-traps.md`](/quest/m12/mir2llvm-tv-wasm32-traps.md)
- [Validate wasm32 checked-overflow traps and enable wasm32 coverage in mir2llvm-tv](/quest/m12/mir2llvm-tv-wasm32-traps.md) - follow-up adding 32-bit `.strict` trap semantics and `wasm32` coverage

## Hosts

- linux - runs `mir2llvm-tv` (Z3/Bitwuzla) and `just ci`
