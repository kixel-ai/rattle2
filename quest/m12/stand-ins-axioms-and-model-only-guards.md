# [S] Require stand-ins.axioms, conditional standing, and model-only guards for rs.stand-ins

## Goal

Bring `[rs.stand-ins]` under the exact same explicit axiom-and-standing discipline as `[c.imports]` and `[foreign]` so unverified Rust stand-ins can never silently drift from Rattle `requires`/`ensures` contracts or be accidentally omitted to ship dummy model stubs:

1. **Committed `stand-ins.axioms` contract attestation:** require every crate using `[rs.stand-ins]` to commit a `stand-ins.axioms` file (reusing [`rattle-lower/src/binding.rs`](/rattle-lower/src/binding.rs)'s `check_axioms` format with exact `#[total]` and `requires`/`ensures` lines plus `// Why:` justifications), verified inside `Library::of_crate`, `snek prove`, and `snek rs {emit,materialize}`.
2. **Honest `conditional` translation standing and generated safety banners:** keep the crate's Rattle MIR standing as `Standing::Proven` (since Rattle proves its MIR against the real Rattle model crate, per [`AGENTS.md`](/AGENTS.md)), while marking the **Rust translation** (in `snek status` / `snek prove` Rust-target reporting and generated Rust file/doc banners) as `conditional (stand-ins.axioms)` and hashing `[rs.stand-ins]` + `stand-ins.axioms` into `mir/sources.sha256`.
3. **Fail-closed `model-only = true` guard:** allow model-only crates (like [`rattle/kuic_provider`](/rattle/kuic_provider/snek.toml), whose Rattle bodies return plaintext/all-zero stubs for proofs) to declare `model-only = true` in `snek.toml`, making `rattle-lower` and `mir2rs`/`mir2llvm` fail closed if any translation reaches a `model-only` crate without an active stand-in.
4. **Strict `[rs.stand-ins]` validation inside `rattle-lower`:** forbid substituting `core`/`alloc`/`std` or the root crate, validate Rust module path syntax before interpolating `::{module}::{end}`, and fail closed if a configured stand-in replaces zero functions.

Non-goals: proving the Rust stand-in implementations themselves in Rattle, changing the runtime behavior of existing stand-ins in [`stand-ins/`](/stand-ins), or removing `[rs.stand-ins]` support.

## Plan

Decided 2026-12-28 (maintainer, `/quest-plan`, PR `#659`):
- ✅ Reuse `rattle-lower::binding::check_axioms` over `rpkg` v2's `interface.functions[].source` lines so `[rs.stand-ins]` and `[c.imports]` share one uniform axiom-file format (`axiom <path> ... // Why: ...`) enforced inside `Library::of_crate` as well as `snek` CLI (rejected: inventing a second custom parser for `.rt` files in Rust; checking stand-in axioms only in `snek` CLI while leaving `mir2rs::build()` unchecked).
- ✅ Mark model crates like `rattle/kuic_provider` with `model-only = true` in `snek.toml` (hashed into `mir/sources.sha256`) so omitting or misspelling `[rs.stand-ins]` can never silently compile dummy crypto stubs into production Rust (rejected: relying on prose comments in `stand-ins/src/lib.rs`).
- ✅ Also run `binding::check_axioms` for `[c]` crates during plain `snek prove CRATE` (fixing `snek/src/main.rs:647-668`, which currently hashes empty bytes when `imports.axioms` is missing until `--write`/`--check` runs) (rejected: leaving plain `snek prove` inconsistent with `--write`/`--check`).

Implementation steps:

1. **Generalize `binding::check_axioms` and enforce `stand-ins.axioms` ([`rattle-lower/src/binding.rs`](/rattle-lower/src/binding.rs), [`rattle-lower/src/library.rs`](/rattle-lower/src/library.rs), [`mir2rs/src/boundary.rs`](/mir2rs/src/boundary.rs)):**
   - Factor a shared `check_contract_axioms` helper in `rattle-lower/src/binding.rs` usable by both `[c.imports]` (`imports.axioms`) and `[rs.stand-ins]` (`stand-ins.axioms`), rendering every reached stand-in function's signature, `#[total]` line, and `requires`/`ensures` lines from `rpkg` v2 `interface.functions`.
   - Inside `Library::of_crate` (`rattle-lower/src/library.rs`), validate:
     - Stand-in crate keys are neither `core`/`alloc`/`std` nor the root crate, and each configured stand-in replaces at least one reached function.
     - Each stand-in value is a valid Rust path (`seg::seg`, no arbitrary token injection into `::{module}::{end}`).
     - `stand-ins.axioms` exists and matches every reached stand-in function's contracts with a `// Why:` justification.
   - Add committed `stand-ins.axioms` files for all existing in-repo crates using `[rs.stand-ins]` (e.g., `rattle/kuic_connection`, `rattle/kuic_endpoint`, `rattle/boundary`, etc.).

2. **Add `model-only = true` in `snek.toml` and fail closed when untranslated ([`snek/src/manifest.rs`](/snek/src/manifest.rs), [`rattle-lower/src/library.rs`](/rattle-lower/src/library.rs), [`rattle-lower/src/mono.rs`](/rattle-lower/src/mono.rs)):**
   - Support `model-only = true` on a crate's `snek.toml` (default `false`), hashed into `mir/sources.sha256`.
   - Set `model-only = true` in [`rattle/kuic_provider/snek.toml`](/rattle/kuic_provider/snek.toml) and any other dummy-body model crate.
   - In `rattle-lower`, fail closed if any reachable function belongs to a `model-only = true` dependency crate that is NOT mapped in `[rs.stand-ins]` (preventing accidental compilation of plaintext/all-zero stubs).

3. **Mark stand-in Rust translations `conditional` (keeping MIR `proven`) and harden banners/hashing ([`snek/src/main.rs`](/snek/src/main.rs), [`snek/src/repo.rs`](/snek/src/repo.rs), [`snek/src/rs/package.rs`](/snek/src/rs/package.rs), [`mir2rs/src/boundary.rs`](/mir2rs/src/boundary.rs), [`snek-semver/src/lib.rs`](/snek-semver/src/lib.rs)):**
   - Include `[rs.stand-ins]` and `stand-ins.axioms` in `mir/sources.sha256` (`snek/src/repo.rs`).
   - Keep the crate's MIR standing as `Standing::Proven` (proven in Rattle against the model crate), and report the Rust translation of crates with `[rs.stand-ins]` as `conditional (stand-ins.axioms)` in `snek status` / `snek prove` Rust-translation summaries and in generated Rust file/doc headers (`mir2rs/src/boundary.rs`, `snek/src/rs/package.rs`).
   - Run `check_axioms` for both `[c]` (`imports.axioms`) and `[rs.stand-ins]` (`stand-ins.axioms`) during plain `snek prove` as well as `--write`/`--check`.
   - Surface `[rs.stand-ins]` mapping additions/changes in `snek-release` / `snek-semver` as review-required/breaking changes.

4. **Verification (proven vs tested):**
   - **Proven:** Re-prove affected crates if `mir/sources.sha256` changes (`just mir --upload`). Rattle proves the MIR assuming the model crate contracts; the Rust stand-ins and axiom checker are **tested only**.
   - **Tested only:** Add tests in [`mir2rs/tests/refuse.rs`](/mir2rs/tests/refuse.rs) and `snek` verifying: (a) mutating a stand-in crate's `ensures` clause fails `Library::of_crate` / `snek prove` until `stand-ins.axioms` is updated, (b) translating a crate depending on a `model-only = true` crate without `[rs.stand-ins]` fails closed, (c) substituting `core` or passing an unused stand-in or invalid Rust path fails closed, and (d) plain `snek prove` on a `[c]` crate with missing `imports.axioms` fails closed. Update [`docs/mir2rs.md`](/docs/mir2rs.md) and [`docs/proving.md`](/docs/proving.md). Run `just ci`.

## Required

- [Bump rpkg schema v2 to fix From/TryFrom UB, callback silent aborts, and interface blind spots](/quest/m12/rpkg-v2-interface-and-mir2rs-soundness.md) - provides v2 `interface.functions[].source` declaration lines for stand-in contracts

## Hosts

- linux - re-proves crates whose `mir/sources.sha256` includes `stand-ins.axioms` and runs `just ci`
- x86_64
- aarch64
