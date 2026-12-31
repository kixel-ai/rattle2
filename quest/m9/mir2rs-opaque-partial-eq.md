# [M] Implement translated PartialEq and Eq on mir2rs opaque handles

## Goal

Root and export eligible Rattle `PartialEq::eq` implementations through `rattle/mirtext` and `.rpkg.zst` (bumping `SCHEMA_VERSION` by `+1` from `main` after PR `#799`'s `v3`), and emit `PartialEq` (and `Eq` independently when implemented) on `mir2rs` opaque handles by calling the translated MIR `eq` function so multi-field/non-scalar opaque types (like `TimeRange` and `Scope` in `moq-dev/metrics#88`) and plain `Value` structs holding them implement `PartialEq`/`Eq` in Rust.

Non-goals: synthesizing `Hash` for non-scalar opaque types without a translated `Hash` impl, emitting `Eq` on `PartialEq`-only types (such as float-bearing types), expanding `snek ffi` bindings beyond the numbers-only `==` contract documented in [`docs/snek-ffi.md`](/docs/snek-ffi.md) (`L70`, respecting the `m18` FFI pull-gate), or exporting `PartialEq::eq` impls with `requires` contracts or unmonomorphized type parameters.

## Plan

Decided 2026-12-31 (maintainer, `/quest-import` for [`#821`](https://github.com/kixel-ai/snek/issues/821)):
- ✅ Sequence translated `PartialEq`/`Eq` for opaque handles after PR `#799` (`rpkg` v3 -> v4) as its own `[M]` quest (while shipping zero-schema-bump `Debug` immediately in [`mir2rs-opaque-debug.md`](/quest/m9/mir2rs-opaque-debug.md)), keeping `PartialEq`, `Eq`, and scalar-only `Hash` strictly separate (rejected: blocking `Debug` behind `rpkg` v4; dropping translated `PartialEq` in favor of manual field accessors).

Verified baseline on `main`:
- [`rattle/mirtext/src/interface.rt:98-101,138-167`](/rattle/mirtext/src/interface.rt#L98-L101) currently collects only `core::convert::From` and `core::convert::fallible::TryFrom` impls into `interface.impls` and roots; `PartialEq::eq` MIR functions are neither rooted nor named in `Interface`.
- [`rattle-lower/src/safe.rs:1066-1077,1108-1127`](/rattle-lower/src/safe.rs#L1066-L1077) ties opaque `partial_eq` and `eq` together via `is_eq(id)`, which requires `derives` to contain both `PartialEq` and `Eq`, `is_copy`, and `numbers(id, &[])?.is_some()` (rejecting `Option<u64>`, `String`, and any non-`Copy` or float-bearing opaque type).
- [`mir2rs/src/boundary.rs:374-510`](/mir2rs/src/boundary.rs#L374-L510) stores opaque handles inside `UnsafeCell<mir::T>`, so invoking a translated MIR `eq(&mir::T, &mir::T) -> bool` must pass shared references / raw pointers soundly with respect to `UnsafeCell` aliasing.
- [`snek-semver/src/lib.rs:502`](/snek-semver/src/lib.rs#L502) classifies `PartialEq`/`Eq`/`Hash` changes on `.rpkg.zst` baselines and must include a read-only adapter for prior schema versions (`v1`–`v3` -> `v4`).

Implementation steps:

1. **Root and record eligible `PartialEq::eq` impls and private `has_owns` in `mirtext` and `rattle-ir` (next `.rpkg` `SCHEMA_VERSION`):**
   - In [`rattle/mirtext/src/interface.rt`](/rattle/mirtext/src/interface.rt) and [`rattle/mirtext/src/main.rt`](/rattle/mirtext/src/main.rt), collect monomorphic or lifetime-only (`is_bounded == false`) `impl PartialEq<Self> for T` whose `eq(&self, &Self) -> bool` has no `requires` preconditions, root their `eq` MIR functions so dead-code pruning keeps them, and record the `eq` function path in `Interface` (`Shape` or `Impl`). Note: `conversions` in [`rattle/mirtext/src/interface.rt:135-167`](/rattle/mirtext/src/interface.rt#L135-L167) does not inspect contract clauses itself (Rattle's compiler rejects them on `From`/`TryFrom`), so either add an explicit `requires`-clause filter in `mirtext` for `PartialEq::eq` (with a negative-control test) or verify that Rattle's compiler rejects `requires` on `PartialEq::eq` impls too (and document that check, dropping any uncompilable refused-`requires` fixture).
   - In the same schema bump, also record private/non-public type paths with custom `core::marker::Owns` (`private_owns` in `Interface`) and consult it in [`rattle-ir/src/unwind.rs:75-86`](/rattle-ir/src/unwind.rs#L75-L86) so public opaque handles wrapping a private custom-`Owns` struct no longer falsely implement `RefUnwindSafe`, while ordinary private structs (like `mir2rs/tests/unwind.rs:71` and `rattle-ir/tests/unwind.rs:28`) keep `RefUnwindSafe` intact. Add a regression test in `rattle-ir/tests/unwind.rs`.
   - Bump `SCHEMA_VERSION` by `+1` from `main` (coordinating with [`authenticated-proved-mir-handoff.md`](/quest/m21/authenticated-proved-mir-handoff.md): whichever of these two quests lands first after PR `#799` takes `v4`, and the second takes `v5`, never sharing a version number) in [`rattle/mirtext/src/main.rt`](/rattle/mirtext/src/main.rt) and [`rattle-ir/src/pkg.rs`](/rattle-ir/src/pkg.rs), update `rattle-ir/src/interface.rs` decoding/encoding, and add a read-only baseline adapter in `snek-semver` for all prior schema versions.
   - Re-prove `rattle/mirtext` and refresh/upload affected committed MIR (`just mir --upload`).
2. **Decouple `PartialEq`, `Eq`, and `Hash` for `mir2rs` without changing `snek-ffi`:**
   - Keep `snek-ffi` strictly unchanged: [`snek-ffi/src/collect.rs`](/snek-ffi/src/collect.rs) reads `is_eq` and [`docs/snek-ffi.md`](/docs/snek-ffi.md) (`L70`) documents the numbers-only `==` limit. Keep scalar `is_eq` intact for `snek-ffi` (exposing translated `PartialEq::eq` via a separate field/helper consumed by `mir2rs` only, verified by `snek-ffi` committed `api.json` tests so no FFI surface changes unannounced).
   - In [`rattle-lower/src/safe.rs:1066-1127`](/rattle-lower/src/safe.rs#L1066-L1127) and [`mir2rs/src/boundary.rs:374-510`](/mir2rs/src/boundary.rs#L374-L510), split `partial_eq` and `eq` for `mir2rs` on `Kind::Opaque(_)`:
     - `partial_eq`: `true` when either the existing scalar `is_eq` path holds OR `Interface` provides a verified translated `PartialEq::eq` function for `T`.
     - `eq`: `true` only when `partial_eq` is `true` AND `Shape.implements` (or `derives`) includes `"Eq"` (never emitting `Eq` for float-bearing `PartialEq`-only types).
     - `hash`: unchanged (remains restricted to scalar-only `Copy` types with derived `Eq` and no custom `Hash`, never synthesized for arbitrary multi-field opaque types).
   - In [`mir2rs/src/boundary.rs:374-510`](/mir2rs/src/boundary.rs#L374-L510), emit `impl PartialEq for OpaqueType` calling the translated MIR `eq` function (using `self.0.get()` / `other.0.get()` cleanly without creating conflicting mutable references, and keeping `impl Eq for OpaqueType {}` separate when `eq` is true). Ensure `Value` structs holding these opaque types automatically derive `PartialEq` (and `Eq` when all fields are `Eq`).
   - Update [`snek-semver/src/lib.rs:502`](/snek-semver/src/lib.rs#L502) and [`docs/mir2rs.md`](/docs/mir2rs.md).
3. **File downstream migration issues on landing:**
   - Because this bumps `rpkg` `SCHEMA_VERSION`, file follow-up issues in `moq-dev/moq`, `moq-dev/kodecs`, and `moq-dev/metrics` to regenerate committed MIR on their next `snek` pin bump (following `#705`'s precedent).
4. **Verification (proven vs SMT-validated vs tested):**
   - **Proven (64-bit Rattle MIR):** `rattle/mirtext` and all updated Rattle crates prove cleanly (`just prove --check`), and every new fixture's `PartialEq::eq` is proved as part of its 64-bit MIR.
   - **SMT-validated (`mir2llvm-tv`):** `just tv --fast` remains green on updated `.rpkg.zst` bundles.
   - **Tested only:** add fixtures testing multi-field opaque types (`(u64, Option<u64>)`, `(String, u8)`), a `PartialEq`-without-`Eq` float opaque type (compile-time negative control that `Eq` and `Hash` are NOT emitted), an `eq` with a `requires` clause if Rattle permits authoring one (refused/omitted), plain `Value` structs holding opaque fields, and a `snek-ffi` check confirming zero `api.json` drift — verified against Rattle's interpreter, under Miri (`UnsafeCell` aliasing check), `snek-semver` baseline adapter tests, and `just ci`.

## Required

- [Preserve #[non_exhaustive] through mirtext, rpkg v3, snek-semver, and mir2rs](/quest/m9/mir2rs-preserve-non-exhaustive.md) - lands `rpkg` `SCHEMA_VERSION = 3` first before this quest takes the next schema version

## Closes

- [mir2rs: opaque types with several fields get no PartialEq or Debug, nor do structs that hold them](https://github.com/kixel-ai/snek/issues/821)

## Related

- [Emit type-name Debug impls on mir2rs opaque handles](/quest/m9/mir2rs-opaque-debug.md) - zero-schema-bump `Debug` half of `#821`
- [Consume authenticated MirFile header and conditional verdict --mir from kixel-ai/rattle](/quest/m21/authenticated-proved-mir-handoff.md) - also bumps `.rpkg` `SCHEMA_VERSION`; whichever lands second takes the next version (`v4`/`v5`)

## Hosts

- linux - proves `rattle/mirtext` and refreshes MIR, runs Miri, `mir2llvm-tv`, and `just ci`
