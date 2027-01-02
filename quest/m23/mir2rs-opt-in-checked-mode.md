# [S] Add opt-in checked aborting mode for 64-bit mir2rs crates

## Goal

Add an explicit opt-in checked mode (`[rs] checked = true` in `snek.toml` and/or `--cfg mir2rs_checked`) in [`mir2rs`](/mir2rs) and [`mir2rs-rt`](/mir2rs-rt) that switches **all** 64-bit unchecked proof-assumption helpers (`rt::must`, `rt::unreachable`, `rt::Int` arithmetic, float-to-int casts, and `NonZero` checks) together onto the existing aborting (`extern "C"` no-unwind) 32-bit checked paths and records the mode in generated provenance headers — while keeping 64-bit unchecked as the default per [`VISION.md:20`](/VISION.md) and [`quest/README.md:18`](/quest/README.md).

Non-goals: flipping the 64-bit default to checked (settled against by maintainer decision 2027-01-01 to preserve hot-path performance and ~1/6th code-size savings documented in [`docs/mir2rs.md:245`](/docs/mir2rs.md)), checking only `rt::must`/`rt::unreachable` while leaving `unchecked_add`/`to_int_unchecked` unchecked, unwinding via plain `panic!` instead of aborting via `extern "C"`, or claiming that checked mode proves/checks raw-pointer offsets in `mir.rs` (raw-pointer offsets remain tested-only via Miri/ASan).

## Plan

Decided 2027-01-01 (maintainer, `/quest-import` for [`#995`](https://github.com/kixel-ai/snek/issues/995)):
- ✅ Keep 64-bit unchecked as the default per [`VISION.md:20`](/VISION.md) and [`quest/README.md:18`](/quest/README.md), and add an explicit opt-in checked mode (`[rs] checked = true` and/or `--cfg mir2rs_checked`) switching all 64-bit unchecked proof-assumption helpers together onto the existing aborting 32-bit paths with honest provenance/docs (rejected: flipping the 64-bit default silently without a `VISION.md` change; checking only `rt::must` and `rt::unreachable` while leaving `rt::Int` and `to_int_unchecked` unchecked).

Verified baseline on `main`:
- [`mir2rs-rt/src/rt.rs:16-58`](/mir2rs-rt/src/rt.rs#L16-L58) gates `rt::must` and `rt::unreachable` on `#[cfg(target_pointer_width = "64")]` (using `core::hint::assert_unchecked` / `unreachable_unchecked` on 64-bit, and cold `const extern "C" fn stop() -> !` aborting helpers on 32-bit), alongside `rt::Int` strict arithmetic (`unchecked_add`, etc.) and scalar float-to-int casts (`to_int_unchecked`, documented in [`docs/mir2rs.md:207-212, 245`](/docs/mir2rs.md)).
- [`mir2rs-rt/src/simd.rs:1666`](/mir2rs-rt/src/simd.rs#L1666) gates vector `float_to_int` lane checks on `cfg!(all(target_pointer_width = "64", not(debug_assertions)))`, skipping lane checks in 64-bit release builds.
- [`mir2rs/src/emit.rs:926, 994`](/mir2rs/src/emit.rs#L926) emits `NonZero` store checks (`rt::non_zero` / `check_non_zero_*`) under `#[cfg(target_pointer_width = "32")]`, compiling them out on 64-bit targets.

Implementation steps:

1. **Unify every 64-bit unchecked proof-assumption helper across `rt.rs`, `simd.rs`, and `emit.rs` under one `cfg` condition:**
   - Replace every `#[cfg(target_pointer_width = "64")]` / `#[cfg(not(target_pointer_width = "64"))]` proof-assumption guard in [`mir2rs-rt/src/rt.rs`](/mir2rs-rt/src/rt.rs) (`rt::must`, `rt::unreachable`, `rt::Int` strict ops, scalar float-to-int casts, `rt::non_zero`) with `#[cfg(all(target_pointer_width = "64", not(mir2rs_checked)))]` and `#[cfg(any(not(target_pointer_width = "64"), mir2rs_checked))]` — auditing the entire file so zero unchecked proof-assumption helpers are missed.
   - Update [`mir2rs-rt/src/simd.rs:1666`](/mir2rs-rt/src/simd.rs#L1666) (`float_to_int`) to `cfg!(all(target_pointer_width = "64", not(debug_assertions), not(mir2rs_checked)))` (and audit the rest of `simd.rs` for any other 64-bit proof assumptions) so vector float-to-int casts stay lane-checked in 64-bit release checked mode.
   - Update [`mir2rs/src/emit.rs:926, 994`](/mir2rs/src/emit.rs#L926) so generated `NonZero` store checks use `#[cfg(any(target_pointer_width = "32", mir2rs_checked))]` (or emit unconditionally when `[rs] checked = true` is set in `snek.toml`).
   - Ensure every checked failure path aborts via `const extern "C" fn stop() -> !` (never unwinding into MIR) and update the diagnostic message so 64-bit checked aborts do not misleadingly say `"only for 64-bit targets"`.
2. **Expose `[rs] checked = true` in `snek-manifest` / `mir2rs` and declare `mir2rs_checked` `check-cfg`:**
   - Add optional `checked = true` (default `false`) under `[rs]` in [`snek-manifest`](/snek-manifest), wired through [`mir2rs`](/mir2rs) so crates opting in emit checked mode unconditionally (without requiring downstream `RUSTFLAGS`) while external callers can also opt in via `--cfg mir2rs_checked` (registering `cargo::rustc-check-cfg=cfg(mir2rs_checked)` in [`snek/tests/consumer/build.rs`](/snek/tests/consumer/build.rs) and `mir2rs` lint tests).
   - Record checked mode explicitly in generated provenance headers (`lib.rs` / `api.rs` / `mir.rs`) and document in [`docs/mir2rs.md`](/docs/mir2rs.md) that checked mode traps on arithmetic, assertion, scalar/vector float-cast, and `NonZero` violations while raw-pointer offsets in `mir.rs` remain tested-only (Miri/ASan), keeping verification tiers strictly honest.
3. **Verification (proven vs tested):**
   - **Proven (64-bit Rattle MIR) / SMT-validated (`mir2llvm-tv`):** unchanged.
   - **Tested only:**
     - Add unit/integration tests on 64-bit release builds verifying that (a) default 64-bit codegen is unchanged, (b) both `[rs] checked = true` and `--cfg mir2rs_checked` abort (non-unwinding process exit) on planted `rt::must(false)`, `rt::unreachable()`, `rt::Int` overflow, out-of-range scalar and vector (`simd::float_to_int`) float-to-int casts, and zero-into-`NonZero` stores, and (c) normal Rattle fixtures pass full interpreter parity and Clippy lints (`mir2rs/tests/lints.rs`) under checked mode.
     - Run `just fix` and `nix develop --command quest gate just ci`.

## Closes

- [mir2rs: make rt::must and rt::unreachable panic/trap by default while mir2rs is unverified](https://github.com/kixel-ai/snek/issues/995)

## Related

- [Port mir2rs to proven native Rattle (preserving crates.io publication)](/quest/m24/rattle-mir2rs.md) - native Rattle `mir2rs` carries forward `[rs] checked = true` (`mir2rs-rt` stays permanent)

## Hosts

- linux - runs 64-bit release abort tests, Clippy lint tests, and `just ci`
- x86_64
- aarch64
