# [M] Export Option refs, const-len array refs, disjoint mut-Vec borrows, and remaining borrowed struct/slice shapes in mir2rs

## Goal

Close the **remaining** `mir2rs` safe-export refusals on `main` behind [#731](https://github.com/kixel-ai/snek/issues/731), [#732](https://github.com/kixel-ai/snek/issues/732), and [#733](https://github.com/kixel-ai/snek/issues/733) (filed by `moq-dev/kodecs` against `snek-v0.2.0`, where several cases already landed on `main`) so `kodecs-rtmp`, `kodecs-srt`, and `kodecs-h265` get clean zero-copy Rust exports without workarounds:

1. **`&Option<T>` parameters (`#732`):** accept `&Option<T>` where `T` is a transparent/value struct (currently refused in [`rattle-ir/src/surface.rs:300-315`](/rattle-ir/src/surface.rs#L300-L315) with `"no rule for what its reference leads to"`).
2. **Disjoint `&mut Vec<T>` alongside a borrowed result (`#731`):** refine [`mir2rs/src/boundary.rs:198-199`](/mir2rs/src/boundary.rs#L198-L199) (`if !before.is_empty() && self.unit.may_borrow(&result)`) — while **keeping the blanket named-lifetime refusal on `lent` arguments at [`mir2rs/src/boundary.rs:265-270`](/mir2rs/src/boundary.rs#L265-L270) intact** — so signatures like `receive<'a>(&mut self, data: &'a [u8], out: &mut Vec<u8>) -> Result<Event<'a>, Fault>` are accepted when the `lent` bridge is a non-receiver parameter with an elided outer lifetime and every lifetime in the result is explicitly named (bound to non-`lent` parameters/receiver), while still refusing any signature where a stack-local `lent` bridge could escape into the result, receiver, another parameter, or `'static`.
3. **Named-constant array lengths in `&[T; CONST]` (`#731`):** resolve named constant lengths (e.g. `&[u8; KEY]`, currently refused in [`mir2rs/tests/refuse.rs:1583`](/mir2rs/tests/refuse.rs#L1583) with `"no rule for the length \`KEY\`"`) from MIR's concrete `Type::Array(elem, len)` instead of requiring an integer literal token in the written signature.
4. **Remaining `#733` `kodecs-h265` struct/slice refusals:** audit `kodecs-h265`'s exact `&Sps`/`&Pps`/`&SliceHeader` and `&[CodingUnit]`/`&[Coefficient]` signatures against `main`: close any remaining refusal where a `Value` struct holds nested non-exact `Vec` fields (only via zero-copy or explicit views consistent with `AGENTS.md` — never silent O(N) deep clones!) or where a `Copy` value struct fails `check_element` ([`rattle-lower/src/safe.rs:1061`](/rattle-lower/src/safe.rs#L1061)) alongside [`mir2rs-borrowed-value-views.md`](/quest/m9/mir2rs-borrowed-value-views.md).

Non-goals: loosening [`mir2rs/src/boundary.rs:265-270`](/mir2rs/src/boundary.rs#L265-L270)'s named-lifetime refusal on `lent` arguments (callers write an elided `&T` whenever the lifetime is unshared, and keeping named lifetimes refused prevents stack-local bridges escaping through `self`, another parameter, or `'static`), duplicating lowering paths that already work on `main` (literal `&[T; N]`, elided shallow `&T` with `Vec<exact>`/`String`, and `&[T]` of `exact` `Copy` structs), introducing hidden O(N) element clones on `&T` parameters, or relying on unspecified `core::option::Option<T>` layouts via pointer casts.

## Plan

Decided 2026-12-30 (maintainer, `/quest-plan` 24h PR audit):
- ✅ Group the remaining `mir2rs` safe-surface export refusals from `#731`, `#732`, and `#733` into one `[M]` quest over `rattle-ir/src/surface.rs`, `rattle-lower/src/safe.rs`, and `mir2rs/src/{boundary,surface}.rs` (rejected: leaving these downstream blockers untriaged).

Verified baseline on `main` (do **not** rebuild what already works since `snek-v0.2.0`):
- **Already supported on `main`:**
  - Literal `&[T; N]` / `&mut [T; N]` parameters with zero copy ([`docs/mir2rs.md`](/docs/mir2rs.md#what-safe-rust-can-call), [`rattle/boundary/src/direct.rt:7`](/rattle/boundary/src/direct.rt#L7) `checksum(&[u8; 16])`, [`mir2rs/tests/refuse.rs:1576`](/mir2rs/tests/refuse.rs#L1576)).
  - Elided `&T` parameters for `Value` structs with shallow `String` / `Vec<exact>` fields via `lent()` / `incoming_shared()` ([`mir2rs/tests/refuse.rs:965`](/mir2rs/tests/refuse.rs#L965) `references_to_structs_that_rust_lays_out_itself`).
  - Returning `&[T]` of `exact` `Copy` structs with zero copy ([`rattle/boundary/src/crossing.rt:48`](/rattle/boundary/src/crossing.rt#L48) `after(&[Acked], usize) -> &[Acked]`).
- **Exact refusals still present on `main`:**
  - `&Option<T>` → `"no rule for what its reference leads to"` ([`rattle-ir/src/surface.rs:300-315`](/rattle-ir/src/surface.rs#L300-L315)).
  - `&mut Vec<T>` + any borrowing return → `"its result could keep a value that MIR only has for the call"` ([`mir2rs/src/boundary.rs:198-199`](/mir2rs/src/boundary.rs#L198-L199)).
  - `&[T; CONST]` with a named const length → `"no rule for the length \`KEY\`"` ([`mir2rs/tests/refuse.rs:1583`](/mir2rs/tests/refuse.rs#L1583)).
  - `&T` with nested `Vec<NonExact>` fields (e.g. `Vec<String>`) → `"each call would convert every element of a \`Vec\` in \`&T\`"` ([`mir2rs/src/boundary.rs:274`](/mir2rs/src/boundary.rs#L274)), and `&[T]` for non-`exact` `Copy` value structs → `"a reference to elements of \`T\` would need a copy"` ([`rattle-lower/src/safe.rs:1061`](/rattle-lower/src/safe.rs#L1061)).
- **Soundness guard that MUST stay intact:** [`mir2rs/src/boundary.rs:265-270`](/mir2rs/src/boundary.rs#L265-L270) refuses any named lifetime (including `'a` or `'static`) on a `lent` argument so a stack-local bridge can never escape through the receiver (`impl<'a> Holder<'a> { fn keep(&mut self, x: &'a T) }`), another parameter (`fn keep<'a>(out: &mut Holder<'a>, x: &'a T)`), or `'static`.

Implementation steps:

1. **`&Option<T>` parameters (`#732`):**
   - Permit `Surface::Option(inner)` behind a shared `Surface::Reference` in [`rattle-ir/src/surface.rs:300-315`](/rattle-ir/src/surface.rs#L300-L315) (keeping `&mut Option<T>` refused unless explicitly handled) and lower it through `lent()` / `incoming_shared()` in [`mir2rs/src/boundary.rs`](/mir2rs/src/boundary.rs) and [`mir2rs/src/surface.rs`](/mir2rs/src/surface.rs) when `inner` is shallow and free of non-`Copy` opaque handles (building a stack `mir::Option<mir::T>` for the call without copying any `Vec` backing store).
2. **Sound disjoint-lifetime check for `&mut Vec<T>` alongside a borrowed result (`#731`):**
   - **Keep [`mir2rs/src/boundary.rs:265-270`](/mir2rs/src/boundary.rs#L265-L270) completely intact** so no `lent` argument may ever carry a named lifetime (`'a` or `'static`).
   - Narrow [`mir2rs/src/boundary.rs:198-199`](/mir2rs/src/boundary.rs#L198-L199) so a borrowing return is permitted alongside `lent` arguments **only when all of the following hold**:
     - No `lent` argument is the receiver (`self`).
     - Every `lent` argument has an elided outer reference lifetime (`None` or `Some("'_")`, already enforced by `boundary.rs:265-270`), so Rust's lifetime rules make it a fresh anonymous lifetime unshared with the receiver, any other parameter, or `'static`.
     - The return type contains **no** elided/anonymous lifetimes (treating elided lifetimes of named types such as `Event` conservatively as anonymous, matching `may_borrow`), and every explicit lifetime in the return type is bound solely to non-`lent` parameters or a non-`lent` receiver.
   - Add fail-closed negative refusal tests in [`mir2rs/tests/refuse.rs`](/mir2rs/tests/refuse.rs) proving all of these remain rejected: `impl<'a> Holder<'a> { pub fn keep(&mut self, x: &'a T) }`, `fn keep<'a>(out: &mut Holder<'a>, x: &'a T)`, `&'static T`, `&'static mut Vec<u8>`, `fn bad<'a>(out: &'a mut Vec<u8>) -> &'a [u8]`, `fn bad_elided(out: &mut Vec<u8>) -> &[u8]`, and a `lent` `&self` method returning a borrow.
3. **Named-constant array lengths `&[T; CONST]` (`#731`):**
   - Where the written signature names a constant length identifier (e.g. `[u8; KEY]`), resolve the concrete length from MIR's `Type::Array(_, len)` during surface/MIR matching (verifying the constant matches MIR's array length and emitting the concrete `[T; N]` in Rust, refusing non-array MIR mismatches fail-closed).
4. **Verify `#733` (`kodecs-h265` `&Sps`/`&Pps`/`&SliceHeader` and `&[CodingUnit]`/`&[Coefficient]`) against `main`:**
   - Check the exact field graphs of `Sps`, `Pps`, `SliceHeader`, `CodingUnit`, and `Coefficient` in `moq-dev/kodecs#870` against `main` + [`mir2rs-borrowed-value-views.md`](/quest/m9/mir2rs-borrowed-value-views.md).
   - Add regression tests confirming literal `&[u8; 32]`, shallow `&StructWithVec`, and `&[ExactCopyStruct]` pass (so `#731`/`#733` are verified end-to-end on `main`), and if `kodecs-h265`'s `Copy` structs or `Value`-with-`Vec` structs hit a remaining non-`exact` layout refusal (such as `#[repr(C)]` enum fields or nested `Vec` of `exact` structs), close that exact refusal cleanly without hidden O(N) element conversions.
   - Update [`docs/mir2rs.md`](/docs/mir2rs.md) and `snek-semver` if any new exported signature shape needs tracking.
5. **Verification (proven vs tested):**
   - **Proven:** unchanged 64-bit Rattle MIR proofs.
   - **Tested only:** round-trip and negative refusal tests in `mir2rs/tests/` (covering `&Option<TransparentStruct>`, `receive<'a>(&mut self, &'a [u8], &mut Vec<u8>) -> Result<Event<'a>, Fault>`, `&[u8; KEY]`, all seven lifetime-escape refusal cases above, plus `#731`/`#733` regression coverage), differential agreement against Rattle's interpreter, ASan, 32-bit targets (`wasm32`, `armv7`), **Miri** (`i686` + `s390x`), and `just ci`.

## Closes

- [mir2rs: export &[T; N] parameters, and &mut Vec next to a result that borrows another argument](https://github.com/kixel-ai/snek/issues/731)
- [mir2rs: accept `&Option<T>` parameters where T is a transparent struct](https://github.com/kixel-ai/snek/issues/732)
- [mir2rs: export functions that borrow structs with a Vec, and slices of structs](https://github.com/kixel-ai/snek/issues/733)

## Related

- [Layout-match mir2rs enums and emit TRef<'a> views for Value structs](/quest/m9/mir2rs-borrowed-value-views.md) - complementary borrowed-return views and expanded `exact` layout matching for `Value` structs
