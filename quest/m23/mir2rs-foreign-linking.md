# [M] Support declared [foreign] extern and #[link] imports in mir2rs

## Goal

Lift the blanket refusal of foreign functions in [`mir2rs`](/mir2rs) (`"no translation for a call of foreign code"` at [`mir2rs/src/emit.rs:543`](/mir2rs/src/emit.rs#L543)) so crates declaring `[foreign]` `extern "C"` / `extern "system"` imports and `#[link(...)]` metadata (including dynamic library / framework links such as `dlopen`/`LoadLibrary` or Apple frameworks) translate cleanly through `mir2rs`, `snek rs emit`, `snek rs materialize`, and `snek rs verify-package` — sharing the `[foreign]` + `imports.axioms` manifest schema settled by [`hosted-llvm-foreign-linking.md`](/quest/m21/hosted-llvm-foreign-linking.md) (PR `#918`), marking generated Rust `conditional (imports.axioms)` (mirroring `stand-ins.axioms`), and preserving zero-C-compiler `cargo build` and cross-compilation for `crates.io` consumers (`moq-dev/kodecs#1011`, `kixel-ai/rind`).

Non-goals: bundling optional `cc`-compiled C/ObjC/C++ shims inside materialized Rust crates (deferred until a concrete consumer cannot use direct `extern` + `#[link]` / `dlopen` / frameworks), claiming unconditional `Proved` provenance over foreign symbols, or inventing a second `[rs.imports]` manifest schema separate from `[foreign]`.

## Plan

Verified baseline on `main`:
- [`mir2rs/src/emit.rs:543`](/mir2rs/src/emit.rs#L543) refuses every `FuncKind::Refused` entry (including foreign calls), pinned by [`mir2rs/tests/refuse.rs:55-58`](/mir2rs/tests/refuse.rs#L55-L58) and documented in [`docs/mir2rs.md:202`](/docs/mir2rs.md).
- [`mir2rs/src/config.rs:610-615`](/mir2rs/src/config.rs#L610-L615) and [`snek/src/rs/package.rs:38-44`](/snek/src/rs/package.rs#L38-L44) already stamp `CONDITIONAL` provenance banners when `[rs].stand_ins` is non-empty; foreign imports must mirror this exact fail-closed provenance contract using verified `imports.axioms`.
- [`hosted-llvm-foreign-linking.md`](/quest/m21/hosted-llvm-foreign-linking.md) (PR `#918`) defines the shared `[foreign]` symbol-mapping and `imports.axioms` verification contract for hosted `mir2llvm` executables.

Implementation steps:

1. **Share `[foreign]` symbol-mapping, `#[link]`, and `imports.axioms` schema across `snek-manifest`, `rattle-lower`, and `mir2rs`:**
   - Reuse PR `#918`'s `[foreign]` import mappings and `imports.axioms` verification in [`snek-manifest`](/snek-manifest) and [`rattle-lower`](/rattle-lower) (one source of truth; refuse unknown keys, missing `imports.axioms`, unmapped MIR foreign imports, unused mappings, and ABI signature mismatches fail-closed).
   - Support optional platform-gated `#[link(name = "...", kind = "...")]` and ABI (`"C"` / `"system"`) declarations on `[foreign]` imports so generated Rust links system libraries or frameworks (and supports `dlopen`/`LoadLibrary` patterns) with zero C compiler or `build.rs` `cc` dependency.
2. **Emit `extern` blocks, ABI marshaling, and `conditional` provenance in `mir2rs`:**
   - Lower mapped foreign calls in [`mir2rs/src/emit.rs`](/mir2rs/src/emit.rs) and [`mir2rs/src/body.rs`](/mir2rs/src/body.rs) into explicit `unsafe extern "C"` / `unsafe extern "system"` blocks (with exact C-ABI primitive/pointer parameter and return checking; fail closed on non-FFI-safe MIR types or variadics).
   - Stamp `// conditional (imports.axioms): ...` provenance banners in generated `lib.rs` / `api.rs` ([`mir2rs/src/config.rs:610-618`](/mir2rs/src/config.rs#L610-L618)) and materialized packages ([`snek/src/rs/package.rs:38-45`](/snek/src/rs/package.rs#L38-L45)), including `imports.axioms` in materialized package `include` checks (`check_contents` in [`snek/src/rs/package.rs:186-215`](/snek/src/rs/package.rs#L186-L215)) and `manifest.sha256`.
   - Keep `mir2rs` failing closed by name whenever a crate contains unmapped foreign calls or lacks verified `imports.axioms`.
3. **Update docs and verify (proven vs tested):**
   - **Proven (64-bit Rattle MIR, conditional):** Rattle proves the crate's 64-bit MIR conditional on the declared `imports.axioms` contracts (never upgraded to unconditional `Proved`).
   - **Tested only:** add positive fixtures exercising `extern "C"` / `extern "system"` foreign calls (including `snek rs emit`, `snek rs materialize`, and offline `snek rs verify-package` without a C compiler), update [`mir2rs/tests/refuse.rs:55-58`](/mir2rs/tests/refuse.rs#L55-L58) and add negative controls confirming fail-closed refusal on missing `imports.axioms`, unmapped foreign calls, unused mappings, and ABI type mismatches; update [`docs/mir2rs.md`](/docs/mir2rs.md) and run `just fix` + `nix develop --command quest gate just ci`.

## Required

- [Support declared [foreign] linking and conditional axioms in hosted mir2llvm builds](/quest/m21/hosted-llvm-foreign-linking.md) - settles the shared `[foreign]` and `imports.axioms` schema so `mir2rs` and `mir2llvm` keep one source of truth

## Closes

- [mir2rs: support [foreign] / extern "C" / extern "system" declarations and platform-gated C/ObjC/COM shims in materialized crates.io packages](https://github.com/kixel-ai/snek/issues/932)

## Related

- [Port mir2rs to proven native Rattle (preserving crates.io publication)](/quest/m24/rattle-mir2rs.md) - native Rattle `mir2rs` carries forward the shared `[foreign]` lowering

## Hosts

- linux - runs `mir2rs` foreign linking, `verify-package`, and `just ci`
- macos - verifies `#[link(kind = "framework")]` and Apple ABI foreign linking
- x86_64
- aarch64
