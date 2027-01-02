# [S] Diagnose and fix mir2llvm-tv loop-local pairing around compare_exchange

## Goal

Diagnose and fix `mir2llvm-tv`'s loop-local pairing/renewal mismatch on Tier 2 fuzz seed 1 (`fuzz::f59` on `linux-x64`), checking first whether [`fix-mir2llvm-tv-provenance-soundness.md`](/quest/m9/fix-mir2llvm-tv-provenance-soundness.md)'s `lockstep.rs:108-112` learning-loop convergence fix resolves or narrows it; lock the fix with zero-trip (`0..0u32`), one-trip (`0..1u32`), and symbolic-trip (`0..n`) `compare_exchange` loop regressions plus a planted-bug post-loop mismatch negative control in [`mir2llvm-tv/tests/controls.rs`](/mir2llvm-tv/tests/controls.rs); and pass `just fuzz-mir --tier2 --start 1 --functions 96`.

Non-goals: marking seed 1 flaky or ignoring it in `mir2llvm-fuzz`, modifying `mir2llvm`'s emitted LLVM IR unless Rattle's interpreter and compiled LLVM actually disagree, or redesigning pointer provenance (owned by [`fix-mir2llvm-tv-provenance-soundness.md`](/quest/m9/fix-mir2llvm-tv-provenance-soundness.md)).

## Plan

Decided 2027-01-02 (Orchestrator, `/quest-import` for [`#969`](https://github.com/kixel-ai/snek/issues/969)):
- ✅ Plan as a standalone `[S]` quest in `m9` coordinated with [`fix-mir2llvm-tv-provenance-soundness.md`](/quest/m9/fix-mir2llvm-tv-provenance-soundness.md) rather than dispatching an immediate fix PR before root cause is confirmed across syntactic `assigned()`/`written.objects` skew, `finds_pairs` around `CompareExchange`, and `lockstep.rs:108-112` convergence (rejected: immediate fix PR risking speculative patching and `lockstep.rs` merge conflict; folding into already-`[M]` `fix-mir2llvm-tv-provenance-soundness.md`, which explicitly excludes `#969`; skipping seed 1 in the fuzzer).

Verified baseline on `main`:
- Reproducer: `just fuzz-mir --tier2 --start 1 --functions 96` fails `mir2llvm-tv` on `fuzz::f59` (`linux-x64`) with MIR showing `_2 where ways join` / `_3 where ways join` while LLVM's `%v66`/`%v71` still carry `bytes 0..4 of the result of a call` — proving MIR renewed `_2`/`_3` at the loop header while LLVM's corresponding `alloca`s were not paired or not renewed with them.
- [`mir2llvm-tv/src/lockstep.rs:76-114`](/mir2llvm-tv/src/lockstep.rs#L76-L114): learning loop termination (`else if guesses.is_empty() || notes.pairs.len() == known`) appends `guesses` into `notes.pairs` without running another learning pass unless `notes.pointer_count() > slots`.
- [`mir2llvm-tv/src/lockstep.rs:689-747`](/mir2llvm-tv/src/lockstep.rs#L689-L747): `renews()` renews MIR locals in `changed` while unpaired LLVM `alloca`s not in `objects` retain their pre-loop values.
- [`mir2llvm-tv/src/lockstep.rs:779-858`](/mir2llvm-tv/src/lockstep.rs#L779-L858): `goes_round()` computes `changed` syntactically via `assigned(body, &mut changed)` while `objects` comes only from `written.objects` observed during learning; `comes_back()` updates loop records on back edges.
- [`mir2llvm-tv/src/lockstep.rs:885-1037`](/mir2llvm-tv/src/lockstep.rs#L885-L1037) (`finds_pairs` / `finds_pair`) and [`mir2llvm-tv/src/lockstep.rs:1794-1827`](/mir2llvm-tv/src/lockstep.rs#L1794-L1827) (`CompareExchange` lowering `Reg::Struct(vec![it, Reg::Undef])` against [`mir2llvm/src/intrinsic.rs:518-525`](/mir2llvm/src/intrinsic.rs#L518-L525) `cmpxchg` + `extractvalue`).

Implementation steps:

1. **Reproduce and isolate the root cause:**
   - Run `just fuzz-mir --tier2 --start 1 --functions 96`, confirm Rattle's interpreter and `mir2llvm`-compiled output agree on `fuzz::f59` before changing the validator, and minimize `fuzz::f59` to a self-contained MIR test case.
   - Check first whether [`fix-mir2llvm-tv-provenance-soundness.md`](/quest/m9/fix-mir2llvm-tv-provenance-soundness.md)'s `lockstep.rs:108-112` fix (re-running learning when `notes.pairs` grows) resolves or narrows the mismatch; if not, isolate whether the cause is (a) dead zero-trip `for t2 in 0..0u32` loop body creating `assigned(body)` vs `written.objects` skew, or (b) `finds_pairs` / write-time pairing around `CompareExchange`.
2. **Fix loop-local pairing/renewal (`mir2llvm-tv/src/lockstep.rs`):**
   - Fix the confirmed root cause without weakening loop-header equivalence checks or masking real MIR/LLVM divergence on unpaired locals.
3. **Add positive and negative controls (`mir2llvm-tv/tests/controls.rs`):**
   - Add deterministic tests covering zero-trip (`0..0u32`), one-trip (`0..1u32`), and symbolic-trip (`0..n`) `compare_exchange` loops modifying locals across the loop.
   - Add a planted-bug negative control showing a real post-loop local mismatch is still rejected fail-closed by `mir2llvm-tv`.
4. **Verification (proven vs SMT-validated vs tested):**
   - **Proven (64-bit Rattle MIR):** unchanged.
   - **SMT-validated (`mir2llvm-tv`):** pass `just fuzz-mir --tier2 --start 1 --functions 96` and `mir2llvm-tv --check-coverage`.
   - **Tested only:** `cargo test -p mir2llvm-tv`, `just fix`, and `nix develop --command quest gate just ci`.

## Closes

- [mir2llvm-tv fails Tier 2 fuzz seed 1: locals changed in a loop around compare_exchange](https://github.com/kixel-ai/snek/issues/969)

## Required

- [Redesign mir2llvm-tv pointer provenance around explicit MIR bases](/quest/m9/fix-mir2llvm-tv-provenance-soundness.md) - lands the `mir2llvm-tv/src/lockstep.rs:108-112` learning-loop convergence fix that Step 1 checks first

## Related

- [Scale mir2llvm-tv solvers, memoize goal extraction, and deduplicate package loads](/quest/m9/scale-mir2llvm-tv-solvers-and-dedup-loads.md) - sibling `mir2llvm-tv` work touching `lockstep.rs`

## Hosts

- linux - runs `just fuzz-mir --tier2 --start 1 --functions 96`, `cargo test -p mir2llvm-tv`, and `just ci`
- x86_64
- aarch64
