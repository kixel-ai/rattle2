# [S] Batch ARMv7 CI and eliminate duplicate snek builds across armv7.yml, rattle/snek.sh, and just recipes

## Goal

Eliminate redundant `snek` builds and per-push Raspberry Pi CI pile-ups, saving ~80–105 CPU-h/7d across `rattle/snek.sh` (1,469 runs, 133.8 CPU-h/7d, avg 48s) and ~33h/7d (~85–90%) of `ARMv7 native` runtime (171 runs, 38.3h/7d = 64.8% of all GitHub Actions run time):

1. **Batch [`.github/workflows/armv7.yml`](/.github/workflows/armv7.yml) and compile `snek` once with `mbx`:** replace per-push `cancel-in-progress: false` triggers (24+ runs/day queued back-to-back on one Raspberry Pi) with a scheduled cadence (every 6h + `workflow_dispatch`), add `jdx/mr-boxington-action` (`backend: local`, matching [`queue-build.yml`](/.github/workflows/queue-build.yml#L57-L87)), and compile `snek` once into `SNEK_BIN` before running `fetch` and `test --strict-targets --target armv7` instead of compiling `snek-core` (~13m) and `snek-noncore` (~7m) separately on every run.
2. **Share intermediate Cargo build artifacts in [`rattle/snek.sh`](/rattle/snek.sh) without colliding with a running gate's executables, and export `SNEK_BIN` once in multi-call scripts/recipes:** set `CARGO_BUILD_BUILD_DIR="$repo/.tmp/targets/setup"` in `rattle/snek.sh` (sharing all compiled `.rlib`/proc-macro intermediates with `quest.toml`'s `[setup.ffi-tools]` and `[setup.snek]`) while keeping final wrapper binaries in `.tmp/targets/snek-{core,noncore}` so a concurrent developer `just check` can never overwrite a running `just ci`'s `.tmp/targets/setup/.../snek` binary, and build/export `SNEK_BIN` once at the top of multi-call scripts ([`rattle/test_runner.sh`](/rattle/test_runner.sh), which calls `rattle/snek.sh` 20+ times!) and paired `toolchain` + command recipes in [`just/core.just`](/just/core.just).

Non-goals: dropping native ARMv7 testing on the Raspberry Pi, emulating ARMv7 with QEMU, overwriting `.tmp/targets/setup/{debug,ffi/debug}/snek` from developer commands while `just ci` runs, or allowing `rattle/snek.sh` to execute a stale binary after a source edit (every single-entry build remains Cargo-verified).

## Plan

Decided 2027-01-01 (orchestrator, `/quest-plan` CPU/CI audit):
- ✅ Move `.github/workflows/armv7.yml` from per-push `cancel-in-progress: false` to a 6-hour schedule + `workflow_dispatch` with single-binary `SNEK_BIN` + `mbx` caching, share `CARGO_BUILD_BUILD_DIR="$repo/.tmp/targets/setup"` in `rattle/snek.sh` while keeping its final binary paths separate from `quest.toml`'s setup binaries (preventing concurrent-gate clobbering), and export `SNEK_BIN` once in multi-call scripts (`rattle/test_runner.sh`, `just/core.just`) (rejected: running 171 back-to-back Pi builds/week compiling `snek` twice per run; sharing final binary paths with running `just ci` setup tasks; keeping 4 completely unshared `snek` build trees per worktree).

Verified baseline on `main`:
- Live `ARMv7 native` run `53154500833` (`2027-01-01T14:51:28Z -> 15:13:50Z`, 22.4m total): spent **13.5 minutes** compiling `snek` via `rattle/snek.sh fetch` (`.tmp/targets/snek-core`) and **7.3 minutes** compiling `snek` a second time via `rattle/snek.sh test` (`.tmp/targets/snek-noncore`), just to run **1 test** of `bit_loops` while 55 other crates were cached!
- [`.github/workflows/armv7.yml:4-40`](/.github/workflows/armv7.yml#L4-L40) triggers on every `push` to `main` across 27 path globs with `cancel-in-progress: false` and has no `mbx` setup step.
- [`rattle/snek.sh:17-27`](/rattle/snek.sh#L17-L27) builds into `.tmp/targets/snek-core` and `.tmp/targets/snek-noncore` without `CARGO_BUILD_BUILD_DIR`, duplicating all `opt-level=2/3` crate intermediates (`mir2llvm`, `rattle-lower`, `snek-ffi`, `clap`, `zstd`, `sha2`) already built by [`quest.toml:109-115,216`](/quest.toml#L109-L115) in `.tmp/targets/setup`.
- [`rattle/test_runner.sh`](/rattle/test_runner.sh#L15-L118) calls `rattle/snek.sh` 20+ times without setting `SNEK_BIN`, and [`just/core.just:10-77`](/just/core.just#L10-L77) pairs `: toolchain` (`rattle/snek.sh toolchain`) with a second `rattle/snek.sh <cmd>` call on every `just check`, `just prove`, `just mir`, `just status`, `just lines`, and `just upload`.

Implementation steps:

1. **Batch and single-build [`.github/workflows/armv7.yml`](/.github/workflows/armv7.yml):**
   - Replace `push: branches: [main]` with `schedule: - cron: '30 */6 * * *'` (4 runs/day, 28/week vs 171/week) plus `workflow_dispatch`, and keep `cancel-in-progress: false` on the scheduled group.
   - Add `mbx` setup steps matching [`.github/workflows/queue-build.yml:57-87`](/.github/workflows/queue-build.yml#L57-L87) (verifying `mbx` availability on `public-aarch32`, or guarding cleanly if `public-aarch32` lacks `mbx`).
   - Build `-p snek --bin snek` **once** into `.tmp/targets/setup` and export `SNEK_BIN="$PWD/.tmp/targets/setup/debug/snek"` before running `rattle/snek.sh fetch && exec rattle/snek.sh test --strict-targets --target armv7` (eliminating the double `snek-core` + `snek-noncore` build on the Pi).

2. **Share `CARGO_BUILD_BUILD_DIR` safely in [`rattle/snek.sh`](/rattle/snek.sh):**
   - When `CARGO_TARGET_DIR` is unset, set `CARGO_BUILD_BUILD_DIR="$repo/.tmp/targets/setup"` while keeping `--target-dir "$repo/.tmp/targets/snek-core"` and `--target-dir "$repo/.tmp/targets/snek-noncore"` separate from `quest.toml`'s `.tmp/targets/setup{/ffi}` artifact outputs. That shares compiled dependency/crate intermediates with `just ci` while ensuring a concurrent `just check` or `just prove` can never replace a running `just ci`'s `.tmp/targets/setup/.../snek` binary.

3. **Build `SNEK_BIN` once in multi-call scripts and paired `just` recipes:**
   - In [`rattle/test_runner.sh`](/rattle/test_runner.sh) (when `SNEK_BIN` is unset), build `snek` once via `CARGO_BUILD_BUILD_DIR="$PWD/.tmp/targets/setup" cargo build -q -p snek --no-default-features --features ffi,llvm --bin snek --target-dir .tmp/targets/snek-core` and export `SNEK_BIN` so its 20+ `rattle/snek.sh` invocations skip 19 redundant `cargo run` lock/stat cycles.
   - In [`just/core.just`](/just/core.just), avoid running two separate `cargo run` builds per `just check` / `just prove` / `just mir` / `just status` invocation (e.g. build once and export `SNEK_BIN` for both `toolchain` and the subcommand).
   - Run `just quest-paths` if any `quest.toml` input changes.

4. **Verification (proven vs SMT-validated vs tested):**
   - **Proven (64-bit Rattle MIR) / SMT-validated (`mir2llvm-tv`):** unchanged.
   - **Tested only:** `just lint` (`shellcheck` on `rattle/snek.sh` and `rattle/test_runner.sh`), `just quest-paths`, workflow YAML syntax check, a local `rattle/snek.sh status` + `just ci` confirming shared intermediates without clobbering `.tmp/targets/setup/.../snek`, and post-merge verification of a scheduled/`workflow_dispatch` `ARMv7 native` run.

## Related

- [Restore x86-64 nightly coverage, fix quest_paths bugs, and replace duplicated [frozen] allowlists](/quest/m9/fix-x86-nightly-coverage-and-quest-paths-hygiene.md) - if `armv7.yml` moves to scheduled-only here, its `armv7.yml` `push.paths` edit becomes unnecessary

## Hosts

- linux - verifies `rattle/snek.sh`, `rattle/test_runner.sh`, `just lint`, `just quest-paths`, and `just ci`
