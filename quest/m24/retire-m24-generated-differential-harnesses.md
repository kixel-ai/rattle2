# [S] Retire Wave 1 m24 generated/ differential harnesses onto native Rattle runners

## Goal

Convert the Wave 1 `m24` differential test and benchmark harnesses (`snek_json`, `snek_toml`, `snek_zstd`, `snek_archive`, `snek_manifest`, `snek_cli`) off checked-in `generated/*` `mir2rs` Cargo crates onto native Rattle binaries invoked via `snek build` / `snek run` / `snek test --native` (while keeping external Rust oracle comparisons against `serde_json`, `toml`, `toml_edit`, `zstd`/`ruzstd`, `tar`, `zip`, `flate2`, `base64`, `roxmltree`, `semver`, `sha1` — including `generated/snek_archive/tests/containers.rs` path/link refusal cases — and `snek-manifest` plus Swole benchmarks intact) so `m24` stops multiplying checked-in `generated/` Cargo crates across Waves 2–4.

Non-goals: deleting permanent `crates.io` `mir2rs` fixture crates in `generated/` (`spike`, `varint`, `boundary`, `views`, `mir2rs_portability`, `wire_simd`, `fir`, `bit_loops`, `lock_free`, `mir2llvm_wide`, `mir2llvm_wasm_rt`), or dropping `mir2llvm-tv` coverage on `snek_*` crates.

## Plan

Decided 2027-01-02 (Orchestrator, `/quest-plan` PR audit + `--role advice`):
- ✅ Wait until Wave 0 (`snek build`/`run`/`test --native`) and Wave 1 (`#981`, `#990`) land, then convert all six Wave 1 `generated/snek_*` harnesses together in one clean `[S]` quest instead of leaving `snek_json`/`snek_toml` without oracles or colliding with `#981`/`#990` (rejected: deleting `generated/snek_{json,toml}` immediately before a stdin/stdout native harness and Wave 0 workflow exist; keeping 18+ checked-in `generated/*` Cargo crates through all of `m24`).

Note: under the settled 2027-01-02 per-crate cutover decision ([`quest/m24/README.md`](/quest/m24/README.md)), `snek-ts` cuts over via committed zero-`build-dep` `snek rs emit --out` `.rs` directly inside `snek-ts/` (not `generated/`), so this quest cleanly retires all pure test-only Wave 1 `generated/snek_*` differential harnesses.

Implementation steps:

1. Give the Wave 1 `rattle/snek_*` crates lightweight stdin/stdout (or test-harness) binary entrypoints runnable via `snek build` / `snek run` / `snek test --native` (without adding I/O to the pure zero-syscall library crates, keeping `Allows.antt` unchanged).
2. Migrate the `serde_json` / `toml` / `toml_edit` / `zstd` / `ruzstd` / `tar` / `zip` / `flate2` / `base64` / `roxmltree` / `semver` / `sha1` / `snek-manifest` differential test oracles (including `generated/snek_archive/tests/containers.rs` path-traversal and link refusal vectors) and Swole benchmarks to invoke the native `mir2llvm` (and x86-64 `x86-model`) binaries directly instead of depending on `generated/snek_*`.
3. Delete `generated/snek_{json,toml,zstd,archive,manifest,cli}` (unless actively consumed by Rust `snek` under a per-crate cutover decision), update `Cargo.toml`, `quest.toml`, and `quest/m24/README.md` with the zero-`generated/` differential harness pattern for Waves 2–4.
4. **Verification (proven vs SMT-validated vs tested):**
   - **Proven (64-bit Rattle MIR) / SMT-validated (`mir2llvm-tv`):** unchanged (all Wave 1 crates keep `Allows.antt`, `Guarantee.antt`, and `mir2llvm-tv/coverage.toml` coverage).
   - **Tested only:** verify every differential oracle vector and benchmark still passes via the native runner, run `just quest-paths`, `just docs`, `just fix`, and `nix develop --command just ci`.

## Required

- [Add native Rattle workspace workflow (snek build, snek run, snek test --native)](/quest/m24/native-rattle-workspace-workflow.md) - provides `snek build`/`run`/`test --native` for running native Rattle harnesses without Cargo wrappers
- [Port snek-manifest and build proven snek_cli parser in native Rattle](/quest/m24/rattle-snek-manifest-and-cli-core.md) - lands the remaining Wave 1 manifest/CLI harnesses ([PR #990](https://github.com/kixel-ai/snek/pull/990); `snek_zstd`/`snek_archive` already landed in [PR #981](https://github.com/kixel-ai/snek/pull/981))

## Related

- [Prove termination (#![total]), add TOML limits/spans, and tighten JSON escapes in snek_json and snek_toml](/quest/m24/harden-snek-json-and-toml.md) - hardens `snek_json` and `snek_toml` ahead of Wave 2

## Hosts

- linux - builds and tests native Rattle differential harnesses across x86-64 and ARM64 and runs `just ci`
- macos - verifies Apple Silicon hosted native harness execution
- x86_64
- aarch64
