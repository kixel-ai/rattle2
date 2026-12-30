# [S] Trap on out-of-range repr.valid values on wasm32 in mir2llvm and validate in mir2llvm-tv

## Goal

Emit 32-bit validity traps (`%trap` / `llvm.trap`) for out-of-range `Definition.repr.valid` values on `Target::Wasm32` in [`mir2llvm`](/mir2llvm) (at `Rvalue::Construct`, `Intrinsic::Transmute`, `Statement::Store`, and static `Constant::Aggregate` sites) and SMT-validate those exact guards in [`mir2llvm-tv`](/mir2llvm-tv)'s 32-bit refinement checker with positive and negative controls, closing silent niche-packed enum corruption without altering 64-bit codegen.

Non-goals: proving 32-bit `core`/`alloc`/`std` in Rattle (tracked in [`kixel-ai/rattle#11`](https://github.com/kixel-ai/rattle/issues/11)), changing 64-bit `mir2llvm` IR or `mir2llvm-tv` validation, or adding 32-bit runtime bounds/validity checks for `NonNull`, `bool`, or memory accesses beyond `repr.valid` (which remain explicitly documented 32-bit assumptions).

## Plan

Decided 2026-12-30 (`/quest-import` triage for [`#760`](https://github.com/kixel-ai/snek/issues/760)):
- ✅ Guard `repr.valid` intervals on `Target::Wasm32` with one shared unsigned interval rule enforced at MIR `Construct`, `Transmute`, `Store`, and static `Constant::Aggregate` sites in `mir2llvm` and mirrored in `mir2llvm-tv`'s 32-bit refinement checker (rejected: leaving silent `Option<NonZero<T>>` niche corruption documented until `kixel-ai/rattle#11` proves 32-bit `core`/`alloc`, which leaves live soundness bugs in `snek js` packages; relying on late boundary checks, which miss internal niche corruption).

Verified baseline on `main`:
- `Options::is_guarded()` ([`mir2llvm/src/target.rs:154-156`](/mir2llvm/src/target.rs#L154-L156)) enforces `Facts::default()` on `Target::Wasm32` and emits `%trap` branches via `Code::test` ([`mir2llvm/src/code.rs:317-337`](/mir2llvm/src/code.rs#L317-L337)) for strict arithmetic, divisions, shifts, and casts, but `mir2llvm` never reads `Definition.repr.valid` ([`rattle-ir/src/syntax.rs:114`](/rattle-ir/src/syntax.rs#L114); `mir2llvm/src/form.rs:10-25` only tracks `Bool` and `NonNull`).
- Because Rattle proves `NonZero<T>` / `repr.valid` for 64-bit `core`/`alloc` only (`kixel-ai/rattle#11`), 32-bit wrapping `usize` arithmetic on `wasm32` (direct or indirect via control flow) can construct a zero `NonZero<usize>` and silently corrupt niche-packed `Option<NonZero<usize>>` into `None` without trapping — both internally and across JS boundaries, since [`mir2llvm/src/web.rs:643`](/mir2llvm/src/web.rs#L643) exposes any struct with private fields (such as `Option<OpaqueWithPrivateNonZero>`) directly as `Is::Hidden` even though top-level `Structure::NonZero` is refused at [`mir2llvm/src/web.rs:648`](/mir2llvm/src/web.rs#L648).
- [`mir2llvm-tv/src/layout.rs:49,526-559`](/mir2llvm-tv/src/layout.rs#L526-L559) already records `Shape.valid` alongside `rattle-ir/src/layout.rs:534-547`, but `mir2llvm-tv` never checks `Shape.valid` in 32-bit `Walk::construct`, `Intrinsic::Transmute`, `Statement::Store`, or `Module::initial`, and [`docs/mir2llvm.md` (`L725`)](/docs/mir2llvm.md#what-is-validated-for-wasm32) currently assumes MIR faults at no value on 32 bits.

Implementation steps:

1. **Define one shared 32-bit `repr.valid` unsigned interval rule (used identically by `mir2llvm` and `mir2llvm-tv`):**
   - For a `Type::Named` with `repr.valid = Some((first, last))` and 32-bit layout size `size` bytes (`1..=8`, matching [`rattle-ir/src/layout.rs:534-547`](/rattle-ir/src/layout.rs#L534-L547) and [`mir2llvm-tv/src/layout.rs:526-559`](/mir2llvm-tv/src/layout.rs#L526-L559)):
     - Let `count = 1u128 << (8 * size)` and `past = (u128::from(last) + 1).min(count)`.
     - Interpret the `size` little-endian bytes as an unsigned `i{8*size}` integer `v` and require `u128::from(first) <= v && v < past` using unsigned comparisons (`icmp uge`/`ult`/`ule`/`ne`), so signed negative values such as `-1isize` (`0xffff_ffff`) stay valid while out-of-range values (such as `0`) trap.
     - Skip the check when `first == 0 && past == count`; specialize `first == 1 && past == count` (`NonZero<*>`) to a single `icmp ne i{8*size} v, 0`; for general intervals, combine into one `i1` condition passed to `Code::test` (one branch to `%trap` per guarded value).

2. **Emit `%trap` guards in [`mir2llvm`](/mir2llvm) strictly when `options.is_guarded()` / `Target::Wasm32` (zero 64-bit codegen change):**
   - Expose `Code::test` (`pub(crate) fn test`, [`mir2llvm/src/code.rs:317-337`](/mir2llvm/src/code.rs#L317-L337)) to `body.rs` and `intrinsic.rs`.
   - **`Rvalue::Construct` / `Body::build` ([`mir2llvm/src/body.rs:1029-1044,1175-1228`](/mir2llvm/src/body.rs#L1029-L1044)):** when `self.code.options.is_guarded()` and the constructed `Type::Named` has `repr.valid`, fail closed at translate time on `wasm32` if the `repr.valid` struct has padding holes or non-integer/pointer fields (never read undef `Hole` padding or emit unmodeled `ptrtoaddr`); otherwise compute its `i{8*size}` value and branch to `%trap` via `Code::test` on out-of-range bits before returning.
   - **`Intrinsic::Transmute` ([`mir2llvm/src/intrinsic.rs:434-461`](/mir2llvm/src/intrinsic.rs#L434-L461)):** when `self.code.options.is_guarded()`, walk `to` recursively through structs and fixed-size arrays (`core::num::nonzero::NonZero<T>` wraps an `Inner*` struct that carries `repr.valid`, without `repr.valid` on `NonZero` itself), skipping `MaybeUninit<T>`, and emit `%trap` checks on every reachable `repr.valid` descendant. For multi-variant enums transitively containing `repr.valid` (such as `Option<NonZero<T>>`, where `0` is valid `None` and must not trap), gate field checks on the active variant discriminant/niche or fail closed by name on `wasm32` (keeping `mir2llvm` and `mir2llvm-tv` in lockstep).
   - **`Statement::Store` ([`mir2llvm/src/body.rs:486-491,1381-1416`](/mir2llvm/src/body.rs#L486-L491)):** when `self.code.options.is_guarded()`, emit `%trap` **before** any memory write (`mir2llvm-tv` rejects stores ordered before a trap; see [`mir2llvm-tv/tests/wasm32.rs:664-675`](/mir2llvm-tv/tests/wasm32.rs#L664-L675)) whenever `place.ty` has `repr.valid` or `place.projections` writes into a `repr.valid` ancestor; fail closed at translate time on `wasm32` if a partial field write into a multi-field `repr.valid` struct cannot be checked cleanly before mutating memory.
   - **`Emitter::initial` ([`mir2llvm/src/emit.rs:958-1002`](/mir2llvm/src/emit.rs#L958-L1002)):** on `Target::Wasm32`, after materializing `Constant::Aggregate` bytes into `image`, fail closed at translate time if a `repr.valid` aggregate contains pointers/padding or its narrowed 32-bit bytes violate `[first, past)`.

3. **Mirror and SMT-validate the guards in [`mir2llvm-tv`](/mir2llvm-tv) (`self.m.terms.word() == 32` only):**
   - Wire existing `Shape.valid` ([`mir2llvm-tv/src/layout.rs:49,526-559`](/mir2llvm-tv/src/layout.rs#L526-L559)) using `Walk::traps_unless` ([`mir2llvm-tv/src/lockstep.rs:492-537`](/mir2llvm-tv/src/lockstep.rs#L492-L537)) at the exact four mirrored sites:
     - `Walk::construct` ([`mir2llvm-tv/src/source.rs:492-523`](/mir2llvm-tv/src/source.rs#L492-L523)),
     - `Intrinsic::Transmute` in `Walk::pure_intrinsic` ([`mir2llvm-tv/src/source.rs:1349-1362`](/mir2llvm-tv/src/source.rs#L1349-L1362)),
     - `Statement::Store` ([`mir2llvm-tv/src/lockstep.rs:359-365`](/mir2llvm-tv/src/lockstep.rs#L359-L365), inspecting `place.ty` and `place.projections` via [`mir2llvm-tv/src/source.rs:625-657`](/mir2llvm-tv/src/source.rs#L625-L657) and calling `traps_unless` before `self.writes`),
     - `Module::initial` ([`mir2llvm-tv/src/module.rs:843-888`](/mir2llvm-tv/src/module.rs#L843-L888), refusing out-of-range 32-bit `Constant::Aggregate` bytes at `repr.valid`).
   - **Soundness invariant:** do **not** assume `shape.valid` inside 32-bit `Walk::decode` ([`mir2llvm-tv/src/source.rs:78-107`](/mir2llvm-tv/src/source.rs#L78-L107)), or a missing `Store` or `Construct` trap on loaded values would validate vacuously.

4. **Tests, negative controls, and documentation (strict tier separation):**
   - Add IR tests in [`mir2llvm/tests/web/translate.rs`](/mir2llvm/tests/web/translate.rs) covering `Construct`, `Transmute` (`NonZero<T>` wrapper, nested struct/array, `MaybeUninit` skipped, enum handling), `Store` (direct and field-projected), signed `NonZero<isize>` (`-1` valid, `0` traps), static `Constant::Aggregate` refusal, padded/non-integer `repr.valid` refusal, and unchanged 64-bit IR.
   - Add end-to-end wasm32 trap tests in [`mir2llvm/tests/web.rs`](/mir2llvm/tests/web.rs) exercising 32-bit wrapping `usize` -> zero `NonZero<usize>` across internal `Option<NonZero<usize>>`, in-place `&mut [NonZero<usize>]` / `Vec<NonZero<usize>>` writes, and JS-exposed `Option<OpaqueWithPrivateNonZero>` via `web.rs`/`web.mjs`, confirming valid boundary values preserve bit patterns and invalid values trap instead of turning into `None`.
   - Add positive and negative-control SMT tests in [`mir2llvm-tv/tests/wasm32.rs`](/mir2llvm-tv/tests/wasm32.rs) proving `mir2llvm-tv` rejects missing `Construct`/`Transmute`/`Store` traps, wrong bounds or signed comparison on `isize`, stores ordered before a trap, skipped nested `NonZero` transmute checks, and invalid static `Constant::Aggregate` bytes; verify full `just tv` (including `boundary` and `kuic_connection` on `wasm32`).
   - Update [`docs/mir2llvm.md`](/docs/mir2llvm.md) (`L707-729`) and [`quest/m12/README.md`](/quest/m12/README.md) (`L13`) so the 32-bit claim accurately states that `repr.valid` intervals are trapped and SMT-validated while keeping remaining 32-bit assumptions (`NonNull`, `bool`, memory/index bounds, `kixel-ai/rattle#11`) explicit rather than overclaiming.

5. **Verification (proven vs validated vs tested):**
   - **Proven:** Rattle's 64-bit MIR proofs are unchanged; 32-bit `core`/`alloc`/`std` remain unproved (`kixel-ai/rattle#11`).
   - **SMT-validated:** Pre-`opt` `wasm32` LLVM IR in `mir2llvm-tv` for `repr.valid` guards at `Construct`, `Transmute`, `Store`, and static initializers across covered crates (`just tv`, including `boundary` and `kuic_connection` on `wasm32`).
   - **Tested only:** IR/negative-control tests (`mir2llvm/tests/web/translate.rs`, `mir2llvm-tv/tests/wasm32.rs`), Node/Bun/Chromium wasm32 execution trap tests (`mir2llvm/tests/web.rs`), `opt`/`llc`/`wasm-ld`/`wasm-opt`, and `just ci`.

## Closes

- [mir2llvm: wasm32 constructs repr.valid / NonZero values without 32-bit validity traps](https://github.com/kixel-ai/snek/issues/760)

## Related

- [Fix snek test optional Cargo workspace fields (#750) and 32-bit in-place NonZero UB (#719)](/quest/m9/fix-snek-test-workspace-and-32bit-nonzero-ub.md) - sibling 32-bit `mir2rs` `NonZero` validity guard quest (PR `#764`)
- [Prove 32-bit core/alloc/std in kixel-ai/rattle](https://github.com/kixel-ai/rattle/issues/11) - upstream 32-bit stdlib proof effort

## Hosts

- linux - runs `mir2llvm`, `mir2llvm-tv` (`nix develop .#tv` with Z3 and Bitwuzla), Node/Bun/Chromium `wasm32` tests, and `just ci`
