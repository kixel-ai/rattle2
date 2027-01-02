# [M] Spike fail-closed cross-crate mir2rs dependency linking

## Goal

Design and prove a fail-closed cross-crate [`mir2rs`](/mir2rs) dependency-linking contract on one upstream/downstream crate pair (with cyclic and version-mismatch negative controls) so modular `crates.io` dependency graphs (`kio`, `kuic`, `kongest`, `moq-*`, `kodecs-*`) can import upstream `mir2rs`-generated Rust crates with shared Rust type identity instead of re-inlining the entire transitive MIR closure into every crate — while keeping monolithic per-crate emission as the default fallback until the contract is validated.

Non-goals: rolling cross-crate linking out across every org crate in this spike, relaxing semver/ABI mismatch checks, or replacing single-package multi-crate `library.toml` packaging ([`mir2rs-library-toml-packaging.md`](/quest/m23/mir2rs-library-toml-packaging.md)).

## Plan

Verified baseline on `main`:
- [`mir2rs/src/config.rs:595-647`](/mir2rs/src/config.rs#L595-L647) lowers each crate's full transitive dependency closure into one self-contained `mir.rs` with crate-private `mir::T*` types; [`docs/mir2rs.md:423`](/docs/mir2rs.md) documents that two generated crates each emit distinct Rust types that cannot be mixed.
- [`snek/src/rs/package.rs:25, 151-155`](/snek/src/rs/package.rs#L151-L155) enforces `crates.io`'s 10 MiB `.crate` tarball limit, which N× transitive MIR re-inlining threatens on deep crate graphs.
- Cross-crate linking strictly requires a shared runtime crate ([`mir2rs-optional-simd-and-shared-rt.md`](/quest/m23/mir2rs-optional-simd-and-shared-rt.md)) so upstream and downstream crates agree on `rt::*` and `simd::*` types.

Implementation steps:

1. **Define the fail-closed cross-crate ABI and type-identity contract:**
   - Specify exact rules for:
     - **Public vs private MIR items:** which upstream items cross crate boundaries (public exported `api.rs` types/functions vs internal `mir::*` helpers) and how opaque-handle semver safety is preserved — explicitly resolving whether downstream MIR may only cross upstream's public `api.rs` boundary OR requires an exact upstream `rpkg.sha256` / ABI-digest compile-time pin (so an upstream patch release changing internal `mir::T*` fields can never silently miscompile downstream).
     - **Compile-time ABI/version handshake & Cargo versioning contract:** emit `const _: () = assert!(upstream::MIR2RS_ABI_SHA256 == ...)` (covering the shared ABI surface, translator digest, and shared `mir2rs-rt` digest) so incompatible upstream versions fail at compile time — AND pair any exact digest assertion with Cargo's semver resolution rules (either restrict cross-crate linking to semver-stable `api.rs` boundaries so upstream patch updates keep `MIR2RS_ABI_SHA256` stable, or emit exact `=x.y.z` pins with semver-incompatible version bumps whenever `MIR2RS_ABI_SHA256` changes so compatible patch releases never break downstream builds and two ABI epochs can coexist in one Cargo graph).
     - **Generic instantiation ownership:** define where monomorphizations of upstream generic functions instantiated with downstream types live (downstream crate owns downstream-only instantiations; upstream owns upstream-exported concrete instances) without duplicate symbol or coherence conflicts.
     - **Offline materialization & `crates.io` compatibility:** ensure downstream crates materialize and pass `snek rs verify-package` offline using normal Cargo dependencies on the upstream materialized crate.
2. **Prototype on one upstream/downstream crate pair:**
   - Implement opt-in cross-crate linking in `snek-manifest` / `rattle-lower` / `mir2rs` (keeping monolithic emission untouched when no upstream `mir2rs` Cargo dependency is declared).
   - Exercise an upstream + downstream pair that passes owned structs, enums, opaque handles, and borrowed views across the crate boundary, verifying Rust callers can mix upstream and downstream types directly and measuring generated `mir.rs` LOC and `.crate` tarball size reduction against monolithic emission.
3. **Negative controls & Go/No-Go report (proven vs tested):**
   - **Proven (64-bit Rattle MIR) / SMT-validated (`mir2llvm-tv`):** unchanged.
   - **Tested only:**
     - Positive pair: interpreter parity, Miri, offline `snek rs verify-package`, and cross-crate type-identity compile test.
     - Negative controls: verify fail-closed compile/emit refusal on (a) upstream/downstream `MIR2RS_ABI_SHA256` mismatch (and `.rpkg.sha256` mismatch under the exact-pin option, while confirming patch releases keep `MIR2RS_ABI_SHA256` stable under the semver-stable `api.rs`-only option), (b) upstream/downstream `mir2rs-rt` mismatch, (c) cyclic cross-crate dependency declarations, and (d) undeclared upstream internal item access.
     - Record concrete Go/No-Go findings (and any follow-up rollout scope or semver trade-offs) in docs before closing `#960` or opening a rollout follow-up issue.

## Required

- [Omit unused simd.rs and add opt-in shared mir2rs-rt crate](/quest/m23/mir2rs-optional-simd-and-shared-rt.md) - prerequisite shared `mir2rs-rt` crate and runtime digest handshake

## Closes

- [mir2rs: support cross-crate dependency linking so published crates.io crates import upstream mir2rs crates instead of re-inlining transitive MIR](https://github.com/kixel-ai/snek/issues/960)

## Related

- [Support library.toml multi-crate packages in snek rs materialize and verify-package](/quest/m23/mir2rs-library-toml-packaging.md) - single-package multi-crate publishing alternative
- [Port mir2rs to proven native Rattle (preserving crates.io publication)](/quest/m24/rattle-mir2rs.md) - native Rattle `mir2rs` inherits any Go cross-crate linking contract

## Hosts

- linux - runs cross-crate prototype, Miri, offline `verify-package`, negative controls, and `just ci`
- x86_64
- aarch64
