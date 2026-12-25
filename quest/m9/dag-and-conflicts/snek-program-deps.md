# [M] Add program-deps to snek.toml and prune redundant Rattle deps

## Goal

Stop dual library+program Rattle crates (`kuic_base`, `slab`, `moq_mux_core`, `moq_track`) from leaking program-only recording/test dependencies like `record` into every downstream library's proof and MIR closure — cutting `rattle/record`'s transitive fan-out from 100 Rattle crates / 33 MIR programs down to only the 17 direct programs (0 downstream libraries) — and prune redundant unreferenced transitive `deps` across `rattle/**/snek.toml`.

Non-goals: altering Rattle's proof trust boundary or modifying the proven Rattle kernel (`rattle/snek_plan`, `rattle/snek_standing`), or splitting bundled foundation libraries (`slab_store`, `kuic_varint`, owned by [`split-foundation-rattle-crates`](/quest/m9/dag-and-conflicts/split-foundation-rattle-crates.md)).

## Plan

Decided 2026-12-25:
- ✅ Add an optional `program-deps: Vec<String>` field to crate `snek.toml` (`snek::manifest::Entry`) mirroring `snek::modules::of_program` for source files, resolving `program-deps` only when a crate is proved or printed as a program (`Role::Program`) and omitting them when it is used as a library (`Role::Library` or `Role::Tested`). Bundling `record` as a built-in toolchain crate in [`snek-standalone`](/quest/m9/graduate/snek-standalone.md) avoids copying `rattle/record` into external repos, but does not by itself keep `record` (or any other program-only harness dependency) out of downstream library closures (`below`, `contracts`, `theorem`, `verdict`, `sources.sha256`), so `program-deps` complements `snek-standalone` cleanly in either landing order (rejected: creating separate wrapper program directories for every dual `lib.rt`+`main.rt` crate; rejected: relying solely on bundling `record` inside `snek`, which leaves `record` wired into downstream library dependency chains).
- ✅ Keep `rattle/snek_plan` and `rattle/snek_standing` unchanged because `snek_plan::crates::Crate` already takes an explicit per-crate `below` list computed by the host from the manifest, and verify full parity through `parity/tests/standing`.
- ✅ Prune redundant direct `deps` entries that are already implied transitively by another direct dependency AND never referenced by name in `src/`, `specs/`, `lemmas/`, or `proofs/` (keeping any dependency directly referenced by name even if also transitive), and reject invalid `program-deps` (unknown crate, cycle, duplicate of `deps`, or on a library-only crate with no `src/main.rt` / program role) in `Manifest::new`.

Implementation:

- **Extend `snek::manifest` for `program-deps` ([`snek/src/manifest.rs`](/snek/src/manifest.rs), [`snek/src/manifest/test.rs`](/snek/src/manifest/test.rs)):**
  - Add `#[serde(default, rename = "program-deps")] pub program_deps: Vec<String>` to `Entry`.
  - Distinguish library-only dependency walks from top-level program dependency walks:
    - When walking a crate `folder` as a **dependency** (`is_root == false`), traverse only `entry.deps`.
    - When walking `folder` as the **root** (`is_root == true`, for `chain`, `declared`, `below`, `answers`, and `check_uses`), traverse `entry.deps` **and** `entry.program_deps` (while every transitive dependency beneath it traverses only `deps`).
    - When `Host::read` ([`snek/src/main.rs`](/snek/src/main.rs)) or `parity/tests/standing/checkout.rs::fill` ([`parity/tests/standing/checkout.rs`](/parity/tests/standing/checkout.rs)) sets `it.below` for a non-final library crate `used`, call a library-only `manifest.library_below(folder)` helper so downstream libraries never inherit a dependency's `program-deps`.
  - Validate `program-deps` in `Manifest::new`: resolve external names, check `NoDep` and `Cycle`, reject duplicates already listed in `deps`, and reject `program-deps` on crates without `src/main.rt` (checked in `Host::read` / `Repo::manifest` or `Plan::add` where files are inspected).
  - Ensure `Sources::of` ([`snek/src/repo.rs`](/snek/src/repo.rs)) hashes a dependency's files using only its library chain (never pulling a library dependency's `program-deps` into a downstream program's `mir/sources.sha256`), and verify `settings()` hashes both `deps` and `program-deps` for the program itself.
  - Ensure `snek prove --tests` (`Mode::Tests`) uses only the library chain (`deps`, not `program-deps`), matching how `Plan::add` already strips `of_program` files for `Role::Tested`.
- **Move `record` to `program-deps` on dual `lib.rt`+`main.rt` crates and prune redundant unreferenced transitive `deps`:**
  - Move `"record"` from `deps` to `program-deps` in [`rattle/kuic_base/snek.toml`](/rattle/kuic_base/snek.toml), [`rattle/slab/snek.toml`](/rattle/slab/snek.toml), [`rattle/moq_mux_core/snek.toml`](/rattle/moq_mux_core/snek.toml), and [`rattle/moq_track/snek.toml`](/rattle/moq_track/snek.toml) (and any other dual crate where a dependency is referenced only in `of_program` modules).
  - Audit and remove the ~100 unreferenced transitive `deps` entries across `rattle/**/snek.toml` (e.g., `kuic_demux` listing `rangemap`/`moq_data`/`kio`/`kuic_base`/`kuic_fields`/`kuic_tokens` despite zero references in `src/` or `.antt`).
- **Refresh affected MIR metadata and verify ([`rattle/*/mir/sources.sha256`](/rattle)):**
  - Run `just mir --upload` for every affected kept program whose `sources.sha256` drops `record` or pruned deps (note: actual MIR proof theorems are unchanged where `record` was never imported by library code).
- **Verification (proven for Rattle crates; tested for `snek` manifest/planner):**
  - Add unit tests in `snek/src/manifest/test.rs` and `snek/src/plan/test.rs` verifying: `program-deps` appears in a dual crate's own program chain and `sources.sha256`, is absent from every downstream crate's `chain`/`below`/`contracts`/`verdict`/`sources.sha256`, is absent in `Mode::Tests`, and rejects cycles, missing deps, and duplicate `deps`/`program-deps`.
  - Confirm `snek list` for `kuic_endpoint`, `kuic_connection`, `kuic_buffer`, `moq_session`, and `worker` no longer includes `record`.
  - Run `just prove --check`, `cargo test -p parity`, `just test-prove`, and `just ci`.

## Hosts

- linux - requires Rattle on x86-64 Linux to re-prove affected programs, update `mir/sources.sha256`, and upload MIR
- x86_64

## Related

- [Split slab_store from slab and kuic_varint from kuic_base](/quest/m9/dag-and-conflicts/split-foundation-rattle-crates.md) - orthogonal foundation crate splits; both quests land cleanly in either order
