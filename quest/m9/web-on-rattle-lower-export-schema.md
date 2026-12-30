# [S] Move mir2llvm::web onto ExportSchema and replace hardcoded JS crate renames

## Goal

Move [`mir2llvm/src/web.rs`](/mir2llvm/src/web.rs) onto [`rattle-lower`](/rattle-lower)'s existing [`ExportSchema`](/rattle-lower/src/export.rs#L57) (`safe::prepare` and `ExportSchema.named`, already shared by `mir2rs` and [`snek-ffi/src/collect.rs`](/snek-ffi/src/collect.rs)), and replace both identical hardcoded `public_name` crate-rename tables in [`mir2llvm/src/web.rs:207-211`](/mir2llvm/src/web.rs#L207-L211) and [`snek-ffi/src/native.rs:30-34`](/snek-ffi/src/native.rs#L30-L34) (`slab_store::store::` → `slab::store::`, `kuic_varint::{coding,varint}::` → `kuic_base::{coding,varint}::`) with an explicit declarative alias map in each crate's `snek.toml`.

Non-goals: inventing a second shared schema beside `ExportSchema`, rewriting `mir2rs` or `snek-ffi/src/collect.rs`, changing the public JavaScript/TypeScript names exported by `slab` or `kuic_base`, or altering Rattle's MIR proofs.

## Plan

1. **Switch `mir2llvm::web` to `safe::prepare` / `ExportSchema.named`:**
   - Today `mir2rs` and `snek-ffi/src/collect.rs` both consume `rattle-lower`'s `ExportSchema` + `safe::{Named, Kind, Value, exact}`, while [`mir2llvm/src/web.rs`](/mir2llvm/src/web.rs) builds its own `ExportSchema` without running `safe::prepare` and re-derives opacity, visibility, and copyability ad hoc.
   - Route `mir2llvm/src/web.rs` through `safe::prepare` / `ExportSchema.named` while keeping `web.rs`'s explicit 32-bit/`wasm32` capability refusals in place (refusing 64-bit-only atomics, threads, closures, and unsupported shapes by name).

2. **Replace both hardcoded `public_name` tables (`web.rs` and `snek-ffi/src/native.rs`) with declarative `snek.toml` path aliases:**
   - Because [`ExportSchema`](/rattle-lower/src/export.rs#L57) and [`Interface`](/rattle-ir/src/interface.rs#L228) carry only raw MIR paths (and `rattle/slab/snek.toml:32-43` exports `slab_store::store::impl-StreamSlab::*` directly), add an explicit declarative module-alias map in crate `snek.toml` (e.g., `aliases = { "slab_store::store" = "slab::store" }` in [`rattle/slab/snek.toml`](/rattle/slab/snek.toml) and `aliases = { "kuic_varint::coding" = "kuic_base::coding", "kuic_varint::varint" = "kuic_base::varint" }` in [`rattle/kuic_base/snek.toml`](/rattle/kuic_base/snek.toml)), threaded into `rattle-lower` / `Source` and `snek-ffi::Library`.
   - Have both [`mir2llvm/src/web.rs`](/mir2llvm/src/web.rs) and [`snek-ffi/src/native.rs`](/snek-ffi/src/native.rs) apply that alias table (failing loud on invalid/overlapping alias prefixes), and delete both hardcoded `public_name` functions so external repositories never inherit snek-internal crate renames from the compiler.

3. **Verification (proven vs validated vs tested):**
   - **Proven:** Rattle's 64-bit MIR proofs are unchanged.
   - **Validated:** `mir2llvm-tv` continues validating all covered wasm32 crates with identical verdicts.
   - **Tested only:** Confirm `snek/tests/js.rs`, `mir2llvm/tests/shared.mjs`, `just llvm-web`, `just snek-ffi-javascript`, and `just ci` pass with unchanged exported JS/TS names for `slab` and `kuic_base`, plus add a unit test confirming a crate without `aliases` keeps raw MIR paths and an alias-configured crate rewrites both web and Node outputs identically.

## Related

- [Spike direct mir2llvm FFI trampolines over pre-proved ffi_runtime](/docs/direct-mir2llvm-ffi-spike.md) - shares `ExportSchema` / `LoweredUnit` across FFI and web backends
