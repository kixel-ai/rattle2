# [S] Drop qemu-aarch64 and qemu-arm emulation in favor of native arm64 and pi public-aarch32 CI

## Goal

Align `rattle2` with the no-architecture-emulation policy by removing `qemu-aarch64` and `qemu-arm` emulation from `snek test` and the Nix devShell: run `neon` natively on `aarch64` Linux and macOS hosts without musl cross-compilation, run `armv7` natively on AArch32-capable Linux (`pi`, `public-aarch32`) via a read-only `main`/scheduled GitHub Actions workflow while keeping `armv7-gnu` cross-compile and 32-bit refusal checks on every host, drop the unused `aarch64-unknown-linux-musl` Rust target, and restrict QEMU in the devShell to `qemu-x86_64` on `x86_64` Linux solely for the exempt `no-avx2` and `no-fma` ISA-feature fallback checks.

Non-goals: dropping the exempt `qemu-x86_64` ISA-feature fallback targets (`no-avx2` with `QEMU_CPU=qemu64`, `no-fma` with `QEMU_CPU=Haswell-noTSX,-fma`), dropping `wasmtime` (`wasm32`/`simd128`), running PR CI workflows (the new `armv7.yml` runs only on upstream `main` / schedule), removing `mir2rs/src/rt.rs`'s ARM raw Linux futex syscall (240) (still tested natively on `pi`), or duplicating `no-avx2`/`no-fma` build sharing in [`snek-test-caching-and-rt`](/quest/m9/ci-speedup/snek-test-caching-and-rt.md).

## Plan

