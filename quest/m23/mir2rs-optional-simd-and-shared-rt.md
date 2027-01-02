# [M] Omit unused simd.rs and add opt-in shared mir2rs-rt crate

## Goal

Eliminate redundant per-crate `mir2rs` runtime duplication in multi-crate Rust workspaces without breaking zero-dependency standalone `crates.io` publication:

1. Omit `simd.rs` (and `mod simd; use simd::BUILD as SET;`) whenever a crate's lowered MIR uses zero SIMD operations (`EffectFlags::USES_SIMD`), cutting ~60% of generated runtime LOC (2,174 of 3,645 lines) and removing `unexpected_cfgs` noise for `mir2rs_scalar`/`mir2rs_test_sets` on non-SIMD crates, while cleaning up stale `simd.rs` files cleanly in `snek rs emit` and `snek rs verify-package`.
2. Add an opt-in versioned/hash-checked shared runtime crate contract (`mir2rs-rt`, either workspace-local materialized or published `crates.io`, enforced via a compile-time translator/runtime digest handshake) while keeping the zero-dependency per-crate inline `rt.rs` default for standalone `crates.io` crates.

Non-goals: sharing unversioned relative `#[path = "../shared/rt.rs"]` files (which breaks `cargo package` / offline `crates.io` materialization and risks silent ABI skew), forcing standalone `crates.io` crates onto an external `mir2rs-rt` dependency by default, or cross-crate MIR item linking (sequenced next in [`mir2rs-cross-crate-linking-spike.md`](/quest/m23/mir2rs-cross-crate-linking-spike.md)).

## Plan

Verified baseline on `main`:
- [`mir2rs/src/lib.rs:37-48`](/mir2rs/src/lib.rs#L37-L48), [`mir2rs/src/lib.rs:60-64`](/mir2rs/src/lib.rs#L60-L64), and [`mir2rs/src/config.rs:616-646`](/mir2rs/src/config.rs#L616-L646) unconditionally emit both `rt.rs` and `simd.rs` (`mod simd;` + `use simd::BUILD as SET;`) into every generated crate.
- [`rattle-lower/src/mono/effects.rs:34`](/rattle-lower/src/mono/effects.rs#L34) already computes `EffectFlags::USES_SIMD` across the lowered MIR unit.
- [`snek/src/rs.rs:219-240`](/snek/src/rs.rs#L219-L240) (`write_output` / `OWNED`) and [`snek/src/rs/package.rs:233-265`](/snek/src/rs/package.rs#L233-L265) (`check_generated`) expect the generated output directory and `manifest.sha256` to match emitted files exactly and delete stale generated files on refresh.

Implementation steps:

1. **Omit `simd.rs` whenever lowered MIR has no SIMD ops:**
   - Check whether any lowered function in the `MonoProgram` sets `EffectFlags::USES_SIMD` (or references `simd::*` / `SET`).
   - When unused, omit `simd.rs` from `mir2rs::files` (switching from fixed-size `[(&'static str, String); 6]` to a dynamic file list), omit `mod simd;` from generated `lib.rs`, and omit `use crate::{rt, simd}; use simd::BUILD as SET;` in favor of `use crate::rt;` in [`mir2rs/src/lib.rs:60-72`](/mir2rs/src/lib.rs#L60-L72).
   - Update [`snek/src/rs.rs:219-240`](/snek/src/rs.rs#L219-L240) and [`snek/src/rs/package.rs:233-265`](/snek/src/rs/package.rs#L233-L265) so stale `simd.rs` files from earlier builds are deleted cleanly on `snek rs emit` / `snek rs materialize` and `manifest.sha256` records only emitted files (negative control: a stale leftover `simd.rs` fails `check_generated`).
2. **Add opt-in versioned/hash-checked shared `mir2rs-rt` crate mode:**
   - Add an explicit manifest option (e.g. `[rs] runtime = "mir2rs_rt"` or `[rs.runtime] crate = "..."` in [`snek-manifest`](/snek-manifest), defaulting to inline per-crate `rt.rs`) that emits `use <crate_ident>::rt;` (and `simd` when `USES_SIMD` is set) instead of copying `rt.rs`/`simd.rs` into the generated crate.
   - Emit a compile-time `const _: () = assert!(...);` digest handshake between generated `mir.rs` and the shared runtime crate's `RUNTIME_SHA256` constant (covering `rt.rs` + `simd.rs` + `guard.rs` ABI), so any version or translator/runtime skew fails compilation immediately rather than misbehaving.
   - **Cargo versioning contract (no broken compatible updates or multi-version deadlocks):** for published `mir2rs-rt` dependencies, emit an exact `=x.y.z` requirement in the consumer `Cargo.toml` check/template AND assign each new `RUNTIME_SHA256` a semver-incompatible version (e.g., incrementing `0.<epoch>.0` or the major version on every digest change, never a semver-compatible patch bump). That prevents Cargo from silently upgrading a caret dependency onto a different `RUNTIME_SHA256` and lets two crates built against different `mir2rs-rt` epochs coexist cleanly in one Cargo dependency graph.
   - Support materializing the workspace-local `mir2rs-rt` crate via `snek rs` (and verifying offline `cargo package` / `snek rs verify-package` with the shared runtime dependency).
3. **Verification (proven vs tested):**
   - **Proven (64-bit Rattle MIR) / SMT-validated (`mir2llvm-tv`):** unchanged.
   - **Tested only:**
     - Verify non-SIMD crates omit `simd.rs`, compile without `unexpected_cfgs` warnings for `mir2rs_scalar`/`mir2rs_test_sets`, and clean up pre-existing `simd.rs` files on re-emit/re-materialize.
     - Verify SIMD crates still emit `simd.rs` and pass full SIMD parity (`avx2`, `no-avx2`, `no-fma`, `aarch64`, `wasm32`, Miri).
     - Verify shared `mir2rs-rt` mode on a multi-crate workspace test plus a negative-control test confirming a mismatched `RUNTIME_SHA256` fails `cargo check` at compile time.
     - Update [`docs/mir2rs.md`](/docs/mir2rs.md) and run `just fix` + `nix develop --command quest gate just ci`.

## Closes

- [mir2rs: share rt.rs and simd.rs across workspace crates instead of duplicating per crate](https://github.com/kixel-ai/snek/issues/994)

## Related

- [Spike fail-closed cross-crate mir2rs dependency linking](/quest/m23/mir2rs-cross-crate-linking-spike.md) - builds on shared `mir2rs-rt` for cross-crate type identity
- [Gate mir.map behind --map and add offline Nix mir2rs emit helper](/quest/m23/mir2rs-offline-nix-emit-and-map-flag.md) - complementary workspace generation cleanup
- [Port mir2rs to proven native Rattle (preserving crates.io publication)](/quest/m24/rattle-mir2rs.md) - native Rattle `mir2rs` inherits optional `simd.rs` and shared-runtime emission

## Hosts

- linux - runs `mir2rs`, `snek rs materialize`/`verify-package`, Miri, and `just ci`
- x86_64
- aarch64
