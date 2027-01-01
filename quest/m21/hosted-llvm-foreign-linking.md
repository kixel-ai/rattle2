# [M] Support declared [foreign] linking and conditional axioms in hosted mir2llvm builds

## Goal

Let hosted `mir2llvm` executables declare and link foreign C sources or Rust `staticlib` drivers with explicit symbol mappings, verified `imports.axioms`, and fail-closed conditional verdict/axiom reporting — lifting the `--hosted` / `hosted = true` conflict with `[foreign]`, retiring the hardcoded `snek_runner` special case in [`snek/src/hosted_llvm.rs`](/snek/src/hosted_llvm.rs), and unblocking hosted `mir2llvm` builds for foreign-linked services such as `moq-dev/metrics`' `metrics_server` ([`moq-dev/metrics#101`](https://github.com/moq-dev/metrics/pull/101)).

Non-goals: implementing upstream `rattle verdict --mir` without `--image` inside `kixel-ai/rattle` (landed in [`kixel-ai/rattle#124`](https://github.com/kixel-ai/rattle/pull/124) and consumed in [`/quest/m12/authenticated-proved-mir-handoff.md`](/quest/m12/authenticated-proved-mir-handoff.md)), selecting hosted CPU features (tracked in [`/quest/m21/hosted-llvm-cpu-features.md`](/quest/m21/hosted-llvm-cpu-features.md)), or claiming whole-program Rattle proofs over foreign C/Rust code or `mir2llvm` lowering.

## Plan

Decided 2026-12-31 (orchestrator, `/quest-import` for [`#869`](https://github.com/kixel-ai/snek/issues/869)):
- ✅ Design a clean hosted foreign-code manifest contract reusing `mir2llvm::Binding` + C sources / Rust `staticlib` drivers (rather than x86-64 `image.sh`) with explicit symbol mappings and `imports.axioms` verification, migrate `rattle/snek_runner` off the hardcoded special case in `snek/src/hosted_llvm.rs`, lift the `--hosted` / `hosted = true` conflict with `[foreign]`, and keep conditional verdict + `.axioms` reporting fail-closed — landing independently ahead of `authenticated-proved-mir-handoff.md` while keeping off-x86-64 provenance strictly honest (`Claim::Conditional` crate proofs + verified `.axioms` separate from `Facts::NONE` tested-only hosted binary until `kixel-ai/rattle#88` lands) (rejected: reusing x86-64 `image.sh` for hosted LLVM; keeping hardcoded `snek_runner` hacks; silently falling back to unproved builds or waiting on `kixel-ai/rattle#88` before landing the manifest/linking contract).

Verified baseline on `main`:
- [`snek/src/hosted_llvm.rs#L25-L183`](/snek/src/hosted_llvm.rs#L25-L183), [`#L335-L339`](/snek/src/hosted_llvm.rs#L335-L339), [`#L383-L393`](/snek/src/hosted_llvm.rs#L383-L393), and [`#L421-L426`](/snek/src/hosted_llvm.rs#L421-L426) hardcode `snek_runner`'s 6 foreign symbols, item IDs, `hosted_llvm/imports.axioms`, and `rattle/snek_runner/process.c` instead of reading them from a crate's manifest; [`snek/src/plan.rs#L900`](/snek/src/plan.rs#L900) also hardcodes `name != "snek_runner"` when refusing `Mode::HostedLinked`, and [`snek/build/translator.rs#L31-L32`](/snek/build/translator.rs#L31-L32) reads `snek/src/hosted_llvm/imports.axioms` and `rattle/snek_runner/process.c` directly for `hosted_digest`.
- [`rattle/native_ffi/snek.toml#L19-L25`](/rattle/native_ffi/snek.toml#L19-L25) already uses `[foreign].sources` to list every staleness input of `image.sh` (including `Cargo.toml`, `flake.lock`, and folders like `native`), so hosted C/driver inputs must use distinct keys rather than overloading `[foreign].sources`.
- [`snek/src/main.rs#L239`](/snek/src/main.rs#L239) (`conflicts_with_all = ["foreign", "image"]`), [`snek/src/main.rs#L1210-L1214`](/snek/src/main.rs#L1210-L1214) (`--hosted cannot link a [foreign] image on x86-64 Linux`), and [`snek/src/manifest.rs#L237`](/snek/src/manifest.rs#L237) (`Error::HostedForeign`) unconditionally reject combining `--hosted` / `hosted = true` with `[foreign]`.
- [`snek/src/plan.rs#L1245-L1335`](/snek/src/plan.rs#L1245-L1335) (`hosted_linked`) already proves the crate theorem and typing under its foreign contracts (`Claim::Conditional { foreign: foreign_of(below, [own]), axioms: None }`) and separates that conditional MIR proof from the hosted executable build (`Facts::NONE` / tested-only artifact), because `rattle verdict` currently requires an x86-64 `--image` for foreign programs until [`kixel-ai/rattle#88`](https://github.com/kixel-ai/rattle/pull/88) lands.

Implementation steps:

1. **Design the hosted `[foreign]` manifest contract (fail-closed, zero unknown keys, no collision with `image.sh` `[foreign].sources`):**
   - Extend `[foreign]` in [`snek/src/manifest.rs`](/snek/src/manifest.rs) (keeping strict fail-closed unknown-key refusal) with a dedicated hosted sub-table (e.g. `[foreign.hosted]`, keeping `[foreign].sources` strictly for `image.sh` staleness tracking so existing crates like [`rattle/native_ffi/snek.toml#L19-L25`](/rattle/native_ffi/snek.toml#L19-L25) never collide):
     - Explicit `imports` map (`"crate::path" = "c_symbol"`), reusing `mir2llvm::Binding` + `Binding::verify_text` against the crate's declared `imports.axioms` file (same contract mechanism as `[c.imports]` / `rattle/courier`).
     - Explicit hosted foreign code inputs: C source files (`c = [...]` + optional explicit link libraries/flags) and/or Cargo `staticlib` drivers (`drivers = [".../Cargo.toml"]`, reusing `mir2llvm`'s driver build + `native-static-libs` capture rather than ad-hoc shell scripts).
     - Refuse missing `imports.axioms`, unmapped MIR foreign imports, unused mappings, ABI signature mismatches, or combining `hosted = true` with a `[foreign]` table that declares no `[foreign.hosted]` inputs (e.g. an x86-64-only `image.sh` crate like `native_ffi`).
   - Lift the blanket `--hosted` / `hosted = true` refusal for `[foreign]` crates in [`snek/src/main.rs#L239`](/snek/src/main.rs#L239), [`#L1210-L1214`](/snek/src/main.rs#L1210-L1214), [`snek/src/manifest.rs#L237`](/snek/src/manifest.rs#L237), and [`snek/src/plan.rs#L900`](/snek/src/plan.rs#L900) whenever the crate declares `[foreign.hosted]` inputs (keeping `--hosted` incompatible with `--image` / `--foreign` native-image-only flags).

2. **Generalize foreign lowering & linking in `snek/src/hosted_llvm.rs` and delete all `snek_runner` special cases:**
   - Replace `add_snek_runner_imports` and all `entry.starts_with("snek_runner::")` branches ([`snek/src/hosted_llvm.rs#L25-L183`](/snek/src/hosted_llvm.rs#L25-L183), [`#L335-L339`](/snek/src/hosted_llvm.rs#L335-L339), [`#L383-L393`](/snek/src/hosted_llvm.rs#L383-L393), [`#L421-L426`](/snek/src/hosted_llvm.rs#L421-L426)), remove the `name != "snek_runner"` special case in [`snek/src/plan.rs#L900`](/snek/src/plan.rs#L900), and remove the hardcoded `snek/src/hosted_llvm/imports.axioms` and `rattle/snek_runner/process.c` entries from `hosted_digest` in [`snek/build/translator.rs#L31-L32`](/snek/build/translator.rs#L31-L32) with generic manifest-driven foreign binding, `imports.axioms` verification, C source / Rust `staticlib` driver compilation, and linking.
   - Hash every declared foreign C source, driver archive, symbol mapping, link flag, and `imports.axioms` content into the hosted content-addressed cache key so stale artifacts can never be reused.
   - Migrate [`rattle/snek_runner/snek.toml`](/rattle/snek_runner/snek.toml) onto the generic `[foreign.hosted]` schema and delete `snek/src/hosted_llvm/imports.axioms` once superseded by `rattle/snek_runner`'s own declared axioms file.

3. **Keep conditional verdicts, `.axioms` reporting, and verification tiers strictly separated and fail-closed:**
   - In [`snek/src/plan.rs#L1245-L1335`](/snek/src/plan.rs#L1245-L1335) and status/verdict reporting:
     - **Proven (conditional, 64-bit Rattle MIR):** crate theorems and typing proved under declared foreign contracts, always reporting `Claim::Conditional` and naming the exact verified `imports.axioms` file/axioms — never upgrading to unconditional `Proved` and never silently downgrading to unproved builds when proving is requested.
     - **Tested only:** `mir2llvm` hosted lowering, foreign C/Rust compilation/linking, and the resulting hosted executable. Because `rattle verdict` currently requires an x86-64 `--image` for foreign programs until [`/quest/m12/authenticated-proved-mir-handoff.md`](/quest/m12/authenticated-proved-mir-handoff.md) adopts `kixel-ai/rattle#124`, hosted foreign builds keep `Facts::NONE` (no whole-program `JoinedProof` claim) and never fabricate a verdict; once `authenticated-proved-mir-handoff.md` lands, conditional `verdict --mir` upgrades hosted foreign builds to `JoinedProof`.
   - If the `[foreign]` manifest schema changes any keys used by downstream repositories (e.g., `moq-dev/metrics`), file a migration/adoption issue in `moq-dev/metrics` (referencing [`moq-dev/metrics#101`](https://github.com/moq-dev/metrics/pull/101)).

4. **Verification (proven vs tested):**
   - **Proven (64-bit Rattle MIR, conditional):** `rattle/snek_runner` (and any updated manifest/axioms) proves cleanly with `just prove` / `just mir --upload` if MIR changes, reporting its exact conditional axioms.
   - **Tested only:**
     - `rattle/snek_runner` builds and passes `rattle/test_runner.sh` through the generic hosted `[foreign]` path with the hardcoded special case deleted.
     - End-to-end hosted `[foreign]` tests covering both C sources and Rust `staticlib` drivers on Linux `x86_64` and `aarch64`, verifying output parity and conditional `.axioms` reporting.
     - Negative controls verifying fail-closed refusal on: missing `imports.axioms`, extra/missing foreign symbol mappings, mismatched ABI signatures, missing foreign libraries/symbols at link time, and `hosted = true` on a `[foreign]` crate lacking hosted sources/drivers.
     - Cache-key invalidation test confirming edits to foreign C/Rust sources or `imports.axioms` rebuild the hosted executable.
     - Full `just ci` on `x86_64` and `aarch64`.
     - If this quest lands before [`/quest/m21/hosted-llvm-cpu-features.md`](/quest/m21/hosted-llvm-cpu-features.md), move `## Closes` for `#869` onto `hosted-llvm-cpu-features.md` in the implementation PR rather than closing `#869` while CPU features remain open.

## Closes

- [Let hosted mir2llvm executables use CPU features (SHA-NI, ARMv8 SHA-2) and link [foreign] code](https://github.com/kixel-ai/snek/issues/869)

## Related

- [Add explicit typed CPU/feature selection and fail-closed startup guards to hosted mir2llvm builds](/quest/m21/hosted-llvm-cpu-features.md) - sibling quest covering hosted CPU/feature selection (`+sha` / `+sha2`) for `#869`
- [Consume authenticated MirFile header and conditional verdict --mir from kixel-ai/rattle](/quest/m12/authenticated-proved-mir-handoff.md) - enables whole-program conditional `verdict --mir` without x86-64 `--image` once `authenticated-proved-mir-handoff.md` adopts `kixel-ai/rattle#124`

## Hosts

- linux
- x86_64 - tests hosted `[foreign]` linking alongside native x86-64 `image.sh`, runs `rattle/test_runner.sh`, and runs `just ci`
- aarch64 - verifies hosted `[foreign]` linking and `snek_runner` on ARM64 Linux and runs `just ci`