Decided 2026-12-25 (maintainer):
- ✅ Remove `qemu-aarch64` and `qemu-arm` emulation everywhere, keeping only the `qemu-x86_64` exemption (`no-avx2`, `no-fma`) on `x86_64` Linux (per [#360](https://github.com/kixel-ai/rattle2/issues/360)).
- ✅ Run `neon` natively on both `aarch64` Linux and `aarch64` macOS using the host triple (`emulator: None`, `triple: None`) instead of cross-compiling to `aarch64-unknown-linux-musl` (verified: [`mir2rs/src/simd.rs`](/mir2rs-rt/src/simd.rs) and [`mir2rs/src/test/simd.rs`](/mir2rs-rt/src/test/simd.rs) gate purely on `target_arch = "aarch64"` + `target_feature = "neon"`, with no Linux-only guards). Accept and document that `just ci` on `x86_64` Linux skips `neon`, with native NEON execution on `azure-arm` or macOS for SIMD edits (rejected: requiring a cross-host ARM64 gate on every `mir2rs/src/simd.rs` PR).
- ✅ Run `armv7` (`armv7-unknown-linux-musleabihf`, statically linked via `rust-lld`, `emulator: None`) natively on `pi` (`public-aarch32`, Raspberry Pi 5 Cortex-A76 running `aarch64` Ubuntu with 4 KiB pages and native AArch32 EL0) via a read-only `main`/scheduled `.github/workflows/armv7.yml` once [kixel-ai/dotfiles#1620](https://github.com/kixel-ai/dotfiles/issues/1620) admits it; keep `armv7-gnu` (`is_only_built: true`, moving `refuses: Some(WIDE)` onto it) and [`mir2rs/tests/refuse.rs`](/mir2rs/tests/refuse.rs)'s `a_slice_of_u128_on_armv7` compile-checked on every host, and keep [`mir2rs/src/rt.rs`](/mir2rs-rt/src/rt.rs)'s ARM raw Linux futex syscall (240) intact because `pi` continues testing it on real hardware (rejected: dropping `armv7` execution completely to compile-only + `std` futex fallback; rejected: dropping `armv7` and `armv7-gnu` entirely).
- ✅ Expose only `bin/qemu-x86_64` in the devShell on `x86_64` Linux via a symlink wrapper around `${pkgs.qemu-user}/bin/qemu-x86_64` (matching `flake.nix`'s existing `llvm-tools` pattern) so Nix reuses cached `pkgs.qemu-user` without compiling QEMU from source, `aarch64` Linux (`azure-arm`, `pi`) drops `qemu-user` entirely, and `qemu-aarch64`/`qemu-arm` are structurally absent from `PATH` (rejected: overriding `pkgs.qemu-user` `hostCpuTargets`, which builds QEMU from source; rejected: leaving full `pkgs.qemu-user` on `PATH` for all Linux hosts).

Implementation:

- **Remove `qemu-aarch64` and `qemu-arm` and detect native AArch32 (`snek/src/testing/targets.rs`, `snek/src/tester.rs`, `snek/src/testing/targets/test.rs`):**
  - Add `pub has_aarch32: bool` to `Host` in [`snek/src/testing/targets.rs`](/snek/src/testing/targets.rs). In [`snek/src/tester.rs`](/snek/src/tester.rs) (`host()`), set `has_aarch32` to `true` when `arch == "arm" && os == "linux"`, or when `arch == "aarch64" && os == "linux"` and `linux32 true` exits `0` (verified: `linux32` from `util-linux` exits `0` on `pi` Cortex-A76 and fails with `EINVAL` on 64-bit-only `azure-arm` Neoverse-V3, requiring zero `unsafe` in `snek`).
  - Change `neon` to plain `vectors("neon", "")` (host triple, `emulator: None`) so it runs natively on `aarch64` Linux and `aarch64` macOS; delete the now-unused `neon` triple constant and `is_arm_linux` local (keep `Target::linked_for` for `armv7`).
  - Keep `armv7` statically linked via `.linked_for("armv7-unknown-linux-musleabihf")` (so it runs directly on `pi`'s `arm64` userland without needing a 32-bit glibc dynamic loader), remove `emulator: Some("qemu-arm")` (so `emulator: None`), move `refuses: Some(WIDE)` onto `armv7-gnu` (`is_only_built: true`, `armv7-unknown-linux-gnueabihf`) so 32-bit `spike` refusal stays verified on every host, and update the QEMU comment on `armv7`.
  - Update `foreign(host, target)`:
    - `"avx2"` when `host.arch != "x86_64"` -> `Some("it needs an x86-64 CPU")`
    - `"no-avx2" | "no-fma"` when `host.arch != "x86_64" || host.os != "linux"` -> `Some("it needs x86-64 Linux")`
    - `"neon"` when `host.arch != "aarch64"` -> `Some("it needs an aarch64 CPU")`
    - `"armv7"` when `!host.has_aarch32` -> `Some("it needs an AArch32-capable Linux host")`
  - Update unit tests in [`snek/src/testing/targets/test.rs`](/snek/src/testing/targets/test.rs):
    - `all_but_miri_and_the_interpreter_run_unasked` (`x86_64`/`linux`, `has_aarch32: false`): `neon` and `armv7` are skipped, `armv7-gnu` runs.
    - `a_host_names_what_it_cannot_run`: on `aarch64`/`macos`, `neon` runs (`emulator == None`, `triple == None`) and is included in `choose(&mac, &["host"])`, while `avx2`, `no-avx2`, `no-fma`, `armv7` are skipped and `armv7-gnu` runs; on `aarch64`/`linux` with `has_aarch32: false` (`azure-arm`), `neon` runs natively and `armv7` is skipped; on `aarch64`/`linux` with `has_aarch32: true` (`pi`), both `neon` and `armv7` run natively (`emulator == None`); on `x86_64`/`linux`, explicitly asking for `neon` or `armv7` errors loudly while `armv7-gnu` succeeds.
    - Confirm `armv7-gnu` carries `refuses == Some("spike")`.
- **Update pass-cache tool hashing and comments ([`snek/src/tester/passes.rs`](/snek/src/tester/passes.rs), [`snek/src/tester/process.rs`](/snek/src/tester/process.rs), [`snek/src/manifest.rs`](/snek/src/manifest.rs)):**
  - In [`snek/src/tester/passes.rs`](/snek/src/tester/passes.rs), change `TOOLS` from `["rustc", "cc", "ld", "wasmtime", "qemu-arm", "qemu-aarch64"]` to `["rustc", "cc", "ld", "wasmtime", "qemu-x86_64"]` (dropping removed emulators and hashing the exempt `qemu-x86_64` binary used by `no-avx2`/`no-fma`).
  - Update the stale `armv7 in QEMU` comments in [`snek/src/tester/process.rs`](/snek/src/tester/process.rs) (keeping `MOST_CPU = 200` unchanged) and [`snek/src/manifest.rs`](/snek/src/manifest.rs) (`Runner::Armv7`).
- **Restrict Nix devShell QEMU to `qemu-x86_64` on `x86_64` Linux and trim unused Rust target ([`flake.nix`](/flake.nix), [`rust-toolchain.toml`](/rust-toolchain.toml)):**
  - In [`flake.nix`](/flake.nix) `shell.packages` (or `nix/shells/default.nix` if [`decouple-snek-and-flake-hotspots`](/quest/m9/dag-and-conflicts/decouple-snek-and-flake-hotspots.md) lands first), remove `pkgs.qemu-user` from `lib.optionals isLinux` and add a `lib.optionals (isLinux && pkgs.stdenv.hostPlatform.isx86_64)` entry wrapping only `${pkgs.qemu-user}/bin/qemu-x86_64` via `pkgs.runCommand "qemu-x86_64"`.
  - In [`rust-toolchain.toml`](/rust-toolchain.toml), remove `"aarch64-unknown-linux-musl"`, keeping `"armv7-unknown-linux-musleabihf"` (native `pi` execution), `"armv7-unknown-linux-gnueabihf"` (`armv7-gnu` compile-check and `mir2rs/tests/refuse.rs`), `"wasm32-unknown-unknown"`, and `"wasm32-wasip1"`.
- **Add read-only `main`/scheduled `armv7` workflow on `pi` (`.github/workflows/armv7.yml`):**
  - Create `.github/workflows/armv7.yml` with `permissions: { contents: read }` (strictly read-only `GITHUB_TOKEN`), triggered on `push` to `main` (path-filtered to `rattle/**`, `mir2rs/**`, `mir2rs-rt/**`, `snek/**`, `generated/**`, `Cargo.*`, `rust-toolchain.toml`, `flake.*`, `snek.toml`, `.github/workflows/armv7.yml`), weekly `schedule`, and `workflow_dispatch`.
  - Guard the job with `if: github.repository == 'kixel-ai/rattle2' && github.ref == 'refs/heads/main'` and `runs-on: [self-hosted, public-aarch32]`, using `GH_TOKEN: ${{ github.token }}` to run `nix develop --command sh -eu -c 'rattle/snek.sh fetch && rattle/snek.sh test --target armv7'`.
- **Update documentation ([`README.md`](/README.md) or split testing/crate docs if [PR #344](https://github.com/kixel-ai/rattle2/pull/344) has landed):**
  - Audit every `armv7`, `NEON`, and `QEMU` testing claim across [`README.md`](/README.md) (using `git grep`, including the testing matrix, 32-bit section, Mac section, SIMD rows, `kuic_*`/`slab`/`moq_wire` rows, and `kongest` note — or their split counterparts if [PR #344](https://github.com/kixel-ai/rattle2/pull/344) has landed) so every claim accurately states:
    - `neon` runs natively on ARM64 Linux (`azure-arm`) and ARM64 macOS (`mini`), and is skipped by `just ci` on x86-64 Linux (run `just on azure-arm test --target neon` when editing `mir2rs/src/simd.rs` or SIMD crates).
    - `armv7` runs natively (no QEMU) on `pi` (`public-aarch32`) via `.github/workflows/armv7.yml` on `main` (including `mir2rs/src/rt.rs`'s ARM futex syscall 240), while non-AArch32 hosts compile-check `armv7-gnu` plus 32-bit `spike` and `u128` alignment refusals.
    - `qemu-x86_64` stays only for `no-avx2`/`no-fma` on x86-64 Linux.
- **Verification (tested, not proven):**
  - Rattle proves 64-bit MIR; target matrix selection, native NEON tests, native `pi` `armv7` tests, `qemu-x86_64` fallback tests, and `armv7-gnu` cross-compile checks are **tested** only.
  - On x86-64 Linux: verify `command -v qemu-aarch64` and `command -v qemu-arm` fail while `command -v qemu-x86_64` succeeds inside `nix develop`; run `cargo test -p snek -p mir2rs`, `just test --target no-avx2,no-fma,armv7-gnu`, and `just ci` via `quest gate`.
  - On ARM64 Linux (`just on azure-arm test --target neon` and `nix develop --command sh -c '! command -v qemu-x86_64 && ! command -v qemu-aarch64 && ! command -v qemu-arm'`): verify `neon` runs natively, `armv7` is skipped on `azure-arm`, and no `qemu-*` binary is on `PATH`.
  - On `pi` (`just on pi test boundary --target armv7` or after merge via `.github/workflows/armv7.yml`): verify `armv7` runs natively without QEMU (and `mir2rs` futex tests pass).
  - Note composition: if [`snek-test-caching-and-rt`](/quest/m9/ci-speedup/snek-test-caching-and-rt.md) lands before or after this quest, both compose cleanly (`no-avx2`/`no-fma` build sharing and `mir2rs-rt` extraction are orthogonal).

## Waiting

- kixel-ai/dotfiles: admit `rattle2/.github/workflows/armv7.yml@refs/heads/main` to `public-aarch32.kixel-ai` in `nixos/modules/ci-public-workflows.nix` and enable the `MAIN` case-sensitivity branch ruleset on `kixel-ai/rattle2` ([kixel-ai/dotfiles#1620](https://github.com/kixel-ai/dotfiles/issues/1620)); check `gh api repos/kixel-ai/rattle2/rules/branches/MAIN` and `nixos/modules/ci-public-workflows.nix`.

## Hosts

- linux - verifies `qemu-x86_64` (`no-avx2`/`no-fma`) exemption, structural removal of `qemu-aarch64`/`qemu-arm` from the x86-64 devShell, `armv7-gnu` cross-compile/refusal, and `just ci`
- x86_64

## Closes

- [#360](https://github.com/kixel-ai/rattle2/issues/360)

## Related

- [Eliminate snek test translation, cross-compile, and cache-bust overhead](/quest/m9/ci-speedup/snek-test-caching-and-rt.md) - complementary `snek test` caching, `no-avx2`/`no-fma` build sharing, and `mir2rs-rt` extraction
- [Decouple snek registries, backend builds, and flake.nix modules](/quest/m9/dag-and-conflicts/decouple-snek-and-flake-hotspots.md) - moves `shell.packages` to `nix/shells/default.nix` and `RUN_ON_32_BITS` to per-crate `snek.toml`
- [Trim Cargo features, Nix flake inputs, snek rustix, and workspace dep pins](/quest/m9/dep-trim/manifest-and-flake-trims.md) - orthogonal `flake.nix` input deduplication
