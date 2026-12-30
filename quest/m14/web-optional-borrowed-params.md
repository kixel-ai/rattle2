# [S] Accept optional borrowed handle parameters in snek js

## Goal

Accept `Option<&T>` and `Option<&mut T>` for non-plain, non-borrowed handle types (`T | null`) as direct nullable-pointer parameters in `snek js` across [`mir2llvm/src/web.rs`](/mir2llvm/src/web.rs), [`mir2llvm/src/web/typescript.rs`](/mir2llvm/src/web/typescript.rs), [`snek-ts/src/lib.rs`](/snek-ts/src/lib.rs), [`mir2llvm/web.mjs`](/mir2llvm/web.mjs), and [`mir2llvm-tv`](/mir2llvm-tv/src/module/boundary.rs) (`web_contract`), passing `0` for `null` with zero per-call Wasm allocation and enforcing the exact same handle validity, shared/unique loan, arena, disposal, and borrowed-result rules as `&T` / `&mut T`.

Non-goals: accepting `Option<&T>` / `Option<&mut T>` for JS-plain values (`u32`, `bool`, `f64`, `()`, `[T; N]`), nested `Option<Option<&T>>`, borrowed referents (`Option<&Borrowed<'a>>`), or `Option<&[T]>`/`Option<&str>`; accepting returned references (`Option<&T>` results); changing `snek-ffi` native Node signatures; or claiming Rattle MIR proofs over `mir2llvm`, LLVM, Binaryen, or `web.mjs`.

## Plan

