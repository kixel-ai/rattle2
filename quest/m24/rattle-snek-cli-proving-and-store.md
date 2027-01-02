# [M] Build native-Rattle snek CLI core (proving, store, toolchain, sandbox)

## Goal

Build the native-Rattle `snek` host CLI core (`rattle/snek_bin`, compiled via hosted `mir2llvm` across `x86_64-linux`, `aarch64-linux`, `aarch64-darwin`, and `x86_64-windows` because it uses `std::process::Command`) covering repository discovery, external/upstream git pins, content-addressed step & MIR store, hardened HTTPS/R2 `curl` transfer, `toolchain` + auto-managed LLVM/Binaryen `tools_bundle`, isolated `sandbox` staging & process supervision, and the core proving/inspection commands (`prove`, `check`, `status`, `explain`, `fetch`, `upload`, `toolchain`, `cache`, `fmt`, `lookup`, `audit`, `init`, `lines`, `inspect`, `list`). Keep the separate [`rattle/snek_runner`](/rattle/snek_runner) child process as the certificate-checking decider on **all three proving hosts** (`x86_64-linux` via verified `x86-model`, `aarch64-linux` and `aarch64-darwin` via hosted `mir2llvm`, preserving one uniform process/fd boundary and zero compilation-tier downgrade on `x86_64-linux`), bootstrapped on an empty runner cache via `snek toolchain` / `--bootstrap-runner`, while retiring the duplicate Rust decider logic by porting the planner/transport and sharing [`rattle/snek_key`](/rattle/snek_key)–[`rattle/snek_standing`](/rattle/snek_standing) directly.

Non-goals: wiring backend/release/test commands (`rs`, `c`, `js`, `ffi`, `tv`, `release`, `build`, `run`, `bench`, `test` — split into [`rattle-snek-cli-backends-and-test.md`](/quest/m24/rattle-snek-cli-backends-and-test.md)), deleting Rust `snek` yet (Wave 5), or collapsing `snek_runner` into the `snek_bin` process.

## Plan

Verified baseline on `main`:
- Today [`snek/src/`](/snek/src) (97 prod files, 38,606 LOC) maintains 4,588 LOC of Rust proof planning/replay/IPC (`plan.rs`, `session.rs`, `ledger.rs`, `runner.rs`) talking to a separate `rattle/snek_runner` binary that re-verifies every step against the 6 proven kernel crates (`snek_key..snek_standing`), plus `rattle/snek_runner/process.c` (6 C axioms).
- Decided 2027-01-01 (maintainer): keep a separate `rattle/snek_runner` child process on all three proving hosts (`x86_64-linux` compiled via verified `x86-model`, `aarch64-linux` and `aarch64-darwin` compiled via hosted `mir2llvm`), giving one uniform code path and OS process/fd isolation boundary between HTTP/archive/CLI code and certificate verification across all proving hosts, while using `rattle/snek_bin`'s in-process `snek_key..snek_standing` solely for cold-cache `snek toolchain` / `--bootstrap-runner` runner bootstrapping.

Implementation steps:

1. **Core host modules in `rattle/snek_bin`:**
   - **Repo, manifest, & CLI:** use `rattle/snek_cli` and `rattle/snek_manifest` for root/crate discovery, `--json` output, and one shared isolated `git` helper (`external`, `upstream`, `toolchain`, `init`).
   - **Store, cache, & HTTP:** port content-addressed step/MIR store (using `rattle/sha256`, `rattle/snek_zstd`, `rattle/snek_archive`, `File::lock` advisory locks, atomic settle + freeze/thaw dir helper, `snek cache prune`/`verify`), hardened `curl` HTTPS/R2 transfer (`fetch`, `upload`, `toolchain`, `tools_bundle` auto-fetch), and `seen` file-stamp fast path.
   - **Planner, separate `snek_runner` transport, & cold-cache runner bootstrap:** port the planner, store service, and runner transport protocol into `rattle/snek_bin`, linking `snek_key`, `snek_ledger`, `snek_plan`, `snek_schedule`, `snek_builds`, and `snek_standing` directly (retiring the duplicate Rust decider while keeping the planner/transport uniformly across all three proving hosts). Wire runner-specific hosted `mir2llvm` building (via `rattle/mir2llvm`) into `snek toolchain` so cold-cache bootstrapping works on ARM64 Linux and macOS as well as x86-64 Linux, and ensure `rattle/snek_runner/process.c` builds cleanly on Darwin (guarding/replacing Linux-only `execvpe` and `memfd_create` at lines 186 and 216 with portable `execve`/pipe equivalents if not already completed in `m12`). On `x86_64-linux`, `aarch64-linux`, and `aarch64-darwin`, ordinary `prove`/`check`/`status`/`--write`/`--upload` commands delegate certificate verification to the separate [`rattle/snek_runner`](/rattle/snek_runner) child process (compiled via verified `x86-model` on `x86_64-linux` and hosted `mir2llvm` on `aarch64-linux`/`aarch64-darwin`, keeping `--runner PATH` and `process.c` intact). When `~/.cache/snek/runners/` is empty or a compiler/stdlib/runner-source change alters the runner key, `snek toolchain` (and explicit `--bootstrap-runner`, strictly restricted to the `snek_runner` crate chain — refusing unrelated crates, **tested only** via hosted `mir2llvm`, separate bootstrap receipts, and refusing `--write`/`--upload`) uses `rattle/snek_bin`'s in-process `snek_key..snek_standing` decider solely to prove and link the fresh `snek_runner` binary. Keep `--no-cache`, `--recheck`, `--write`, `--upload`, `--check`, `--only`, `--o3`, `--notes`, `--no-fallback`, `--unproved`, `--foreign`, `--image`, `--axiom`, `--runner`, `--bootstrap-runner`, and `explain` behavior intact.
   - **Developer & audit commands:** port `fmt` (invoking bundled `rattle_format` + `antt`), `lookup`, `audit` (compiler `--weak-contracts`/`contract-list` + `Allows.antt` checks), `init`, `lines`, `inspect`, and `list`, and carry forward the verified embedded `SNEK_WORKER_DIGEST` worker-isolation design from [`decouple-worker-digest-from-snek-binary.md`](/quest/m9/decouple-worker-digest-from-snek-binary.md) so self-hosted edits do not invalidate all non-proof worker steps.
   - **Port negative-control & runner-tamper tests:** port the planner/runner tamper tests (`snek/src/runner/test.rs`, `snek/src/sandbox/test.rs`, `snek/src/store/test.rs`, `snek/src/manifest/test.rs`) into native Rattle `#[test]` / shell suites so deleting Rust `snek` loses zero tampered-plan or corrupt-cache negative controls.
