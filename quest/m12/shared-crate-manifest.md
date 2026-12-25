# [S] Unify crate snek.toml parsing behind a no_std snek-manifest crate

## Goal

Replace the four drifting crate-level `snek.toml` parsers (`snek`, `mir2rs`, `mir2js`, `mir2wasmgc`) with one canonical `#[serde(deny_unknown_fields)]` schema in a small `#![no_std]` (`alloc` + `serde`) workspace crate `snek-manifest`, so typos and dropped keys (such as `mir2wasmgc` ignoring `[js] refused`) are refused uniformly while preserving `snek/src/lib.rs`'s `#![no_std]` boundary and keeping `rattle-ir`, `mir2llvm`, and `snek-ffi` free of `toml` / manifest deps.

Non-goals: moving root-workspace `snek.toml` discovery or `[external]` resolution out of `snek/src/manifest.rs`, or changing valid `snek.toml` syntax.

## Plan

Decided 2026-12-25:
- ✅ Extract the crate-level `snek.toml` serde schema (`Entry`, `Rs`, `C`, `Js`, `JsVec`, `Foreign`, `Oracle`, `Bench`, `Runner`) into a tiny `#![no_std]` (`alloc` + `serde`) workspace crate `snek-manifest` shared by `snek`, `mir2rs`, `mir2js`, and `mir2wasmgc` (rejected: putting it in `rattle-ir`, which is `std` and would break `snek/src/lib.rs`'s `#![no_std]` invariant; keeping four hand-mirrored serde structs where three omit `deny_unknown_fields`).

Implementation:

- **Canonical `#![no_std]` crate manifest (`snek-manifest/`, [`Cargo.toml`](/Cargo.toml)):**
  - Create a `#![no_std]` (`extern crate alloc;`, `serde = { workspace = true }`) workspace member `snek-manifest` defining `Entry`, `Rs`, `C`, `Js`, `JsVec`, `Foreign`, `Oracle`, `Bench`, and `Runner` with `#[serde(deny_unknown_fields)]`.
  - Keep `snek-manifest` out of `rattle-ir`, `mir2llvm`, and `snek-ffi`, list it in `[tests.tools]` / relevant path globs in [`quest.toml`](/quest.toml), and keep `snek/src/lib.rs`'s `deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing, clippy::arithmetic_side_effects)` lints on `snek-manifest`.
- **Switch all four callers to `snek-manifest`:**
  - [`snek/src/manifest.rs`](/snek/src/manifest.rs): re-export and use `snek_manifest::{Entry, Rs, C, Js, JsVec, Foreign, Oracle, Bench, Runner}` while keeping `Root`, `External`, and workspace resolution in `snek` (`#![no_std]` intact).
  - [`mir2rs/src/config.rs`](/mir2rs/src/config.rs), [`mir2js/src/config.rs`](/mir2js/src/config.rs), [`mir2wasmgc/src/config.rs`](/mir2wasmgc/src/config.rs): deserialize `snek_manifest::Entry` via their existing `toml::from_str`, delete the local `Manifest`/`Config`/`Js`/`Rs`/`OfVec` duplicates, and honor `[js] refused` consistently in `mir2wasmgc` (or refuse explicitly if unsupported) rather than silently dropping it.
- **Proven vs tested & verification:**
  - **Proven:** none (manifest parsing is outside Rattle's MIR proof). **Tested only:** `snek-manifest`, `snek`, `mir2rs`, `mir2js`, and `mir2wasmgc`.
  - Add unit tests verifying unknown keys in crate `snek.toml` fail consistently across `snek`, `mir2rs`, `mir2js`, and `mir2wasmgc`, verify `snek`'s `#![no_std]` library still compiles cleanly, and verify `cargo tree -p rattle-ir -p mir2llvm` stays free of `toml` and `snek-manifest` (as will `snek-ffi` once [`mir2rs-on-rattle-ir.md`](/quest/m13/mir2rs-on-rattle-ir.md) removes `mir2rs` from `snek-ffi`).
  - Run `just ci` on `linux` or `macos`.

## Related

- [Package snek as a standalone multi-repo CLI and Nix flake package](/quest/m9/graduate/snek-standalone.md) - also edits `snek/src/manifest.rs` and `mir2rs/src/config.rs`
- [Trim Cargo features, Nix flake inputs, snek rustix, and workspace dep pins](/quest/m9/dep-trim/manifest-and-flake-trims.md) - keeps `toml` out of `snek-ffi` and trimmed to parse-only
- [Migrate mir2rs onto rattle-ir's shared middle-end and sever snek-ffi from mir2rs](/quest/m13/mir2rs-on-rattle-ir.md) - drops `snek-ffi`'s transitive `mir2rs`/`toml` dependency

## Hosts

- linux - runs from fetched MIR on `azure-arm`, `fedora`, or `desktop`
- macos - `mini`, for the same checks