Decided 2026-12-30 (maintainer, `/quest-import` for [`#765`](https://github.com/kixel-ai/snek/issues/765)):
- ✅ Plan `quest/m14/web-optional-borrowed-params.md` (`[S]`) accepting both `Option<&T>` and `Option<&mut T>` for non-plain handles as direct nullable pointers (`T | null`, `0` for `null`, zero per-call Wasm alloc) with `mir2llvm-tv` `web_contract` validation (rejected: `Option<&T>` only; skipping and keeping split `delta_total_of`/`delta_total_of_all` downstream functions).

Verified baseline on `main`:
- [`mir2llvm/src/web.rs:248-269`](/mir2llvm/src/web.rs#L248-L269) (`check_parameter`) rejects `Surface::Option(Surface::Reference { .. })` via the `_` arm because [`Surface::has_reference`](/rattle-ir/src/surface.rs#L179-L182) returns `true`, pinned by negative test `("owned::joined", "no web binding for Option<&Journal>")` in [`mir2llvm/tests/web/translate.rs:496`](/mir2llvm/tests/web/translate.rs#L496) against [`rattle/boundary/src/owned.rt:66-73`](/rattle/boundary/src/owned.rt#L66-L73).
- [`rattle-ir/src/surface.rs:131-143,302-335`](/rattle-ir/src/surface.rs#L302-L335) already parses `Option<&T>` and `Option<&mut T>` for handle-backed targets (`Surface::Named`, `Surface::Vec`, `Surface::String`) while rejecting `Option<&number>` / `Option<&[T; N]>` via `only_rust`, and [`rattle-lower/src/export.rs:536-538`](/rattle-lower/src/export.rs#L536-L538) describes `Option<&T>` as a 2-variant `Structure::Enum([None, Some(Reference(T))])`.
- On `wasm32`, MIR `core::option::Option<non_null>` has a 4-byte single-pointer niche (`size == 4`, `align == 4`, `tag == (0, 4)`, `None` tag `0`, `Some` untagged at offset `0`), and [`mir2llvm/src/form.rs:84-96`](/mir2llvm/src/form.rs#L84-L96) lowers it to `form.words == Some([(0, "ptr")])`, so `form.registers() == Some(["ptr"])`. Without explicit handling, [`mir2llvm/src/web.rs:446-464`](/mir2llvm/src/web.rs#L446-L464) (`shell`) falls into its indirect `else` branch and loads from `%a{index}` instead of forwarding `ptr %a{index}` directly.
- [`mir2llvm-tv/src/module/boundary.rs:98-134`](/mir2llvm-tv/src/module/boundary.rs#L98-L134) (`check_web`) passes only `lent: &[bool]` to [`mir2llvm-tv/src/module/boundary/abi.rs:129-158`](/mir2llvm-tv/src/module/boundary/abi.rs#L129-L158) (`web_contract`).
- [`mir2llvm/src/web/package.rs:15`](/mir2llvm/src/web/package.rs#L15) and [`mir2llvm/web.mjs:10`](/mir2llvm/web.mjs#L10) pin `WEB_ABI_VERSION = 1` and verify `snek.index` custom-section identity before instantiating the module.

Implementation steps:

1. **Fail-closed surface validation and parameter metadata ([`mir2llvm/src/web.rs`](/mir2llvm/src/web.rs)):**
   - In `check_parameter` ([`mir2llvm/src/web.rs:248-269`](/mir2llvm/src/web.rs#L248-L269)), accept `Surface::Option(inner)` **strictly** when `inner` is `Surface::Reference { target, .. }` with `!is_borrowed(target) && !is_plain(target)` and `matches!(**target, Surface::Named { .. } | Surface::Vec(_) | Surface::String)`. Fail closed on `Option<&u32>`, `Option<&mut u32>`, `Option<&bool>`, `Option<&f64>`, `Option<&()>`, `Option<&[T; N]>`, `Option<Option<&T>>`, `Option<&Borrowed<'a>>`, `Option<&[T]>`, and `Option<&str>`.
   - Keep `check_export` ([`mir2llvm/src/web.rs:293-312`](/mir2llvm/src/web.rs#L293-L312))'s number-borrow guard airtight so no borrowed result can borrow a temporary number buffer.
   - Add an explicit `optional: bool` (or equivalent serialized flag) on `Parameter` ([`mir2llvm/src/web.rs:88-95`](/mir2llvm/src/web.rs#L88-L95)). In `Describer::function` ([`mir2llvm/src/web.rs:566-594`](/mir2llvm/src/web.rs#L566-L594)), when `written` is an accepted `Option<&T>` / `Option<&mut T>`, unwrap the inner `Structure::Reference` `ExportedTypeId` from the `Some` variant (failing closed if the `ExportedType` structure differs) rather than registering a bogus constructible `Option<&T>` `Is::Enum` handle in `Description.types`, and set `is_changed = *is_mut` and `optional = true`.
   - In `shell()` ([`mir2llvm/src/web.rs:426-492`](/mir2llvm/src/web.rs#L426-L492)), when `described.optional` is `true`, fail closed unless the MIR parameter has the exact wasm32 single-pointer niche (`layout.size == 4`, `layout.align == 4`, `layout.tag == (0, 4)`, `layout.tags == [Some(0), None]`, `layout.untagged == Some(1)`, `layout.offsets == [[], [0]]`, `form.registers() == Some(["ptr"])`), then emit `ptr %a{index}` in `own` and forward `ptr %a{index}` directly into `arguments` (zero load, zero per-call Wasm allocation).

2. **Translation validation in [`mir2llvm-tv`](/mir2llvm-tv/src/module/boundary.rs) (`web_contract` and `subject/description.rs`):**
   - Replace `lent: &[bool]` in [`mir2llvm-tv/src/module/boundary.rs:98-134`](/mir2llvm-tv/src/module/boundary.rs#L98-L134) and [`mir2llvm-tv/src/module/boundary/abi.rs:129-158`](/mir2llvm-tv/src/module/boundary/abi.rs#L129-L158) with an explicit per-parameter passing kind covering plain/indirect, lent slice `(ptr, i32)`, and direct nullable pointer `Option<&T>` / `Option<&mut T>`.
   - In `web_contract`, verify the same MIR `Option<non_null>` single-pointer niche layout (failing closed on any other layout) and give `outer.parts = Some(vec![Part::new(0, Ty::Pointer)])` matching `inner.parts`, validating that the emitted `web <path>` shell forwards `%a{index}` directly to the `fastcc` callee without allocating or dereferencing.
   - Update [`mir2llvm-tv/src/subject/description.rs:77-107`](/mir2llvm-tv/src/subject/description.rs#L77-L107) to unwrap `Surface::Option(Surface::Reference { is_mut, .. })` when deriving expected `lent`, `is_changed`, `optional`, and the inner `Structure::Reference` `ExportedTypeId` matched against `param.of`, failing closed if `param.optional` disagrees with the surface type.
   - Add positive and negative `mir2llvm-tv` tests (including negative controls in [`mir2llvm-tv/src/subject/controls.rs`](/mir2llvm-tv/src/subject/controls.rs)) covering direct nullable-pointer shells (mutating the shell to load from `%a{index}` or pass a wrong register type, and flipping `param.optional` or `param.is_changed` in `Description`).

3. **TypeScript declarations and web runtime ([`snek-ts/src/lib.rs`](/snek-ts/src/lib.rs), [`mir2llvm/src/web/typescript.rs`](/mir2llvm/src/web/typescript.rs), [`mir2llvm/src/web/package.rs`](/mir2llvm/src/web/package.rs), [`mir2llvm/web.mjs`](/mir2llvm/web.mjs)):**
   - Add `Parameter::Nullable(usize)` in [`snek-ts/src/lib.rs:24-27,569-581`](/snek-ts/src/lib.rs#L24-L27) emitting `arg{at}: {ty} | null`, keeping [`snek-ffi/src/native.rs:656-658`](/snek-ffi/src/native.rs#L656-L658) unchanged for native Node bindings.
   - Map `optional: true` parameters in [`mir2llvm/src/web/typescript.rs:85-135`](/mir2llvm/src/web/typescript.rs#L85-L135) to `ts::Parameter::Nullable(description.memories[*memory].of)` and keep the referent type declared via `within`.
   - Bump `WEB_ABI_VERSION` (`1 -> 2`) in both [`mir2llvm/src/web/package.rs:15`](/mir2llvm/src/web/package.rs#L15) and [`mir2llvm/web.mjs:10`](/mir2llvm/web.mjs#L10) so `snek.index` verification rejects mismatched `index.json` / `web.mjs` pairs fail-closed.
   - Update [`mir2llvm/web.mjs:48-52,580-638`](/mir2llvm/web.mjs#L580-L638): ensure `fn.isDirect` is `false` when any parameter has `optional`, and in `call`:
     - Pass `0` directly when `args[i] === null` (zero allocation, no loan recorded).
     - Reject `undefined` and any non-handle value fail-closed (`TypeError`).
     - For a non-null handle, assert `!isPlain(types[target])` and pass `input.use(target, args[i], is_changed ? "unique" : "shared").at` so handle validity, type match, arena match, read-only rejection, overlapping `&mut` borrow conflict, and `item.loan` attachment to any borrowed result behave identically to `&T` / `&mut T`.

4. **Tests and verification (proven vs SMT-validated vs tested):**
   - **Proven:** Existing 64-bit Rattle MIR proofs are unchanged; if any fixture in `rattle/boundary` is expanded to add `Option<&mut T>` or borrowed-result coverage, prove and upload it via `just mir --upload boundary` and check every translated function against Rattle's interpreter (`calls` / `interpreted`).
   - **SMT-validated:** Pre-`opt` wasm32 LLVM IR and `Description` metadata of direct nullable-pointer shells via `mir2llvm-tv` (`just tv --fast` / `just tv-unit`) with positive and negative controls.
   - **Tested only:**
     - Update [`mir2llvm/tests/web/translate.rs:496`](/mir2llvm/tests/web/translate.rs#L496) so `owned::joined` translates cleanly (and keep/add negative refusal tests for `Option<&u32>`, `Option<&mut u32>`, `Option<&bool>`, `Option<&[u8; 4]>`, `Option<Option<&Journal>>`, `Option<&Reader<'_>>`, and `Option<&[u8]>`).
     - Update the replay harness ([`mir2llvm/tests/shared.mjs:51-77`](/mir2llvm/tests/shared.mjs#L51-L77) `Web.argument`/`Web.take` and [`mir2llvm/tests/replay.mjs:257-302`](/mir2llvm/tests/replay.mjs#L257-L302) `argument` and `is_changed` `after` readback) to pass `null` / `0` when `optional && json === null` (skipping `after` readback for `null` `Option<&mut T>`), and include `owned::joined` ([`rattle/boundary/mir/calls.txt:26-28`](/rattle/boundary/mir/calls.txt#L26-L28)) in a replayed web export set so Rattle interpreter parity covers nullable parameters.
     - Add `snek-ts` unit test asserting `argN: <Brand> | null` declaration emission.
     - Add web runtime tests in [`mir2llvm/tests/web.rs`](/mir2llvm/tests/web.rs) / [`mir2llvm/tests/web/binding.mjs`](/mir2llvm/tests/web/binding.mjs) exercising both `Option<&T>` and `Option<&mut T>`: `null` (verifying zero net Wasm allocations), `Some(handle)`, `undefined` rejection, disposed/moved/wrong-type handle rejection, cross-arena handle rejection, overlapping `&mut` borrow conflict (same handle passed twice or alongside `&T`), and a returned borrow inheriting the non-null input's loan (revoked on subsequent mutation/disposal), plus `just ci`.

## Closes

- [snek js: accept `Option<&Opaque>` parameters, as snek rs emit does](https://github.com/kixel-ai/snek/issues/765)

## Related

- [Fail closed on snek release bump policy ceilings, archive attestation, and Rattle/FFI semver coverage](/quest/m20/fail-closed-release-policy-and-semver-coverage.md) - open PR `#781` updates release coverage checks
