# [S] Support library.toml folders in snek rs emit

## Goal

Extend `snek rs emit` to accept a `library.toml` folder (reusing [`rattle_lower::library::Library::read`](/rattle-lower/src/library.rs#L61-L67) and [`mir2rs::files`](/mir2rs/src/config.rs#L155-L160)) with multi-crate MIR-store checks and caching, so Rust (`snek rs emit FOLDER`) and web (`snek js FOLDER`) share one multi-crate export selection and canonical type identity per target.

Non-goals: extending [`mir2rs::build`](/mir2rs/src/config.rs#L42), `snek rs materialize`, or `snek rs verify-package` to multi-crate `library.toml` packaging in this quest (keep them single-crate with an explicit refusal for `library.toml` folders), adding new `library.toml` manifest fields, or changing Rattle's MIR proofs.

## Plan

Decided 2026-12-28 (maintainer, `/quest-import` for [`#648`](https://github.com/kixel-ai/snek/issues/648)):
- ✅ Extend `snek rs emit` to accept a `library.toml` folder via existing `rattle_lower::library::Library::read` and `mir2rs::files(&Library, Goal)` with multi-crate MIR-store checks and caching, keeping `mir2rs::build()` and `snek rs materialize` / `verify-package` single-crate (rejected: adding multi-crate `materialize`/`verify-package` packaging now; closing #648 and telling downstream repos to write thin Rattle facade crates).

Verified baseline on `main`:
- [`snek/src/js.rs`](/snek/src/js.rs#L89-L99) (`library`) and [`snek/src/js/test.rs`](/snek/src/js/test.rs#L7-L32) already compile a `library.toml` folder into one web package.
- [`rattle-lower/src/library.rs`](/rattle-lower/src/library.rs#L112-L165) (`Library::of_several`), [`mir2rs/src/config.rs`](/mir2rs/src/config.rs#L155) (`mir2rs::files`), [`mir2rs/src/modules.rs`](/mir2rs/src/modules.rs), and [`mir2rs/tests/library.rs`](/mir2rs/tests/library.rs) already emit multi-crate Rust with shared type identity across `pub mod <crate>` modules.
- [`snek/src/rs.rs`](/snek/src/rs.rs#L101-L119) currently resolves `Emit.program` only through `manifest.folder(&program)`, blocking `library.toml` folders from `snek rs emit`.

Implementation steps:

1. **Resolve crate-or-library targets in [`snek/src/rs.rs`](/snek/src/rs.rs):**
   - Mirror `place()` in [`snek/src/ffi.rs`](/snek/src/ffi.rs#L222) and `library()` in [`snek/src/js.rs`](/snek/src/js.rs#L89-L99) using `rattle_lower::library::MANIFEST` (`library.toml`):
     - Detect whether `repo.root.join(&program).join(MANIFEST)` exists (accepting a repository-relative folder path such as `ffi` as well as a single crate name).
     - Refuse name ambiguity loudly when both a crate in `Manifest` and a `library.toml` folder share the same name.
     - Refuse `--export` when emitting a `library.toml` folder (its `library.toml` already selects each crate's exports).
     - Refuse a `library.toml` folder cleanly with an explicit message in `snek rs materialize` and `snek rs verify-package` (preserving single-crate [`snek/src/rs/package.rs`](/snek/src/rs/package.rs)).
   - Default `--out` for a `library.toml` folder to `.tmp/generated/<library-name>` (or sanitize the folder path cleanly) when `--out` is omitted.
   - Preserve [`snek/src/rs/test.rs`](/snek/src/rs/test.rs#L19-L33) (`only_this_module_uses_the_translator`): keep all `mir2rs::` calls inside `snek/src/rs.rs`.

2. **Multi-crate MIR-store verification and deterministic caching in [`snek/src/rs.rs`](/snek/src/rs.rs):**
   - Before calling `Library::read(&folder)`, read the `library.toml` manifest and resolve each listed crate's folder so `snek rs emit` can:
     1. Compute a deterministic cache key (`Digest::of_parts`) over a distinct library tag/version prefix, `library.toml` bytes, `TRANSLATOR`, `goal` (`speed`/`size`), and every constituent crate's canonical `(name, snek.toml bytes, Option<committed mir/rpkg.sha256>)` (noting that `Library::of_several` allows listed crates that have no `mir/rpkg.sha256` of their own when another listed crate's proof contains their items).
     2. Check `cache.get(key)` and return immediately on a hit.
     3. Before invoking `Library::read`, verify every constituent crate with a committed `mir/rpkg.sha256` has its `.rpkg.zst` present in `Mirs::new(&own, Kind::Mir)`, failing with an actionable `snek fetch <crate>` error naming every missing crate.
   - Call `rattle_lower::library::Library::read(&folder)` and `mir2rs::files(&library, goal)`.
   - Re-read `library.toml` and every constituent crate's `snek.toml` + `mir/rpkg.sha256` before `cache.put(key, &files)` (matching the single-crate TOCTOU guard in [`snek/src/rs.rs`](/snek/src/rs.rs#L262-L266)), then call `cache.tidy(limits)` when `limits` is set.
   - Keep `snek/src/rs/test.rs` passing and add CLI/caching unit tests in `snek/src/rs/test.rs`.

3. **Verification (proven vs tested):**
   - **Proven:** None — this quest changes Rust CLI and translator-caching glue only; Rattle's proofs remain strictly at MIR.
   - **Tested only:**
     - End-to-end test compiling one `library.toml` folder (e.g. a multi-crate fixture with a shared type) with both `snek rs emit` and `snek js`, compiling the emitted Rust crate with `rustc` and asserting a value constructed in crate A's module passes directly into crate B's module with zero duplicate exports or conversions, and confirming a warm cache hit returns identical files.
     - Negative tests for: `--export` on a `library.toml` folder, `snek rs materialize` / `verify-package` on a `library.toml` folder, crate-vs-library name ambiguity, missing constituent `.rpkg.zst` (actionable `snek fetch` error), and duplicate/colliding type/export definitions.
     - Run `just ci`.

## Closes

- https://github.com/kixel-ai/snek/issues/648

## Related

- [Layout-match mir2rs enums and emit TRef<'a> views for Value structs](/quest/m9/mir2rs-borrowed-value-views.md) - complementary `mir2rs` ergonomic improvement for downstream Rust callers
