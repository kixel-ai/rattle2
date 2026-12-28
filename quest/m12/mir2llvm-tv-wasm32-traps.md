# [M] Validate wasm32 checked-overflow traps and enable wasm32 coverage in mir2llvm-tv

## Goal

Extend [`mir2llvm-tv`](/mir2llvm-tv) with 32-bit MIR `.strict` trap-on-overflow semantics and `llvm.trap` / shared overflow-trap CFG matching, add positive and negative SMT regression tests, and enable `wasm32` validation in [`mir2llvm-tv/coverage.toml`](/mir2llvm-tv/coverage.toml).

Non-goals: proving Rattle's `core`/`alloc`/`std` for 32-bit (tracked in [`kixel-ai/rattle#11`](https://github.com/kixel-ai/rattle/issues/11)), validating post-`-O0` stages (`wasm32.c`, `opt`, `llc`, `wasm-ld`, `wasm-opt`, `web.mjs`), or gating [`#568`](https://github.com/kixel-ai/rattle2/issues/568) (`snek js` starts tested only on `wasm32` per [`VISION.md`](/VISION.md)).

## Plan

Decided 2026-12-27 (maintainer, `/quest-plan` on [`#569`](https://github.com/kixel-ai/rattle2/issues/569)):
- ✅ Validate `mir2llvm`'s `-O0` `wasm32` IR via 32-bit checked-overflow refinement in `mir2llvm-tv`, gated on PR `#558` landing and non-blocking for `#568` (`wasm32` starts tested only per [`VISION.md`](/VISION.md)).
- Rejected alternatives:
  - Leaving `wasm32` permanently tested only (forfeits function-level SMT equivalence checks that native `mir2llvm` targets already have).
  - Gating `#568` (`snek js` moving to `mir2llvm -> wasm32`) on `#569` (reverses `VISION.md`'s settled tested-only start for `wasm32`).
  - Waiting on unscheduled [`kixel-ai/rattle#11`](https://github.com/kixel-ai/rattle/issues/11) (32-bit Rattle stdlib proofs) before adding `wasm32` validation (32-bit parameterization is required either way, and checked-overflow refinement validates what `mir2llvm` emits today).
  - Reusing `rattle-ir`'s `LayoutTable` inside `mir2llvm-tv` (breaks the independent two-readings invariant in [`mir2llvm-tv/tests/layouts.rs:1-3`](/mir2llvm-tv/tests/layouts.rs#L1-L3)).

Implementation steps:

1. **32-bit MIR `.strict` checked-overflow semantics ([`mir2llvm-tv/src/source.rs`](/mir2llvm-tv/src/source.rs))**
   - Under 32-bit mode, 64-bit-proved MIR `.strict` operations ([`source.rs:675-676`](/mir2llvm-tv/src/source.rs#L675-L676) `Unary::Neg`, [`source.rs:682-686`](/mir2llvm-tv/src/source.rs#L682-L686) `Unary::Abs(Mode::Strict)`, [`source.rs:798-804`](/mir2llvm-tv/src/source.rs#L798-L804) `Binary::Add`/`Sub`/`Mul(Mode::Strict)`, [`source.rs:813-828`](/mir2llvm-tv/src/source.rs#L813-L828) `Binary::Div`/`Rem(Mode::Strict)`, [`source.rs:857-868`](/mir2llvm-tv/src/source.rs#L857-L868) `Binary::Shl`/`Shr(Mode::Strict)`, [`source.rs:955-1000`](/mir2llvm-tv/src/source.rs#L955-L1000) `Cast::Exact` and float-to-int casts, [`source.rs:1320-1326`](/mir2llvm-tv/src/source.rs#L1320-L1326) `Intrinsic::FunnelShl`/`FunnelShr`) cannot assume the 64-bit proof rules out 32-bit overflow.
   - Model each strict operation at 32 bits as **defined** when its guard holds / result fits in 32 bits and **undefined** otherwise. Require `mir2llvm`'s `-O0` `wasm32` IR (emitted with `Facts::default()`, no 64-bit-only `nuw`/`nsw`/`exact`/`llvm.assume` assumptions) to refine every defined 32-bit execution identically and to trap via `llvm.trap` without prior UB (no poison, div-by-zero, overshift, or out-of-bounds memory access before the trap) whenever the 32-bit strict condition fails.

2. **`llvm.trap` semantics and shared overflow-trap CFG matching ([`mir2llvm-tv/src/target.rs`](/mir2llvm-tv/src/target.rs), [`mir2llvm-tv/src/lockstep.rs`](/mir2llvm-tv/src/lockstep.rs))**
   - Add `llvm.trap` handling in [`target.rs`](/mir2llvm-tv/src/target.rs), building on existing `*.with.overflow.*` intrinsic support ([`target.rs:1079-1091,1298-1308`](/mir2llvm-tv/src/target.rs#L1079-L1091)).
   - Add shared overflow-trap block CFG matching in [`lockstep.rs`](/mir2llvm-tv/src/lockstep.rs) for `mir2llvm`'s guarded pattern (`br i1 %cond, label %holdsN, label %trap` leading to the function's shared `trap: call void @llvm.trap(); unreachable` block):
     - Prove that the trap branch is taken only when the corresponding 32-bit MIR strict precondition is violated (never trapping on a defined 32-bit execution), and that whenever the precondition fails, LLVM reaches `llvm.trap` without prior UB.
     - Keep MIR `Statement::Abort` (`mir2llvm_abort`) distinct from checked-overflow `llvm.trap` paths.

3. **Positive & negative SMT regression tests and `coverage.toml` enablement**
   - Add positive `wasm32` SMT tests covering pointer arithmetic, slices, `dyn` dispatch, statics, and checked overflow/div/rem/shift/neg/abs/cast traps across both defined and overflowing inputs.
   - Add negative `wasm32` control tests (in [`mir2llvm-tv/tests/controls.rs`](/mir2llvm-tv/tests/controls.rs) or a dedicated `wasm32` test file) confirming `mir2llvm-tv` catches buggy translations: missing overflow check, trapping on a defined 32-bit input, UB (e.g. `sdiv`/`shl`) executed before the guard branch, inverted or off-by-one overflow condition, and wrong 32-bit offset/layout.
   - Extend [`mir2llvm-tv/src/subject.rs`](/mir2llvm-tv/src/subject.rs), [`mir2llvm-tv/src/main.rs`](/mir2llvm-tv/src/main.rs), and [`mir2llvm-tv/coverage.toml`](/mir2llvm-tv/coverage.toml) to validate `Target::Wasm32` modules alongside `Target::LinuxX64` for supported crates, explicitly listing any `wasm32`-refused exports/functions (such as threads, syscalls, or 64-bit-only `usize` constants) so nothing is silently skipped.

4. **Trust-base boundary documentation & verification**
   - Update [`docs/mir2llvm.md`](/docs/mir2llvm.md) and [`quest/m12/README.md`](/quest/m12/README.md) in the implementation PR to state the exact trust-base boundary:
     - **Proven (Rattle/AnTT):** only the 64-bit Rattle MIR of each crate (not 32-bit stdlib proofs, which await [`kixel-ai/rattle#11`](https://github.com/kixel-ai/rattle/issues/11)).
     - **SMT-validated (`mir2llvm-tv` with Z3/Bitwuzla):** `MIR -> -O0 wasm32 LLVM IR` under 32-bit checked-overflow refinement (defined 32-bit executions agree; 32-bit strict overflows trap via `llvm.trap` without prior UB).
     - **Tested only:** `wasm32.c`, `opt`, `llc`, `wasm-ld`, `wasm-opt`, `web.mjs`, JS/TS wrappers, and browser/Node/Bun replays.
   - Run `nix develop .#tv --command cargo test -p mir2llvm-tv`, `nix develop .#tv --command cargo run -p mir2llvm-tv`, and `just ci`.

## Closes

- https://github.com/kixel-ai/rattle2/issues/569

## Required

- [Parameterize mir2llvm-tv for 32-bit targets and wasm32 IR](/quest/m12/mir2llvm-tv-32bit-targets.md) - Needs 32-bit pointer/layout/IR parameterization first

## Related

- [Spike mir2llvm to wasm32 to replace mir2wasmgc](/quest/m14/mir2llvm-wasm32-spike.md) - Non-blocking for `#568`; `wasm32` starts tested only per [`VISION.md`](/VISION.md)
- [`kixel-ai/rattle2#568`](https://github.com/kixel-ai/rattle2/issues/568) - `snek js` backend switch; not blocked by this quest
- [`kixel-ai/rattle#11`](https://github.com/kixel-ai/rattle/issues/11) - 32-bit Rattle stdlib proofs (would allow dropping checked-overflow traps later)

## Hosts

- linux - runs `mir2llvm-tv` (Z3/Bitwuzla) and `just ci`
