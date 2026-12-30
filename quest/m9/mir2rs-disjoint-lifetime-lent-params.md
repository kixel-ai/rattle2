# [S] Allow mir2rs lent parameters alongside disjoint-lifetime borrowed results

## Goal

Allow [`mir2rs`](/mir2rs) exports to combine call-scoped lent parameters (`&mut Vec<T>`, `&mut String`, lent `&T`/`&mut T`) with borrowed return types (such as `pub fn receive<'a>(&mut self, data: &'a [u8], out: &mut Vec<u8>) -> Result<Event<'a>, Fault>`) whenever the raw [`interface::Signature`](/rattle-ir/src/interface.rs)'s resolved lifetimes prove the result cannot borrow from any lent parameter, failing closed on matching, missing, unknown, or unresolved (`'?`) lifetimes.

Non-goals: `&[T; N]` reference parameters (`#731` Part 1, already landed on `main` in commit `97052c7cf` and slated to ship in `snek-v0.3.0`); allowing named or `'static` lifetimes on lent parameters (keeping [`mir2rs/src/boundary.rs:265-270`](/mir2rs/src/boundary.rs#L265-L270)'s refusal); relaxing callback borrow rejection in [`rattle-lower/src/safe.rs:307-309`](/rattle-lower/src/safe.rs#L307-L309); building custom MIR escape analysis; or extending Rattle's 64-bit MIR proof beyond the MIR boundary.

## Plan

