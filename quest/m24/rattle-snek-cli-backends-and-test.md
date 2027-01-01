# [M] Wire rs, c, js, ffi, tv, release, build, run, and test into native-Rattle snek

## Goal

Wire all remaining `snek` subcommands into `rattle/snek_bin` — `rs` (`rattle/mir2rs`, preserving `crates.io` materialization & `verify-package`), `c` and `js` (`rattle/mir2llvm` + `rattle/snek_ts`), `ffi` (`rattle/snek_ffi` + `rattle/snek_release::ffi_publish`), `tv` (`rattle/mir2llvm_tv`), `release` (`rattle/snek_release`), `hosted_llvm` (generic `[foreign.hosted]` linking + typed CPU/feature profiles), `build` / `run` / `test` (both native-Rattle `--native` suites from [`native-rattle-workspace-workflow.md`](/quest/m24/native-rattle-workspace-workflow.md) and `mir2rs` Cargo/Miri/ASan/wasm32/armv7 target tests), and `bench` / `measure` / `oracle` — reaching 100% CLI flag and `--json` parity with Rust `snek`.

Non-goals: deleting Rust `snek` or switching CI/release workflows yet (done cleanly in [`self-host-bootstrap-and-retire-rust-snek.md`](/quest/m24/self-host-bootstrap-and-retire-rust-snek.md)), or rewriting fuzzers (split into [`rattle-fuzzers.md`](/quest/m24/rattle-fuzzers.md)).

## Plan

Implementation steps:

1. **Wire every backend, validator, FFI, and release crate into `rattle/snek_bin`:**
   - **`snek rs`:** connect `rattle/mir2rs` for `emit`, `materialize`, `verify-package`, and `bench`, computing a clean Rattle-source translator digest (`rattle/{mir2rs,rattle_ir,rattle_lower,snek_manifest}` + `mir2rs-rt`) so cache keys stay exact and fail-closed.
   - **`snek c`, `snek js`, & hosted executables:** connect `rattle/mir2llvm` and `rattle/snek_ts` for C/web compilation, generic `[foreign.hosted]` linking, typed CPU/feature selection, and `hosted_llvm::check_proven` authenticated `ProvedMir`/`ConditionalMir` promotion.
   - **`snek ffi` & `snek release`:** connect `rattle/snek_ffi` (`c`, `cpp`, `go`, `swift`, `python`, `kotlin`, `node`, `pack`) and `rattle/snek_release` (`release {plan, bump, publish}` and `ffi publish`).
   - **`snek tv`:** connect `rattle/mir2llvm_tv` (optional build flag or subcommand matching Rust `snek tv`).
   - **`snek build`, `snek run`, `snek test`, & `snek bench`:** port native-Rattle `build`/`run`/`test --native`/`bench` alongside Rust-target `test` (for verifying materialized `crates.io` crates) and `measure`/`record`/`oracle` helpers.
