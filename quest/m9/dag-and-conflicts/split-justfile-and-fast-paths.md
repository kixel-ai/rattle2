# [S] Split justfile into domain modules and add scoped local fast-path recipes

## Goal

Eliminate the monolithic root [`justfile`](/justfile) merge-conflict hotspot (46 merge conflicts in the last 100 PRs) by splitting recipes into domain files under `just/*.just` via `just`'s `import` (preserving every existing top-level `just <recipe>` command), and close the missing local inner-loop fast paths (`just tv`, `just test-fast`, `just js-test`, `just wasmgc-test`, `just clippy`, `just emit`, `just fmt-check`, `just check-changed`, `just prove-changed`, plus crate/language selectors in `snek-ffi` and `ffi` test scripts) so localized edits never force full-repo verification during development.

Non-goals: changing `just ci`'s default full gate sweep (`quest test --tier gate --all`), relaxing any gate check matrix, or duplicating `[tests.emit]`/`[tests.format]` gate changes owned by [`cargo-lock-convoy-and-setup`](/quest/m9/ci-speedup/cargo-lock-convoy-and-setup.md).

## Plan

Decided 2026-12-25:
- ✅ Use `just`'s `import 'just/<domain>.just'` (supported in pinned `just 1.59.0`) rather than `mod` so every existing `just <recipe>` name stays 100% backwards-compatible for agents, hooks, scripts, and docs while parallel PRs touch separate domain files instead of colliding on one monolithic `justfile` (rejected: `mod`, which prefixes commands and breaks existing muscle memory/docs; rejected: keeping one monolithic `justfile`).
- ✅ Expose single-engine / single-crate fast paths strictly via explicit local recipes or opt-in env vars (`MIR2JS_ENGINE=node`, `MIR2WASMGC_FAST=1`) and CLI filters on `snek-ffi/test.sh`, `snek-ffi/libraries.sh`, and `ffi/test.sh`, keeping `just ci` on the full matrix (rejected: weakening gate CI).

Implementation:

