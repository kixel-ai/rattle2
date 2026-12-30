# [S] Support explicit [rs.types] export aliases through rattle-lower Named

## Goal

Add an explicit, strict `[rs.types]` map in crate `snek.toml` (mapping full MIR type paths such as `"lite08_cases::node::Op" = "NodeOp"` to public target names) parsed under `#[serde(deny_unknown_fields)]` and resolved in [`rattle-lower/src/safe.rs`](/rattle-lower/src/safe.rs) `Named` so both [`mir2rs`](/mir2rs) (single-crate `snek rs emit` and multi-crate `library.toml`) and [`snek-ffi`](/snek-ffi) inherit the renamed public type names, failing closed on unknown/non-public paths, stale paths on unnarrowed crate builds, invalid identifiers, `TAKEN` names, or collisions (including generated `{Name}Ref` borrowed views from [`/quest/m9/mir2rs-borrowed-value-views.md`](/quest/m9/mir2rs-borrowed-value-views.md)), while allowing narrowed `library.toml` / `exports`-subset builds to ignore aliases belonging to unexported parts of a crate, keeping `api.rs` flat, unaliased collisions fail-closed, and output deterministic.

Non-goals: generating nested Rattle submodules in `api.rs`, auto-renaming or auto-nesting on collisions, implementing `mir2rs`-only aliases outside `rattle-lower`, or aliasing exported function names.

## Plan

