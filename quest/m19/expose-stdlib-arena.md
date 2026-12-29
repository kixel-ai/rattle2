# [M] Expose Rattle's library/arena as an always-available stdlib crate

## Goal

Prove and bundle `rattle/library/arena` (`--sliced`, `needs_type_depth = 1`) in `snek`'s per-arch `stdlib` tarballs and wire it through `snek`, proven `rattle/snek_plan`/`rattle/snek_builds`/`rattle/snek_standing`/`rattle/snek_runner`, and `mir2rs`/`rattle-ir`/`rattle-lower` as an always-available stdlib crate alongside `core`/`std` (reserving crate name `"arena"`), unblocking downstream heterogeneous per-frame/per-slice and per-batch/per-query scratch arenas in `moq-dev/kodecs` (`kodecs-srt`, `kodecs-h264`, `kodecs_h265`) and `moq-dev/metrics` (`metrics_wire`, `metrics_prom`, `metrics_otlp`, `metrics_store`, `metrics_promql`, `metrics_server`) with verified `mir2rs`/`mir2llvm`/`wasm32` parity and `limited_to no_effects` coverage.

Non-goals: exposing `rattle/library/bump` (which calls `core::operations::map_pages` refused by `mir2rs`, `mir2llvm` FFI, and `wasm32`, never frees pages, and has zero consumers), adding an opt-in per-crate `snek.toml` stdlib declaration mechanism, or extending Rattle's 64-bit MIR proof to 32-bit `wasm32`.

## Plan