- **Split root [`justfile`](/justfile) into domain `just/*.just` files:**
  - Keep root [`justfile`](/justfile) to `set shell`, `default`, `ci`, `fix`, and `import` directives (keeping `ci` directly in root `justfile` preserves [`.githooks/pre-push`](/.githooks/pre-push)'s `grep -Eq '^ci([[:space:]]|:)' justfile` check without breaking older checkouts):
    - `just/core.just` (`toolchain`, `check`, `check-changed`, `lookup`, `prove`, `prove-changed`, `status`, `explain`, `prune`, `migrate`, `mir`, `lines`, `upload`, `fetch`, `js`, `rs`, `on`)
    - `just/test.just` (`test`, `test-fast`, `miri`, `miri-cases`, `clippy`, `emit`, `fmt-check`, `test-prove`, `test-external`, `test-migrate`, `first-programs`, `mir2rs-corpus`, `mir2rs-third-party`, `third-party-prove`, `third-party-tests`)
    - `just/llvm.just` (`llvm`, `tv`, `c`, `platforms`, `android`, `llvm-bench`)
    - `just/ffi.just` (`snek-ffi-c`, `snek-ffi-libraries`, `snek-ffi-python`, `ffi-test`, `ffi-js`, `ffi-measure`, `snek-ffi-python-measure`, `ffi-bench`)
    - `just/web.just` (`js-test`, `wasmgc-test`, `js-bench`, `gc-bench`)
    - `just/parity.just` (`parity`, `record`, `drift`, `crypto-check`, `relay-test`, `comb`, `opus-range`, `moq`, `kongest`, `kuic-packets`, `track-js`, `msf-js`, `json-js`, `mux-tests`, `hls-export-tests`, `webrtc-lockstep`, `kodecs-syntax-streams`)
    - `just/bench.just` (`bench`, `rs-bench`, `rs-inspect`, `crypto-bench`, `relay-process`, `native-ffi-bench`, `native-relay-bench`, `thread-costs`, `snek-bench`, `worker-measure`, `size`, `flate-native`, `mir2wasm-bench`)
    - `just/spikes.just` (`bootstrap`, `mir2wasm`, `stdlib`, `stdlib32`, `stdlib32-programs`, `wait`, `hls`, `fanout`, `native-ffi`, `native-relay`, `lockdown`, `cancellation-sim`, `paths`, `route-algebra`, and any spike recipes merged on `main`)
  - Verify `just --list` still lists every pre-existing recipe with identical signatures and `[group(...)]` organization.
- **Add missing scoped local fast-path recipes:**
  - `just tv *crates`: builds `mir2llvm-tv` and runs `nix develop .#tv --command "${CARGO_TARGET_DIR:-target}/debug/mir2llvm-tv" {{ crates }}` (leveraging [`mir2llvm-tv/src/main.rs`](/mir2llvm-tv/src/main.rs)'s existing `[CRATE]...` CLI filter; add `just tv-unit *args` for `cargo test -p mir2llvm-tv`).
  - `just test-fast *crates`: runs `quest gate rattle/snek.sh test --target debug {{ crates }}` (single-target fast path).
  - `just js-test *args` and `just wasmgc-test *args`: runs scoped `cargo test -p mir2js` / `cargo test -p mir2wasmgc` with optional `MIR2JS_ENGINE=node` / `MIR2WASMGC_FAST=1` env support in [`mir2js/tests/run/mod.rs`](/mir2js/tests/run/mod.rs) and [`mir2wasmgc/tests/run/mod.rs`](/mir2wasmgc/tests/run/mod.rs) (defaulting to full Node+Bun+Chromium when unset so gate CI stays unchanged).
  - `just clippy *pkgs`: runs `cargo clippy --all-targets -- -D warnings` scoped to explicit `-p` packages, or when omitted, automatically resolves changed workspace packages from `git diff --name-only origin/main` (falling back to `--workspace` if root manifests changed).
  - `just emit *crates`: runs `snek rs emit` for specified crates (or all `[rs]` crates in parallel when omitted).
  - `just fmt-check *files`: checks formatting on changed files (or given paths) without copying the entire repo.
  - `just check-changed` and `just prove-changed`: derive touched Rattle crate names (by finding each changed file's owning `rattle/**/snek.toml` and taking its crate name without `/`, so `Host::chains` resolves each crate's own declared dependency chain cleanly) from `git diff --name-only origin/main -- rattle/` and run `rattle/snek.sh check <crates...>` / `rattle/snek.sh prove <crates...>` (using plain `snek prove`, which accepts both libraries and programs, rather than `snek prove --check --affected`, which clap rejects because `--affected` requires `--write`).
- **Add crate/language selectors to FFI test scripts:**
  - [`snek-ffi/test.sh`](/snek-ffi/test.sh): accept optional crate/target names (e.g. `boundary`, `slab`, `moq_wire`, `handles`, `messages`, `go`) matching [`snek-ffi/python/test.sh`](/snek-ffi/python/test.sh)'s selector convention, running all when omitted.
  - [`snek-ffi/libraries.sh`](/snek-ffi/libraries.sh): accept optional target names (`moq`, `sessions`, `python`), running all when omitted.
  - [`ffi/test.sh`](/ffi/test.sh): accept optional language names (`typescript`, `python`), running both when omitted.
- **Verification (tested, not proven):**
  - Run `just --list` and diff against pre-split recipe names to confirm zero missing or renamed recipes.
  - Exercise at least one scoped fast-path call per added recipe (`just tv rattle/varint`, `just test-fast varint`, `just clippy rattle-ir`, `just snek-ffi-c boundary`, `just snek-ffi-libraries sessions`, `just ffi-test python`, `just js-test varint`, `just wasmgc-test varint`).
  - Run `just ci` (including `shellcheck` in `[tests.lint]` and `treefmt` in `[tests.format]`).

## Related

- [Break Cargo and snek-ffi lock convoys with prebuilt snek setup and per-task target dirs](/quest/m9/ci-speedup/cargo-lock-convoy-and-setup.md) - complementary CI-level `emit`/`format` speedups
- [Speed up mir2js and mir2wasmgc test harnesses and fix Chromium timeout](/quest/m9/ci-speedup/mir2js-and-wasmgc-harness.md) - complementary full-matrix JS/WasmGC harness parallelism