Triage (2026-12-29, `/quest-import` for [`#731`](https://github.com/kixel-ai/snek/issues/731)):
- Solve `#731` Part 2 using Rattle's already-resolved [`interface::Signature`](/rattle-ir/src/interface.rs) lifetimes (`#731` Part 1 `&[T; N]` already landed on `main` in `97052c7cf`) (alternatives: inspecting `Surface` lifetimes loses elided lifetime identities `'_0`/`'_1`; building custom MIR escape analysis duplicates Rattle's proven borrow checker).

Verified baseline on `main`:
- `#731` Part 1 (`&[T; N]` parameters) already landed on `main` in `97052c7cf` ([`rattle-ir/src/surface.rs:301-323`](/rattle-ir/src/surface.rs#L301-L323), [`rattle-lower/src/safe.rs:1042-1049`](/rattle-lower/src/safe.rs#L1042-L1049), [`mir2rs/src/surface.rs:248-267`](/mir2rs/src/surface.rs#L248-L267), [`mir2rs/tests/refuse.rs:1556-1622`](/mir2rs/tests/refuse.rs#L1556-L1622)) and will ship in `snek-v0.3.0`.
- `#731` Part 2 (`pub fn receive<'a>(&mut self, data: &'a [u8], out: &mut Vec<u8>) -> Result<Event<'a>, Fault>`) is blocked by the blanket `!before.is_empty() && self.unit.may_borrow(&result)` check at [`mir2rs/src/boundary.rs:198-200`](/mir2rs/src/boundary.rs#L198-L200).
- Raw [`interface::Signature`](/rattle-ir/src/interface.rs#L28-L64) (emitted by [`rattle/mirtext/src/tree.rt:180-192`](/rattle/mirtext/src/tree.rt#L180-L192), checked by [`Signature::check_elided`](/rattle-ir/src/interface.rs#L311-L364) and [`Type::lifetimes`](/rattle-ir/src/interface.rs#L415-L425)) already preserves resolved `'static`, named `'a`, and unique elided `'_0`/`'_1` identities, and already refuses all lifetime outlives bounds (`'b: 'a`) and `where` clauses ([`rattle/mirtext/src/interface.rt:166-190`](/rattle/mirtext/src/interface.rt#L166-L190), [`rattle-ir/src/written.rs:118-148`](/rattle-ir/src/written.rs#L118-L148)). Because exported signatures cannot declare outlives bounds, distinct resolved lifetime names in `interface::Signature` cannot alias or outlive one another under Rattle's borrow checker.

Implementation steps:

1. **Collect outer reference lifetimes of lent parameters from raw `interface::Signature` in [`mir2rs/src/boundary.rs:155-205`](/mir2rs/src/boundary.rs#L155-L205):**
   - Whenever `self.lent(...)` returns `Ok(Some(it))` for either `signature.receiver` or `signature.parameters[index]`, inspect the matching raw `interface::Type` (`signature.receiver.as_ref()` or `&signature.parameters[index].ty`).
   - Extract the outer `Type::Reference { lifetime, .. }`: if the raw type is not `Type::Reference` or `lifetime` is unresolved (`"'?"` or `"'^..."`), fail closed (mark as potentially overlapping any borrowed result). Otherwise record `lifetime` in the set of call-scoped `lent_lifetimes`.
   - Keep [`mir2rs/src/boundary.rs:265-270`](/mir2rs/src/boundary.rs#L265-L270)'s existing refusal of named/`'static` lifetimes on lent parameters intact, and keep [`rattle-lower/src/safe.rs:307-309`](/rattle-lower/src/safe.rs#L307-L309)'s callback borrow refusal intact.

2. **Replace the blanket check at [`mir2rs/src/boundary.rs:198-200`](/mir2rs/src/boundary.rs#L198-L200) with a fail-closed lifetime-intersection walk over `signature.result`:**
   - When `!before.is_empty()` and `self.unit.may_borrow(&result)`, recursively walk `signature.result` and fail closed (returning `"its result could keep a value that MIR only has for the call"`) if any of the following holds:
     - Any lent parameter lacked a known outer reference lifetime.
     - Any `Type::Reference { lifetime, .. }` or `Type::Named { lifetimes, .. }` carries `"'?"`, `"'^..."`, or a lifetime in `lent_lifetimes`.
     - Any stdlib borrowing `Type::Named` (`SLICE`, `MUT_SLICE`, `STR`) does not carry exactly one lifetime, or any non-borrowing stdlib container (`VEC`, `STRING`, `OPTION`, `RESULT`, `NON_ZERO`, `RANGE`, `GLOBAL`) carries unexpected lifetimes.
     - Any user-defined `Type::Named { path, lifetimes, .. }` is absent from `self.interface.types`, has `!shape.generics.is_empty()`, or omits lifetimes (`lifetimes.len() != shape.lifetimes.len()`, preserving fail-closed behavior for omitted-lifetime fixtures like [`mir2rs/tests/refuse.rs:1182-1205`](/mir2rs/tests/refuse.rs#L1182-L1205)).
     - The walk encounters an unexpected raw variant (`Type::Other`, `Type::Dyn`, `Type::Pointer`, `Type::Parameter`, `Type::MaybeUninit`, `Type::Never`).
   - Otherwise, every lifetime reachable in `signature.result` is completely known and disjoint from every lent parameter's outer lifetime; allow the export while keeping the existing `{before}let result = {call}; {after}{outgoing}` call sequence so call-scoped lent temporaries are written back/dropped before returning the caller-borrowed result.

3. **Verification (proven vs tested):**
   - **Proven:** Rattle's 64-bit MIR proofs are unchanged.
   - **Tested only:**
     - Update [`mir2rs/tests/refuse.rs:1649-1655`](/mir2rs/tests/refuse.rs#L1649-L1655) (`a_borrowed_number_cannot_escape`), moving `fn f<'a>(x: &'a u8, y: &E) -> &'a u8` from expected refusal to a positive export test.
     - Keep/add negative refusal tests in [`mir2rs/tests/refuse.rs`](/mir2rs/tests/refuse.rs) for: shared elided lifetime (`fn f(y: &E) -> &u8`), lent receiver tied to an elided return (`impl E { fn f(&self, out: &mut Vec<u8>) -> &u8 }`), shared named lifetime on a lent parameter (`fn f<'a>(x: &'a u8, y: &'a E) -> &'a u8`, still refused with `"could be kept after the call"`), unresolved `"'?"` lifetime, omitted-lifetime `R` (covering both [`mir2rs/tests/refuse.rs:1182-1230`](/mir2rs/tests/refuse.rs#L1182-L1230) and direct `interface::Type` construction with `lifetimes: []` vs `shape.lifetimes: ["'a"]`), and callback + borrowed result (unchanged refusal).
     - Add an end-to-end execution, interpreter-parity (`calls` / `interpreted`), and **Miri** test in [`rattle/boundary`](/rattle/boundary) / [`generated/boundary`](/generated/boundary) (not `mir2rs/tests/lent.rs`, which shells out to `rustc` on hand-written MIR and is excluded from Miri and Rattle's interpreter) modeling `pub fn receive<'a>(&mut self, data: &'a [u8], out: &mut Vec<u8>) -> Result<Event<'a>, Fault>` (appending into `out` while returning a value borrowing from `data`, plus `&mut self` returning a borrow alongside `&mut Vec<u8>`), confirming exact interpreter agreement and clean Miri execution.
     - Update [`docs/mir2rs.md`](/docs/mir2rs.md) if it mentions the blanket lent-parameter restriction, and run `just ci` and `just miri`.

## Closes

- [mir2rs: export &[T; N] parameters, and &mut Vec next to a result that borrows another argument](https://github.com/kixel-ai/snek/issues/731) - completes Part 2 (disjoint-lifetime lent parameters with borrowed results); Part 1 (`&[T; N]`) already landed on `main` in `97052c7cf`

## Related

- [Layout-match mir2rs enums and emit TRef<'a> views for Value structs](/quest/m9/mir2rs-borrowed-value-views.md) - minor merge touch in `mir2rs/src/boundary.rs:175-245`
- [`moq-dev/kodecs#871`](https://github.com/moq-dev/kodecs/pull/871) - downstream `kodecs-rtmp` `receive<'a>(&mut self, data: &'a [u8], out: &mut Vec<u8>) -> Result<Event<'a>, Fault>` consumer

## Hosts

- linux - runs `mir2rs`, Miri, interpreter parity tests, and `just ci`