Decided 2026-12-28 (maintainer, `/quest-import` for [`#661`](https://github.com/kixel-ai/snek/issues/661)):
- ✅ Expose `rattle/library/arena` ONLY (drop `library/bump`) as an always-available stdlib crate alongside `core`/`std`, reserving crate name `"arena"` (rejected: exposing `library/bump`, which calls `map_pages` refused by `mir2rs`/`mir2llvm` FFI/`wasm32`, never frees pages, and has zero consumers; opt-in `snek.toml` stdlib declaration; closing #661).

Technical notes and downstream consumers verified against [`#661`](https://github.com/kixel-ai/snek/issues/661), pinned Rattle, and `snek`:
- **Downstream consumers ([`#661`](https://github.com/kixel-ai/snek/issues/661)):**
  - `moq-dev/kodecs`: heterogeneous per-slice / per-frame / per-page transient allocation sites (`kodecs-srt/src/ring.rt` 64-slot receive pages, `kodecs-h264` per-slice `Receiving::rbsp` / `SliceHeader` weight & modification vectors and per-frame encoder scratch, and `kodecs_h265` fallback parameter-set / WPP tile entry scratch) where a single reused homogeneous `Vec` does not cover heterogeneous scratch without duplicating allocator machinery.
  - `moq-dev/metrics`: per-batch decode scratch (`metrics_wire`, `metrics_prom`, `metrics_otlp`) and per-query execution scratch (`metrics_store`, `metrics_promql`, `metrics_server`), using bounded `arena::Arena` with O(1) `reset()` and `limited_to no_effects` to enforce a hard proven per-batch/per-query memory ceiling without global heap churn or fragmentation.
  - Note: for a single homogeneous scratch `Vec`, [`rattle/GUIDE.md`](/rattle/GUIDE.md#memory) already measures a reused `Vec::clear()` as faster than `arena::local::Arena`; `arena` specifically serves heterogeneous and bounded per-batch/per-query arenas.
- `library/arena` depends only on `core`, uses `needs_type_depth = 1`, and is proved `--sliced` in upstream Bazel.
- `library/arena/src/lib.rt` and `library/arena` contain symlinks into `library/third_party/rust/{COPYRIGHT,LICENSE-APACHE,LICENSE-MIT}` (and any symlinked source files); `rattle/steps.py` must dereference symlinks when staging/bundling `arena` if the sandbox rejects symlink traversal, and `copy_licenses()` ([`rattle/steps.py`](/rattle/steps.py#L216-L224)) must copy those license notices into `STDLIB / "licenses"`.
- `arena::Arena` (`&Bump`) proves `limited_to no_effects` and uses pointer `atomic_load`/`compare_exchange` (already supported by `mir2rs`, `mir2llvm`, and `wasm32`, where pointer width is 4 bytes); `arena::local::Arena` uses `Cell` only (`#[total]`, zero atomics).

Implementation steps (all stdlib sites verified on `main`):

1. **Prove and bundle `arena` in [`rattle/steps.py`](/rattle/steps.py):**
   - Add `add("arena", "core", depth=1)` to `standard_library()` ([`rattle/steps.py`](/rattle/steps.py#L65-L83)) so `make_stdlib()` proves `arena.{rti,rtc,rtb,rtg,contracts,theorem,typing}` (`--sliced`) into `/stdlib/crates/` (handling `library/arena`'s symlinked files cleanly inside the sandbox).
   - Extend `copy_licenses()` ([`rattle/steps.py`](/rattle/steps.py#L216-L224)) to copy `library/third_party/rust/{COPYRIGHT,LICENSE-APACHE,LICENSE-MIT}` into `STDLIB / "licenses/rust"` (or equivalent subdirectory).

2. **Wire `arena` through `snek` Rust planner, manifest, and sandbox:**
   - [`snek/src/manifest.rs`](/snek/src/manifest.rs#L20-L28): add `("arena", &["core"])` to `LIBRARY` (now 8 entries); `check_name` ([`L705-L715`](/snek/src/manifest.rs#L705-L715)) automatically rejects any user crate named `"arena"`.
   - [`snek/src/plan.rs`](/snek/src/plan.rs):
     - Fix `library()` ([`L560`](/snek/src/plan.rs#L560)): it currently walks **only** transitive dependencies of `"std"` (`visit("std", &mut found)`), which would silently omit `"arena"`! Visit every entry in `LIBRARY` (in deterministic topological order matching `snek_plan` exactly).
     - Update `source_words()` ([`L2222`](/snek/src/plan.rs#L2222)) and `Plan::build()` ([`L2153`](/snek/src/plan.rs#L2153)) from `["core", "std"]` to `["core", "std", "arena"]` so user crates resolve `arena::*` without extra manifest boilerplate.
   - [`snek/src/sandbox/tool.rs`](/snek/src/sandbox/tool.rs#L48): include `arena` in `const LIBRARY` (matching `LIBRARY` order).

3. **Update proven Rattle kernel crates (`rattle/snek_plan`, `rattle/snek_builds`, `rattle/snek_standing`, `rattle/snek_runner`) and unproved Rattle helpers:**
   - [`rattle/snek_plan/src/steps.rt`](/rattle/snek_plan/src/steps.rt#L68-L75) + [`L148-L195`](/rattle/snek_plan/src/steps.rt#L148-L195) (`ARENA`, `ALL_OF_LIBRARY`, `library`, `library_theorems`, `interfaces`) and [`rattle/snek_plan/specs/Steps.antt`](/rattle/snek_plan/specs/Steps.antt#L27-L116).
   - [`rattle/snek_plan/src/covers.rt`](/rattle/snek_plan/src/covers.rt#L434) (`is_of_library`) and [`rattle/snek_plan/specs/Plans.antt`](/rattle/snek_plan/specs/Plans.antt#L108-L112).
   - [`rattle/snek_plan/cases.py`](/rattle/snek_plan/cases.py#L11) (`LIBRARY` and [`L77`](/rattle/snek_plan/cases.py#L77) `("core", "std", "arena")`).
   - [`rattle/snek_builds/src/words.rt`](/rattle/snek_builds/src/words.rt#L134) (`in_order()`), [`rattle/snek_builds/src/programs.rt`](/rattle/snek_builds/src/programs.rt#L84) (`build()`), [`rattle/snek_builds/src/foreign.rt`](/rattle/snek_builds/src/foreign.rt#L68) (`library_bodies`), and [`rattle/snek_builds/specs/Foreign.antt`](/rattle/snek_builds/specs/Foreign.antt#L51-L67).
   - [`rattle/lines/src/main.rt`](/rattle/lines/src/main.rt#L34): add `"arena"` to `const LIBRARY` so `marks()` (`set_may_be_library` at [`L108`](/rattle/lines/src/main.rt#L108)) treats `arena` as a library crate.
   - [`rattle/corpus/answers.py`](/rattle/corpus/answers.py#L27): add `"arena"` to `BUNDLED`.
   - Re-prove `snek_plan`, `snek_builds`, `snek_standing`, and `snek_runner` via `just prove` / `just mir --upload` (using `SNEK_RUNNER=rust` during proof iteration per [`rattle/snek_runner/README.md`](/rattle/snek_runner/README.md)).

4. **Update downstream translators, test/bench scripts, and agent docs:**
   - [`rattle-ir/src/surface.rs`](/rattle-ir/src/surface.rs#L249): add `"arena"` to `const LIBRARY`.
   - [`rattle-lower/src/safe.rs`](/rattle-lower/src/safe.rs#L22): add `"arena"` to `const LIBRARY`.
   - [`mir2rs/src/boundary.rs`](/mir2rs/src/boundary.rs#L20): add `"arena"` to `const LIBRARY`.
   - [`mir2llvm/bench/bench.py`](/mir2llvm/bench/bench.py#L266), [`L272-L280`](/mir2llvm/bench/bench.py#L272-L280), and [`L300`](/mir2llvm/bench/bench.py#L300): add `"arena": ["core"]` to `LIBRARY` and include `"arena"` alongside `"core", "std"` in both `with_rattle` and the hosted package builder.
   - [`mir2llvm/tests/hosted/generate.sh`](/mir2llvm/tests/hosted/generate.sh#L13-L16): add `arena` to `--library-crates` and its `.rti`/`.rtc`/`.rtb` inputs.
   - Update [`rattle/GUIDE.md`](/rattle/GUIDE.md#memory) and [`.agents/skills/rattle/references/features.md`](/.agents/skills/rattle/references/features.md) to reflect that `arena` (`arena::Arena` / `arena::local::Arena`) is now an always-available stdlib crate (and reserved crate name), removing the stale `cp -RL` / local-crate instructions while keeping `bump::PerThread` noted as unbundled.

5. **Rebuild per-arch `stdlib` bundles and refresh hashes:**
   - Rebuild and upload `stdlib-<sha>.tar.zst` for `x86_64-linux` and `aarch64-linux` (and `aarch64-darwin` if [`/quest/m19/macos-arm64-proving.md`](/quest/m19/macos-arm64-proving.md) has already landed).
   - Update `[rattle.hosts]` `stdlib` hashes in [`snek.toml`](/snek.toml) and refresh committed `mir/sources.sha256` across affected crates ([`snek/src/repo.rs`](/snek/src/repo.rs#L829) hashes every host's `stdlib` digest into `sources.sha256`).
   - Coordinate stdlib bundle rebuilds if [`/quest/m19/wire-antt-solver-in-stdlib.md`](/quest/m19/wire-antt-solver-in-stdlib.md) or [`/quest/m9/snek-fmt-rattle-and-antt.md`](/quest/m9/snek-fmt-rattle-and-antt.md) is landing in parallel.

6. **Verification (proven vs tested):**
   - **Proven (64-bit Rattle MIR):**
     - `library/arena` pre-proved `--sliced` by pinned Rattle inside `stdlib.tar.zst`.
     - Re-proved `rattle/snek_plan`, `rattle/snek_builds`, `rattle/snek_standing`, and `rattle/snek_runner` (conditional on its 6 C axioms).
     - Small exercise crate (or test fixture in `rattle/boundary` / dedicated test crate) proving `limited_to no_effects` using both `arena::Arena` and `arena::local::Arena`.
   - **Tested only:**
     - Differential parity of `arena::Arena` and `arena::local::Arena` across `mir2rs` (including Miri), `mir2llvm`, and `wasm32` (exercising 4-byte pointer atomics on `wasm32`).
     - Negative manifest/planner tests confirming a user crate named `arena` is rejected in both `snek/src/manifest.rs` and `rattle/snek_plan`.
     - `rattle/test_runner.sh` and full `just ci` on `x86_64-linux` and `aarch64-linux`.

## Closes

- https://github.com/kixel-ai/snek/issues/661

## Related

- [Wire antt/lib/solver into snek stdlib bundle after kixel-ai/rattle#89](/quest/m19/wire-antt-solver-in-stdlib.md) - also rebuilds per-arch `stdlib` tarballs
- [Add snek fmt wrapping Rattle's tools/format and antt fmt](/quest/m9/snek-fmt-rattle-and-antt.md) - also updates `stdlib` tarballs
- [Enable native aarch64-darwin proving on macOS via mir2llvm](/quest/m19/macos-arm64-proving.md) - include `arena` in the Darwin `stdlib` bundle if already pinned

## Hosts

- linux
- x86_64 - rebuilds/uploads `x86_64-linux` `stdlib.tar.zst`, proves `snek_plan`/`snek_builds`/`snek_runner`, and runs `just ci`
- aarch64 - rebuilds/uploads `aarch64-linux` `stdlib.tar.zst` and runs `just ci`
