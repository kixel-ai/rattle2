# [S] Fix mir2rs AVX2 helper encapsulation, x32/NonZero emission, and deep-enum diagnostics

## Goal

Close the `mir2rs` safety-encapsulation, duplicate-emission, and diagnostic bugs surfaced across [PR #927](https://github.com/kixel-ai/snek/pull/927), [PR #966](https://github.com/kixel-ai/snek/pull/966), and [PR #983](https://github.com/kixel-ai/snek/pull/983):

1. **Close the `avx2::entry` encapsulation leak ([`mir2rs/src/fold.rs:42-56, 127-135`](/mir2rs/src/fold.rs#L42-L56)):** drop `pub use super::*;` from `pub mod entry`, keep `SET: simd::Avx2` and feature-less `#[inline(always)]` AVX2 helpers private (`pub(self)`), and explicitly re-export only non-split entry functions so no internal code can call a feature-less AVX2 helper outside `#[target_feature(enable = "avx2,fma")]`.
2. **Fix `x32` `two_sets!()` mismatch ([`mir2rs/src/fold.rs:18`](/mir2rs/src/fold.rs#L18)):** gate `two_sets!()` on `target_pointer_width = "64"` so `x32` (`target_arch = "x86_64"` + `target_pointer_width = "32"`) cannot collide `NARROW` aliases with unconditional `mod avx2`.
3. **Eliminate orphaned and duplicate `check_non_zero_*` helpers ([`mir2rs/src/emit.rs:148-161, 950-1007`](/mir2rs/src/emit.rs#L148-L161)):** stop emitting `check_non_zero_*` helpers for discarded duplicate functions and key `self.non_zero_checks` by `self.sharing.ty(id)`.
4. **Fix `#983` deep-enum diagnostics & `ExportSchema::lending` ([`mir2rs/src/boundary.rs:384-393`](/mir2rs/src/boundary.rs#L384-L393), [`mir2rs/src/view.rs:112-122`](/mir2rs/src/view.rs#L112-L122), [`rattle-lower/src/safe.rs:233`](/rattle-lower/src/safe.rs#L233)):** check `*is_mut` and `allow_view` before emitting `"a deep borrowed view of enum"` (fixing misleading errors on `&mut Enum` and `&self`), deduplicate the deep-enum check between `boundary.rs` and `view.rs`, and recurse `ExportSchema::lending` into `Surface::Reference { is_mut: false, .. }`.

Non-goals: changing wasm32 `+simd128` probing (split into [`fix-mir2rs-wasm32-simd128-probe-parity.md`](/quest/m9/fix-mir2rs-wasm32-simd128-probe-parity.md)) or `rattle/mirtext` type queuing (split into [`fix-mirtext-unread-stdlib-type-queuing.md`](/quest/m9/fix-mirtext-unread-stdlib-type-queuing.md)).

## Plan

Decided 2027-01-02 (Orchestrator, `/quest-plan` PR audit + `--role advice`):
- ✅ Keep `mir2rs` `fold`/`emit`/`boundary` fixes in one focused `[S]` `m9` quest sequenced after [`fix-rattle-lower-model-only-and-32bit-soundness.md`](/quest/m9/fix-rattle-lower-model-only-and-32bit-soundness.md) (`#923`) and coordinated with `#982`, split cleanly from wasm32 probing and `mirtext` (rejected: combining `mir2rs`, `mir2rs-rt`, `mir2llvm`, and `rattle/mirtext` into one grab-bag quest).

Implementation steps:

1. **Harden `mir2rs/src/fold.rs` and `mir2rs/src/emit.rs`:**
   - Remove `pub use super::*;` from `ENTRY`, emit non-entry helpers in `mod avx2` without `pub`, and explicitly emit `pub use super::<entry>;` for non-split entries alongside `pub unsafe fn` wrappers for split entries.
   - Add `target_pointer_width = "64"` to `two_sets!()`.
   - Defer `check_non_zero_*` emission until after duplicate-function filtering (or check duplicates without mutating `self.definitions`) and key `self.non_zero_checks` by shared storage type `self.sharing.ty(id)`.
2. **Fix deep-enum & lending checks (`mir2rs/src/{boundary,view}.rs`, `rattle-lower/src/safe.rs`):**
   - Extract one shared helper for deep-enum refusal checks, ensuring `&mut Enum` and `&self` (`!allow_view`) report the conversion/allocation reason instead of `"a deep borrowed view of enum"`.
   - Recurse `ExportSchema::lending` through `Surface::Reference { is_mut: false, .. }` (`safe.rs:233`).
3. **Tests & verification (proven vs tested):**
   - **Proven (64-bit Rattle MIR) / SMT-validated (`mir2llvm-tv`):** unchanged.
   - **Tested only:** add unit/refusal tests in `mir2rs/tests/{sets,refuse}.rs` confirming `avx2::entry` does not re-export `SET` or non-entry helpers, `&mut Enum` / `&self` deep-enum diagnostics are accurate, and duplicate `check_non_zero_*` functions are not emitted; run `cargo test -p rattle-lower -p mir2rs`, `just fix`, and `nix develop --command just ci`.

## Required

- [Fix rattle-lower model-only roots and narrow-target layout soundness](/quest/m9/fix-rattle-lower-model-only-and-32bit-soundness.md) - [PR #923](https://github.com/kixel-ai/snek/pull/923) also edits `mir2rs/src/boundary.rs` and `rattle-lower/src/safe.rs`

## Related

- [Translate opaque PartialEq/Eq in mir2rs via rpkg v4](/quest/m23/mir2rs-opaque-partial-eq.md) - [PR #982](https://github.com/kixel-ai/snek/pull/982) also edits `mir2rs/src/boundary.rs`
- [PR #927](https://github.com/kixel-ai/snek/pull/927) - introduced split `avx2::entry` forwarding
- [PR #966](https://github.com/kixel-ai/snek/pull/966) - introduced `rattle-lower::mono::share::Sharing`
- [PR #983](https://github.com/kixel-ai/snek/pull/983) - introduced owned `&self` lending and deep-enum diagnostics

## Hosts

- linux - runs `cargo test -p rattle-lower -p mir2rs`, `mir2rs/tests/sets.rs` (x86-64 AVX2), and `just ci`
- x86_64
