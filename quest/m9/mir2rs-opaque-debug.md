# [S] Emit type-name Debug impls on mir2rs opaque handles

## Goal

Emit `core::fmt::Debug` on every `mir2rs` opaque handle wrapper (printing only its exported Rust type name, with zero `.rpkg` schema change) so plain `Value` structs holding opaque fields (such as `Meta` and `Event` in `moq-dev/metrics#88`) regain `#[derive(Debug)]` through `Traits::and`.

Non-goals: exposing private fields of opaque types in `Debug` output, changing `snek ffi` bindings or `api.json` (which call Rattle's `{value:?}` and would leak opaque private fields), bumping the `.rpkg` schema, or implementing `PartialEq`/`Eq` on multi-field opaque types (tracked separately in [`mir2rs-opaque-partial-eq.md`](/quest/m9/mir2rs-opaque-partial-eq.md)).

## Plan

Decided 2026-12-31 (maintainer, `/quest-import` for [`#821`](https://github.com/kixel-ai/snek/issues/821)):
- ✅ Split `#821` into an immediate zero-schema-bump `[S]` quest for type-name-only `Debug` on opaque handles (this quest) and a separate `[M]` quest for translated `PartialEq`/`Eq` sequenced after PR `#799` ([`mir2rs-opaque-partial-eq.md`](/quest/m9/mir2rs-opaque-partial-eq.md)) (rejected: blocking `Debug` behind the `rpkg` v4 bump; dropping translated `PartialEq`).

Verified baseline on `main`:
- [`rattle-lower/src/safe.rs:1066-1077`](/rattle-lower/src/safe.rs#L1066-L1077) builds `Traits` for `Kind::Opaque(_)` with `..none`, hardcoding `debug: false`. Because `Value` structs compute traits via `Traits::and` over their fields ([`rattle-lower/src/safe.rs:1084-1086`](/rattle-lower/src/safe.rs#L1084-L1086)), any plain struct containing an opaque field loses `Debug`.
- [`mir2rs/src/boundary.rs:374-465`](/mir2rs/src/boundary.rs#L374-L465) emits opaque wrapper types and their trait impls, with no `Debug` impl today.
- [`snek-semver/src/lib.rs:502`](/snek-semver/src/lib.rs#L502) tracks trait surface (`Debug`, `PartialEq`, `Eq`, `Hash`) and must stay consistent with `rattle-lower`/`mir2rs`.

Implementation steps:

1. **Keep `mir2rs` opaque `Debug` isolated from `snek-ffi`:**
   - [`snek-ffi/src/collect.rs:1034-1035`](/snek-ffi/src/collect.rs#L1034-L1035) reads `traits.debug` from shared `rattle-lower` and emits a public `debug` method calling Rattle's `{value:?}` ([`rattle/ffi_runtime/src/call.rt:195`](/rattle/ffi_runtime/src/call.rt#L195)), which would print private fields of an opaque type and alter `snek-ffi` `api.json` locks unannounced.
   - Keep `snek-ffi`'s `debug` surface strictly unchanged: either track `rust_debug` separately from Rattle/FFI `debug` in [`rattle-lower/src/safe.rs:1066-1077`](/rattle-lower/src/safe.rs#L1066-L1077) (or compute opaque type-name `Debug` directly inside `mir2rs` and in `Value` struct trait derivation for `mir2rs` while keeping `snek-ffi/src/collect.rs` refusing `debug` on `Value` structs holding opaque fields), and add a test confirming `snek-ffi` emits no `debug` method and zero `api.json` drift for a `#[derive(Debug)]` struct containing an opaque field.
2. **Emit `core::fmt::Debug` in `mir2rs`:**
   - In [`mir2rs/src/boundary.rs:374-465`](/mir2rs/src/boundary.rs#L374-L465), emit `impl<...> ::core::fmt::Debug for <Name><...> { fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result { f.debug_struct("<Name>").finish_non_exhaustive() } }` (or `f.write_str("<Name>")` — pick one consistent format and document it; respect lifetime parameters and `[rs.types]` export aliases). Ensure plain `Value` structs/enums/tuples holding opaque fields regain `#[derive(Debug)]`.
   - Check borrowed view types (`TRef<'a>`, `TMut<'a>`) if they hold opaque fields so `Debug` stays consistent and never fails to compile.
3. **Keep `snek-semver` and docs aligned:**
   - Check [`snek-semver/src/lib.rs:502`](/snek-semver/src/lib.rs#L502) so Rattle interface trait classification matches the newly emitted `Debug` trait without false breaks/additions.
   - Update [`docs/mir2rs.md`](/docs/mir2rs.md) to note opaque handles implement `Debug` by type name.
4. **Verification (proven vs SMT-validated vs tested):**
   - **Proven / SMT-validated:** unchanged (no `.rt`, `.antt`, MIR, or `.rpkg` schema changes).
   - **Tested only:** add `mir2rs` tests (plus Miri check) covering formatting an opaque handle alone, an opaque handle with lifetimes / `[rs.types]` alias, and a plain `Value` struct containing multi-field opaque fields (`(u64, Option<u64>)`, `(String, u8)`), a `snek-ffi` regression test confirming no FFI `debug` leak or `api.json` change, `snek-semver` tests, and `just ci`.

## Related

- [mir2rs: opaque types with several fields get no PartialEq or Debug, nor do structs that hold them](https://github.com/kixel-ai/snek/issues/821) - closed by companion `mir2rs-opaque-partial-eq.md`
- [Implement translated PartialEq and Eq on mir2rs opaque handles](/quest/m9/mir2rs-opaque-partial-eq.md) - companion quest adding translated `PartialEq`/`Eq` via `rpkg` v4

## Hosts

- linux - runs `mir2rs` tests, Miri, `snek-semver` tests, and `just ci`