Decided 2026-12-29 (maintainer, `/quest-import` for [`#687`](https://github.com/kixel-ai/snek/issues/687)):
- ✅ Add explicit `[rs.types]` path-to-name aliases wired through `rattle-lower::safe::Named` so both `mir2rs` and `snek-ffi` benefit, keeping flat `api.rs` and fail-closed default on unaliased collisions (rejected: `mir2rs`-only aliases; `[M]` opt-in nested Rattle submodules in `api.rs`; auto-nesting on clash; `WontFix`).

Verified baseline on `main`:
- [`mir2rs/src/boundary.rs:23-27,69-131`](/mir2rs/src/boundary.rs#L23-L27) disambiguates methods via `owner.ty.path()`, rejects same-module type collisions (`other.module == it.module && other.name == it.name`), and reserves `TAKEN` names.
- [`rattle-lower/src/safe.rs:81-96,269-335`](/rattle-lower/src/safe.rs#L81-L96) (`Named`) already carries both `path` and `name`.
- [`rattle-ir/src/surface.rs:193-224`](/rattle-ir/src/surface.rs#L193-L224) and [`mir2rs/src/modules.rs:70-85`](/mir2rs/src/modules.rs#L70-L85) (`Surface::rust_with` -> `Modules::named`) already pass `(name, path)` for every type reference, though `Modules::named` currently uses the unaliased `Surface::Named.name` rather than looking up the resolved `Named.name` by `path`.
- [`snek-ffi/src/collect.rs:68-99,181-205`](/snek-ffi/src/collect.rs#L68-L99) and [`snek-ffi/src/kotlin.rs:94-102`](/snek-ffi/src/kotlin.rs#L94-L102) already consume `Named.name` keyed by `Named.path`.
- [`snek/src/manifest.rs:338-371`](/snek/src/manifest.rs#L338-L371) (`Rs`) and [`rattle-lower/src/library.rs:392-410`](/rattle-lower/src/library.rs#L392-L410) (`config::Config`) parse `[rs]` configuration.
- Existing collision tests live in [`mir2rs/tests/names.rs:266-283`](/mir2rs/tests/names.rs#L266-L283) (`two_types_of_one_name`) and [`mir2rs/tests/library.rs:181-227`](/mir2rs/tests/library.rs#L181-L227).

Implementation steps:

1. **Add `[rs.types]` to strict manifest parsing and propagate through `Library` ([`snek-manifest/src/lib.rs`](/snek-manifest/src/lib.rs), [`rattle-lower/src/library.rs`](/rattle-lower/src/library.rs#L392-L410)):**
   - Add `#[serde(default)] pub types: BTreeMap<String, String>` under `[rs]` in the shared [`snek-manifest`](/snek-manifest/src/lib.rs) schema. Using `BTreeMap` keeps iteration and error reporting deterministic.
   - Propagate `[rs.types]` onto `rattle_lower::library::Module` / `Library` so single-crate `Library::of_crate` and multi-crate `library.toml` (`Library::of_several`) both carry each crate's aliases, failing closed if two listed crates in a `library.toml` assign conflicting aliases to the same MIR path.
   - Validate each `[rs.types]` entry upfront: the key must be a qualified MIR path (`crate::...`) and the value must be a valid ASCII Rust/FFI type identifier (rejecting empty strings, non-ASCII/punctuation, Rust keywords, and `TAKEN` names).

2. **Resolve aliases in [`rattle-lower/src/safe.rs`](/rattle-lower/src/safe.rs) `Named` and fail closed on invalid, stale, or colliding names:**
   - In `Builder::named` / `prepare`, set `Named.name` to the configured `[rs.types]` target for `path` (falling back to the short name when unaliased).
   - Validate configured `[rs.types]` keys without breaking narrowed builds (`Listed.exports` in [`rattle-lower/src/library.rs:41`](/rattle-lower/src/library.rs#L41) and `Library::of_crate(..., Some(exports))`):
     - Always fail closed (in both single-crate and `library.toml` builds) if a `[rs.types]` key does not name a public type in the crate's `Interface` (`interface.types`), catching typos and deleted/private paths immediately.
     - On unnarrowed full-crate builds (`Library::of_crate(..., None)`), also fail closed if a `[rs.types]` key is not reached by any of the crate's full `[rs].exports` (catching stale aliases to unexported types when checking the crate itself).
     - When a `library.toml` (`Listed.exports`) or `Library::of_crate(..., Some(...))` narrows a crate's exported subset, ignore crate-level `[rs.types]` keys that name valid public types in `interface.types` outside the narrowed export subset (only enforcing exact reachability for any `library.toml`-level overrides if added).
   - Fail closed on any duplicate `(module, name)` across aliased and unaliased `exports.named`, as well as any collision between an exported type name and a generated `{Name}Ref` borrowed view name (coordinating with [`/quest/m9/mir2rs-borrowed-value-views.md`](/quest/m9/mir2rs-borrowed-value-views.md) / PR `#639`).

3. **Substitute resolved `Named.name` across [`mir2rs`](/mir2rs) and verify [`snek-ffi`](/snek-ffi) / caching:**
   - Pass a deterministic `path -> public_name` map from `unit.exports.named` into [`mir2rs/src/modules.rs`](/mir2rs/src/modules.rs) `Modules::new`, so `Modules::named(name, path)` always emits the aliased `Named.name` for `path`. Verify every site in [`mir2rs/src/boundary.rs`](/mir2rs/src/boundary.rs) and [`mir2rs/src/surface.rs`](/mir2rs/src/surface.rs) (signatures, `impl Type`, `from_mir`/`to_mir` helpers, `From`/`TryFrom` conversions, callbacks, `Value` fields, and `TRef<'a>` views) resolves through `Modules::named` / `Named.name`.
   - Verify `snek-ffi` (`snek-ffi/src/collect.rs` and language emitters, including Kotlin reserved-name checks in `snek-ffi/src/kotlin.rs`) and `snek js` (if [`/quest/m9/web-on-rattle-lower-export-schema.md`](/quest/m9/web-on-rattle-lower-export-schema.md) has landed) emit aliased names cleanly and reject backend-reserved collisions.
   - Confirm `snek rs` cache keys hash `snek.toml` so editing `[rs.types]` invalidates cached output. Note that `snek-semver` compares Rattle `.rpkg` interface paths, while `snek release`'s Rust-side `cargo-semver-checks` / `api.json` catches breaking renames introduced via `[rs.types]`.

4. **Verification (proven vs tested):**
   - **Proven:** Rattle's 64-bit MIR proofs are unchanged.
   - **Tested only:**
     - Tests in [`mir2rs/tests/names.rs`](/mir2rs/tests/names.rs), [`mir2rs/tests/library.rs`](/mir2rs/tests/library.rs), `rattle-lower`, and `snek-ffi` covering: (a) aliasing two colliding types (`node::Op` / `tap::Op`, `node::Reply` / `tap::Reply`) to `NodeOp`/`TapOp`/`NodeReply`/`TapReply` across single-crate and `library.toml` builds (methods, `Value` fields, `From`/`TryFrom`, callbacks, and `{Name}Ref` views if present), (b) a narrowed `library.toml` (`Listed.exports`) or `Library::of_crate(..., Some(...))` succeeding when the crate's `snek.toml` aliases valid public types outside the narrowed export subset, while still rejecting unknown/non-public paths, (c) unaliased collisions still failing closed with the existing diagnostic, (d) stale/unreachable paths on unnarrowed builds, invalid identifiers, keywords, `TAKEN` names, duplicate alias targets, conflicting `library.toml` aliases, and `{Name}` vs `{Other}Ref` collisions failing closed, (e) `snek-ffi` emitting aliased type names, and (f) byte-deterministic output.
     - Document `[rs.types]` in [`docs/mir2rs.md`](/docs/mir2rs.md) and run `just ci`.

## Closes

- [snek rs emit: export two types with one name from different modules](https://github.com/kixel-ai/snek/issues/687)

## Related

- [Layout-match mir2rs enums and emit TRef<'a> views for Value structs](/quest/m9/mir2rs-borrowed-value-views.md) - introduces `{Name}Ref` borrowed views that must participate in alias collision checks
- [`moq-dev/moq#14933`](https://github.com/moq-dev/moq/pull/14933) - downstream `lite08_cases` `node::Op` / `tap::Op` consumer
- [`#648`](https://github.com/kixel-ai/snek/issues/648) - multi-crate `library.toml` `snek rs emit` where cross-module clashes arise more often

## Hosts

- linux - runs `rattle-lower`, `mir2rs`, `snek-ffi`, `snek`, and `just ci`