2. **Full CLI parity verification (proven vs SMT-validated vs tested):**
   - **Proven (64-bit Rattle MIR, conditional):** `rattle/snek_bin` proves memory-safe and panic-free on 64-bit MIR via `rattle verdict --mir` conditional on hosted runtime axioms.
   - **SMT-validated (`mir2llvm-tv`):** `snek tv` validates covered permanent crates identically through `rattle/mir2llvm_tv`.
   - **Tested only:**
     - Keep `--bootstrap-runner` strictly restricted to the `snek_runner` crate chain (never expanding the bootstrap exception to arbitrary crates) and migrate the four scripts that currently rely on `--unsafe-rust-runner` onto clean test paths (selecting the right invocation per binary while both Rust `snek` and `rattle/snek_bin` exist):
       - [`snek/tests/standalone.sh`](/snek/tests/standalone.sh) (`:380`): verify `status` via the installed/bootstrapped runner (plus a negative control confirming `--bootstrap-runner` refuses unrelated crates) instead of querying an unrelated crate through an override.
       - [`snek/scale.py`](/snek/scale.py) (`:60-69`): drive whole-workspace synthetic status benchmarks through a dedicated test-only benchmark harness (`snek_bin` scale harness / runner stub) rather than weakening `--bootstrap-runner`.
       - [`snek/tests/artifacts.py`](/snek/tests/artifacts.py) (`:131-151`): test fake-compiler/offline-fetch refusal with a dedicated `--runner` stub or offline test path instead of bypassing runner installation with `--bootstrap-runner`.
       - [`rattle/test_runner.sh`](/rattle/test_runner.sh): port away from `cargo build -p snek` and `--unsafe-rust-runner`, keep tamper-rejection, isolation, and empty-cache bootstrap checks running on all three proving hosts (`x86_64-linux`, `aarch64-linux`, `aarch64-darwin`), and gate `x86_64-linux: tested (Rattle ...)` native-vs-hosted assertions strictly to `x86_64-linux`.
     - Run side-by-side CLI parity suite comparing `rattle/snek_bin` against Rust `snek` on `rs emit`, `rs materialize`, `rs verify-package`, `c`, `js`, `ffi`, `ffi pack`, `tv`, `release plan`, `build`, `build --hosted --from-mir`, `run`, `test --native`, `bench`, and `prove --hosted`, plus full [`rattle/test.sh`](/rattle/test.sh) and [`snek/tests/standalone.sh`](/snek/tests/standalone.sh) across `x86_64-linux`, `aarch64-linux`, and `aarch64-darwin`.
     - Run side-by-side Windows CLI parity comparing `rattle/snek_bin` (`snek.exe`, built via [`hosted-windows-x64-runtime.md`](/quest/m24/hosted-windows-x64-runtime.md)) against Rust `snek.exe` on `x86_64-windows` for every supported Windows command (`fetch`, `build --hosted --from-mir`, `rs emit`, `rs materialize`, `rs verify-package`, `c`, `js`, `ffi`, `release plan`, `status`, `explain`, `list`, `inspect`, and explicit refusal of `prove`/`check`) while Rust `snek.exe` is still present as the baseline.
     - Run `just fix`, `just docs`, and `nix develop --command quest gate just ci`.

## Required

- [Add native Rattle workspace workflow (snek build, snek run, snek test --native)](/quest/m24/native-rattle-workspace-workflow.md) - establishes the `build`, `run`, and `test --native` baseline in Rust `snek` for CLI parity
- [Build native-Rattle snek CLI core (proving, store, toolchain, sandbox)](/quest/m24/rattle-snek-cli-proving-and-store.md) - provides `rattle/snek_bin` core
- [Port mir2rs to proven native Rattle (preserving crates.io publication)](/quest/m24/rattle-mir2rs.md) - provides `rattle/mir2rs`
- [Port mir2llvm tool, ThinLTO, and hosted build driver to native Rattle](/quest/m24/rattle-mir2llvm-driver.md) - provides `rattle/mir2llvm`
- [Port mir2llvm-tv SMT translation validator to native Rattle](/quest/m24/rattle-mir2llvm-tv.md) - provides `rattle/mir2llvm_tv`
- [Port snek-ffi Python/Kotlin/Node generators and snek ffi pack to native Rattle](/quest/m24/rattle-snek-ffi-py-kt-node-pack.md) - provides `rattle/snek_ffi`
- [Port snek-release and snek ffi publish to native Rattle](/quest/m24/rattle-snek-release.md) - provides `rattle/snek_release`
- [Add Windows x86-64 hosted runtime to mir2llvm](/quest/m24/hosted-windows-x64-runtime.md) - enables side-by-side Windows `snek.exe` CLI parity before Rust `snek` is deleted

## Related

- [Verify stage-1 == stage-2 self-hosting bootstrap and retire Rust snek](/quest/m24/self-host-bootstrap-and-retire-rust-snek.md) - final cutover and Rust deletion

## Hosts

- linux - proves `rattle/snek_bin`, runs full end-to-end parity across x86-64 + ARM64, and runs `just ci`
- macos - verifies Apple Silicon end-to-end CLI parity
- windows - runs side-by-side Windows `snek.exe` CLI parity against Rust `snek.exe` before deletion
- x86_64
- aarch64
