# [M] Verify stage-1 == stage-2 self-hosting bootstrap and retire Rust snek

## Goal

Cut `kixel-ai/snek` cleanly onto its self-hosted native-Rattle `snek` binary across all four shipped release targets (`x86_64-linux`, `aarch64-linux`, `aarch64-darwin`, `x86_64-windows`), prove deterministic **stage-1 == stage-2 self-hosting** (stage 1 built by the last pinned bootstrap `snek`, stage 2 built by stage 1, verifying byte-identical MIR/LLVM IR and equivalent executables), switch [`.github/workflows/release.yml`](/.github/workflows/release.yml), [`packaging/`](/packaging), [`flake.nix`](/flake.nix), [`justfile`](/justfile), [`rattle/snek.sh`](/rattle/snek.sh), and [`quest.toml`](/quest.toml) onto self-hosted native Rattle `snek` (pinning a prebuilt bootstrap `snek` tarball in `snek.toml` for cold builds, just as `kixel-ai/rattle` pins its seed compiler), and **delete all 15 Rust toolchain crates** (`snek`, `mir2llvm`, `mir2llvm-tv`, `mir2llvm-fuzz`, `mir2rs`, `rattle-ir`, `rattle-ir/fixtures`, `rattle-lower`, `snek-ffi`, `snek-ffi-fuzz`, `snek-release`, `snek-semver`, `snek-manifest`, `snek-ts`, plus `parity`'s `snek_*` harnesses) while keeping `crates.io` publication (`mir2rs-rt` templates + minimal test-only Rust `mir2rs`/`courier` fixtures) 100% intact.

Non-goals: deleting `migrate/` or `native/` ahead of org-wide Rust exit completion (tracked in [`retire-migrate-and-native-rust-shells.md`](/quest/m24/retire-migrate-and-native-rust-shells.md)), deleting `mir2rs-rt` or minimal `mir2rs` `crates.io` verification fixtures, or dropping `x86_64-windows` release artifacts.

## Plan

Implementation steps:

1. **Stage-1 == stage-2 self-hosting verification across all 4 targets:**
   - Pin the last green Rust `snek` release binary (bootstrap seed) in `snek.toml` / `snek/bootstrap.sh` (verify SHA-256 fail-closed).
   - **Proving hosts (`x86_64-linux`, `aarch64-linux`, `aarch64-darwin`):** build **stage 1** of `rattle/snek_bin` (plus `rattle/mir2llvm_fuzz` and `rattle/snek_ffi_fuzz`) using the seed binary (linked statically with musl on Linux); use **stage 1** to prove and build **stage 2** of `rattle/snek_bin`, verifying byte-identical `.rpkg.zst` MIR, byte-identical emitted LLVM IR, and clean stage-2 self-checks. On all three proving hosts, verify with an **empty runner cache** (`rm -rf ~/.cache/snek/runners`) that stage-2 `snek toolchain` bootstraps a fresh `rattle/snek_runner` binary (verified `x86-model` on `x86_64-linux`, hosted `mir2llvm` on `aarch64-linux`/`aarch64-darwin`) and passes the ported [`rattle/test_runner.sh`](/rattle/test_runner.sh) (tamper and isolation checks on all three proving hosts; native `x86-model`-vs-hosted assertions gated to `x86_64-linux`). On both Linux targets (`x86_64-linux`, `aarch64-linux`), verify release binaries have no dynamic interpreter (`readelf -l` has no `PT_INTERP`) and execute cleanly on Alpine Linux.
   - **Windows (`x86_64-windows`, non-proving host per `docs/proving.md`):** have stage-1 `snek.exe` fetch the proved `.rpkg.zst` MIR (`snek fetch`) and compile stage-2 `snek.exe` via `snek build --hosted --from-mir`, verifying byte-identical emitted Windows LLVM IR against stage 1 and passing `standalone.sh` + Windows CLI checks (confirming `prove`/`check` stay cleanly refused on Windows).
   - Add a `just self-host-snek` gate verifying stage-1 == stage-2 reproducibility (matching `just self-host` for `kixel-ai/rattle`).
2. **Migrate retained `generated/*` fixtures off `mir2rs::build()` and cut `just` / CI / Nix / release pipelines over to self-hosted Rattle `snek`:**
   - **Before deleting `mir2rs/`, `rattle-ir/`, and `rattle-lower/`:** migrate every retained permanent `generated/*` fixture (`spike`, `varint`, `boundary`, `views`, `mir2rs_portability`, `wire_simd`, `fir`, `bit_loops`, `lock_free`, `mir2llvm_wide`, `mir2llvm_wasm_rt`, plus any ungraduated `m14` fixtures if `m14` is still finishing) off `generated/build.rs`'s `mir2rs::build()` workspace build-dependency onto either materialized `.rs` sources or a thin build script invoking self-hosted `snek rs emit` (matching [`snek/tests/consumer/build.rs`](/snek/tests/consumer/build.rs)), and remove `mir2rs` from every `generated/*/Cargo.toml` and root `Cargo.toml`. Verify Miri, ASan, `wasm32`, and `armv7` tests on those fixtures pass with zero `mir2rs` Rust crate in the workspace.
   - Update `just llvm`, `just llvm-web`, `just tv`, `just fuzz-mir`, `just fuzz-ffi`, `snek/release.sh`, `.github/workflows/release.yml`, `packaging/package.sh`, `flake.nix` (`snek/package.nix`), `justfile` / `just/*.just`, `rattle/snek.sh`, `scripts/quest_paths.py`, and `quest.toml` to build `snek` from `rattle/snek_bin` and run the ported native-Rattle LLVM, web, refusal, and `mir2llvm-tv` planted-bug negative-control suites (zero `cargo build -p snek`, `cargo test -p mir2llvm`, or `cargo test -p mir2llvm-tv` anywhere in release or CI!).
   - Keep `cargo` in dev/CI shells strictly for testing `mir2rs` `crates.io` output (`mir2rs-rt`, `record`, `stand-ins`, `rattle/courier`, `snek/tests/consumer`, permanent `generated/*` fixtures) and `snek release`'s `cargo-semver-checks` / `cargo publish`.
3. **Delete all remaining Rust toolchain crates & committed Wave-2 `snek-ts` wrapper:**
   - Delete `snek/`, `mir2llvm/`, `mir2llvm-tv/`, `mir2llvm-fuzz/`, `mir2rs/`, `rattle-ir/`, `rattle-lower/`, `snek-ffi/`, `snek-ffi-fuzz/`, `snek-release/`, `snek-semver/`, `snek-manifest/`, the thin committed `snek-ts/` crate (whose handwritten Rust already cut over in Wave 2), and `parity`'s `snek_{ledger,plan,schedule,standing}` Rust-vs-Rattle parity harnesses (moving any remaining non-Rust assets like `snek/release.sh`, `snek/tests/standalone.sh`, `snek/tests/consumer`, `snek/tools-bundle/`, `snek-ffi/include/`, and `mir2llvm/src/*.c` cleanly into their permanent homes under `rattle/` or top-level `tests/` / `packaging/` before deletion). Keep `rattle/snek_runner` and `rattle/snek_runner/process.c` intact so all three proving hosts keep the separate `snek_runner` process boundary (verified `x86-model` on `x86_64-linux`, hosted `mir2llvm` on `aarch64-linux`/`aarch64-darwin`).
   - Shrink workspace `Cargo.toml` to ONLY the minimal test-only Rust fixtures (`mir2rs-rt`, `record`, `record/marks`, trimmed `stand-ins`, `snek/tests/consumer`, migrated permanent `generated/*` fixtures, plus any ungraduated `m14` shadow crates if `m14` is still finishing).
4. **Verification (proven vs SMT-validated vs tested):**
   - **Proven (64-bit Rattle MIR + verified `x86-model` on `x86_64-linux`):** all pure Rattle `snek` crates (`snek_json`, `snek_toml`, `snek_zstd`, `snek_archive`, `snek_manifest`, `snek_cli`, `rattle_ir`, `rattle_lower`, `snek_semver`, `snek_ts`, `mir2rs`, `mir2llvm_ir`, `snek_ffi_core`, `snek_key..snek_standing`) prove unconditionally; `rattle/snek_runner` remains verified `x86-model` on `x86_64-linux` conditional on `snek_runner.verdict.axioms`; hosted `rattle/snek_bin` and fuzzers prove 64-bit MIR conditional on declared external runtime axioms via `rattle verdict --mir`, while their `mir2llvm` hosted lowering is **tested only**.
   - **SMT-validated (`mir2llvm-tv`):** native-Rattle `snek tv` passes `--check-coverage` across every covered permanent crate and target, and passes its ported planted-bug negative-control suite (`just tv-controls`).
   - **Tested only:**
     - Stage-1 == stage-2 bootstrap check passes on `x86_64-linux`, `aarch64-linux`, `aarch64-darwin`, and (from fetched proved MIR) `x86_64-windows`.
     - Migrated permanent `generated/*` fixtures pass host, ASan, Miri (including i686/s390x), `wasm32`, and `armv7` tests with zero `mir2rs` Rust crate in workspace.
     - Full release dry-run (`snek/release.sh`, `.deb`/`.rpm`/`.zip`, `standalone.sh`, `snek rs materialize` + `verify-package` + `crates.io` offline check, ported `just fuzz-mir`, ported `just llvm`, ported `just llvm-web`) passes across all 4 targets.
     - Run `just quest-paths`, `just docs`, `just fix`, and `nix develop --command quest gate just ci --all`.

## Required

- [Wire rs, c, js, ffi, tv, release, build, run, and test into native-Rattle snek](/quest/m24/rattle-snek-cli-backends-and-test.md) - completes 100% CLI parity in `rattle/snek_bin`
- [Port mir2llvm-fuzz and snek-ffi-fuzz differential fuzzers to native Rattle](/quest/m24/rattle-fuzzers.md) - removes the final two Rust verification binaries
- [Add Windows x86-64 hosted runtime to mir2llvm](/quest/m24/hosted-windows-x64-runtime.md) - enables shipping self-hosted `snek.exe` on `x86_64-windows`

## Related

- [Retire migrate and native Rust shells after org-wide Rust exit](/quest/m24/retire-migrate-and-native-rust-shells.md) - final non-fixture Rust cleanup after org exit completes

## Hosts

- linux - runs stage-1 == stage-2 self-hosting bootstrap, full `just ci --all`, and `.deb`/`.rpm` packaging on x86-64 + ARM64
- macos - verifies Apple Silicon stage-1 == stage-2 bootstrap and standalone checks
- windows - verifies `x86_64-windows` self-hosted `snek.exe` build, `.zip` archive, and `standalone.sh`
- x86_64
- aarch64