2. **Differential & tampered-input verification (proven vs tested):**
   - **Proven (64-bit Rattle MIR + verified `x86-model` on `x86_64-linux`):** `snek_key..snek_standing` remain proved unconditionally (`nothing_is_stale`, `nothing_else_is_read`, `Covers`), and on `x86_64-linux` `rattle/snek_runner` remains compiled by verified `x86-model` conditional on `snek_runner.verdict.axioms`; `rattle/snek_bin` (including its cold-cache `--bootstrap-runner` / `snek toolchain` bootstrap path) and ARM64/macOS hosted `rattle/snek_runner` prove 64-bit MIR memory safety conditional on hosted runtime axioms via `rattle verdict --mir`, while their `mir2llvm` hosted lowering is **tested only**.
   - **Tested only:**
     - Assert byte-for-byte identical `status --json`, `list`, `inspect`, `explain`, `lookup`, and `audit --json` outputs against Rust `snek` across all in-repo crates.
     - Run proving/store/runner checks (`snek prove`, `snek check`, `snek fetch`, `snek toolchain` from an empty `~/.cache/snek/runners/` directory confirming cold-cache `snek_runner` bootstrap on all three proving hosts + `--bootstrap-runner` refusal of `--write`/`--upload`, [`rattle/test_external.sh`](/rattle/test_external.sh), [`rattle/test_library.sh`](/rattle/test_library.sh), and tampered-plan/corrupt-stdlib/corrupt-cache negative controls) on `x86_64-linux`, `aarch64-linux`, and `aarch64-darwin` (full `rattle/test.sh` and `snek/tests/standalone.sh`, which invoke `rs emit`, `ffi`, and ARM64 hosted executables, run in [`rattle-snek-cli-backends-and-test.md`](/quest/m24/rattle-snek-cli-backends-and-test.md)).
     - Benchmark 500-crate warm/cold `status --json` latency against Rust `snek` + `snek_runner` (`scale.py`) and verify no regression.
     - Run `just fix`, `just docs`, and `nix develop --command quest gate just ci`.

## Required

- [Port snek-manifest and build proven snek_cli parser in native Rattle](/quest/m24/rattle-snek-manifest-and-cli-core.md) - provides `rattle/snek_manifest` and `rattle/snek_cli`
- [Port mir2llvm tool, ThinLTO, and hosted build driver to native Rattle](/quest/m24/rattle-mir2llvm-driver.md) - provides hosted `mir2llvm` building so `snek toolchain` can bootstrap and link ARM64 Linux and macOS `snek_runner` binaries on an empty runner cache
- [Expand mir2llvm hosted runtime syscall parity and portable Command on Linux and macOS](/quest/m24/hosted-syscall-parity-and-portable-command.md) - provides portable `std::fs` (`flock`, `chmod`, `symlink`), `std::env`, `std::signal`, and `std::process::Command`
- [Add standalone snek audit for compiler weak-contract checks and spec-freeze diffs](/quest/m12/snek-audit-compiler-contracts.md) - establishes the compiler-backed `snek audit` (`--weak-contracts`/`contract-list`) contract ported here

## Related

- [Consolidate duplicated core snek/src and mir2rs plumbing](/quest/m12/consolidate-snek-core-plumbing.md) - mirror its clean single-helper `git`/`freeze-thaw`/`library.toml` design from day one
- [Wire rs, c, js, ffi, tv, release, build, run, and test into native-Rattle snek](/quest/m24/rattle-snek-cli-backends-and-test.md) - completes all remaining CLI subcommands on `rattle/snek_bin`

## Hosts

- linux - proves `rattle/snek_bin`, runs `test.sh`/`test_external.sh`/`test_library.sh`/`standalone.sh` and `scale.py` on x86-64 + ARM64, and runs `just ci`
- macos - verifies Apple Silicon proving, staging, freeze/thaw, and `status` parity
- x86_64
- aarch64
