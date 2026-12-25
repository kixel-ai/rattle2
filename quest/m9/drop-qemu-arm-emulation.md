# [S] Drop qemu-aarch64 and qemu-arm emulation in favor of native arm64 and compile-only armv7

## Goal

Align `rattle2` with the no-architecture-emulation policy by removing `qemu-aarch64` and `qemu-arm` emulation from `snek test` and the Nix devShell: run `neon` natively on `aarch64` Linux and macOS hosts without musl cross-compilation, run `armv7` tests only on native `arm` Linux hosts while keeping `armv7-gnu` cross-compile and 32-bit refusal checks on every host, drop the unused `aarch64-unknown-linux-musl` and `armv7-unknown-linux-musleabihf` Rust targets, and restrict QEMU in the devShell to `qemu-x86_64` on `x86_64` Linux solely for the exempt `no-avx2` and `no-fma` ISA-feature fallback checks.

Non-goals: dropping the exempt `qemu-x86_64` ISA-feature fallback targets (`no-avx2` with `QEMU_CPU=qemu64`, `no-fma` with `QEMU_CPU=Haswell-noTSX,-fma`), dropping `wasmtime` (`wasm32`/`simd128`), adding `.github/workflows/` or a `public-aarch32` (`pi`) CI leg (this repository has no GitHub Actions workflows, and host policy reserves `pi` for `rind`'s `main` bench with no builds), or duplicating `no-avx2`/`no-fma` build sharing in [`snek-test-caching-and-rt`](/quest/m9/ci-speedup/snek-test-caching-and-rt.md).

## Plan

Decided 2026-12-25 (maintainer, `/quest-plan` in [#360](https://github.com/kixel-ai/rattle2/issues/360); `armv7` disposition settled `afk`, `/quest-afk`):
- ✅ Remove `qemu-aarch64` and `qemu-arm` emulation everywhere, keeping only the `qemu-x86_64` exemption (`no-avx2`, `no-fma`) on `x86_64` Linux (per [#360](https://github.com/kixel-ai/rattle2/issues/360)).
- ✅ Run `neon` natively on both `aarch64` Linux and `aarch64` macOS using the host triple (`emulator: None`, `triple: None`) instead of cross-compiling to `aarch64-unknown-linux-musl` (verified: [`mir2rs/src/simd.rs`](/mir2rs/src/simd.rs) and [`mir2rs/src/test/simd.rs`](/mir2rs/src/test/simd.rs) gate purely on `target_arch = "aarch64"` + `target_feature = "neon"`, with no Linux-only guards).
- ✅ Keep `armv7-gnu` (`is_only_built: true`, moving `refuses: Some(WIDE)` onto it) and [`mir2rs/tests/refuse.rs`](/mir2rs/tests/refuse.rs)'s `a_slice_of_u128_on_armv7` compile-check while making `armv7` execution native-only on `host.arch == "arm" && host.os == "linux"` (host triple, no `qemu-arm`, no `armv7-unknown-linux-musleabihf`), rather than dropping `armv7` completely or adding a `public-aarch32` (`pi`) CI leg — preserves the sole compile-time check of `mir2rs`'s 8-byte `u128` alignment on `armv7` (`wasm32` aligns `u128` to 16 bytes) without violating host policy for `pi` or churning 20 `snek.toml` files (rejected: dropping `armv7`/`Runner::Armv7`/`armv7-gnu` completely; rejected: wiring a `public-aarch32` CI leg on `pi`).
- ✅ Expose only `bin/qemu-x86_64` in the devShell on `x86_64` Linux via a symlink wrapper around `${pkgs.qemu-user}/bin/qemu-x86_64` (matching `flake.nix`'s existing `llvm-tools` pattern) so Nix reuses cached `pkgs.qemu-user` without compiling QEMU from source, `aarch64` Linux drops `qemu-user` entirely, and `qemu-aarch64`/`qemu-arm` are structurally absent from `PATH` (rejected: overriding `pkgs.qemu-user` `hostCpuTargets`, which builds QEMU from source; rejected: leaving full `pkgs.qemu-user` on `PATH` for all Linux hosts).

Implementation:

- **Remove `qemu-aarch64` and `qemu-arm` targets/emulators ([`snek/src/testing/targets.rs`](/snek/src/testing/targets.rs), [`snek/src/testing/targets/test.rs`](/snek/src/testing/targets/test.rs)):**
  - Change `neon` to plain `vectors("neon", "")` (host triple, `emulator: None`) so it runs natively on `aarch64` Linux and `aarch64` macOS; delete the now-unused `neon` triple constant, `is_arm_linux` local, and `Target::linked_for` method (zero remaining callers).
  - Remove `emulator: Some("qemu-arm")`, `.linked_for("armv7-unknown-linux-musleabihf")`, and `refuses: Some(WIDE)` from `armv7` (so `armv7` runs natively on `arm` Linux with the host triple), and add `refuses: Some(WIDE)` onto `armv7-gnu` (`is_only_built: true`, `armv7-unknown-linux-gnueabihf`) so 32-bit `spike` refusal stays verified on every host. Update the QEMU comment on `armv7` (keeping `.smoked()` and `.optimized("2")`).
  - Update `foreign(host, target)`:
    - `"avx2"` when `host.arch != "x86_64"` -> `Some("it needs an x86-64 CPU")`
    - `"no-avx2" | "no-fma"` when `host.arch != "x86_64" || host.os != "linux"` -> `Some("it needs x86-64 Linux")`
    - `"neon"` when `host.arch != "aarch64"` -> `Some("it needs an aarch64 CPU")`
    - `"armv7"` when `host.arch != "arm" || host.os != "linux"` -> `Some("it needs an armv7 Linux host")`
  - Update unit tests in [`snek/src/testing/targets/test.rs`](/snek/src/testing/targets/test.rs):
    - `all_but_miri_and_the_interpreter_run_unasked` (`x86_64`/`linux`): `neon` and `armv7` are skipped, `armv7-gnu` runs.
    - `a_host_names_what_it_cannot_run`: on `aarch64`/`macos`, `neon` runs (`emulator == None`, `triple == None`) and is included in `choose(&mac, &["host"])`, while `avx2`, `no-avx2`, `no-fma`, `armv7` are skipped and `armv7-gnu` runs; on `aarch64`/`linux`, `neon` has `emulator == None` and `triple == None`; on `x86_64`/`linux`, explicitly asking for `neon` or `armv7` errors loudly while `armv7-gnu` succeeds; on `arm`/`linux`, `armv7` runs with `emulator == None` and `triple == None`.
    - Confirm `armv7-gnu` carries `refuses == Some("spike")`.
- **Update pass-cache tool hashing and comments ([`snek/src/tester/passes.rs`](/snek/src/tester/passes.rs), [`snek/src/tester/process.rs`](/snek/src/tester/process.rs), [`snek/src/manifest.rs`](/snek/src/manifest.rs)):**
  - In [`snek/src/tester/passes.rs`](/snek/src/tester/passes.rs), change `TOOLS` from `["rustc", "cc", "ld", "wasmtime", "qemu-arm", "qemu-aarch64"]` to `["rustc", "cc", "ld", "wasmtime", "qemu-x86_64"]` (dropping removed emulators and hashing the exempt `qemu-x86_64` binary used by `no-avx2`/`no-fma`).
  - Update the stale `armv7 in QEMU` comments in [`snek/src/tester/process.rs`](/snek/src/tester/process.rs) (keeping `MOST_CPU = 200` unchanged) and [`snek/src/manifest.rs`](/snek/src/manifest.rs) (`Runner::Armv7`).
- **Restrict Nix devShell QEMU to `qemu-x86_64` on `x86_64` Linux and trim unused Rust targets ([`flake.nix`](/flake.nix), [`rust-toolchain.toml`](/rust-toolchain.toml)):**
  - In [`flake.nix`](/flake.nix) `shell.packages` (or `nix/shells/default.nix` if [`decouple-snek-and-flake-hotspots`](/quest/m9/dag-and-conflicts/decouple-snek-and-flake-hotspots.md) lands first), remove `pkgs.qemu-user` from `lib.optionals isLinux` and add a `lib.optionals (isLinux && pkgs.stdenv.hostPlatform.isx86_64)` entry wrapping only `${pkgs.qemu-user}/bin/qemu-x86_64` via `pkgs.runCommand "qemu-x86_64"`.
  - In [`rust-toolchain.toml`](/rust-toolchain.toml), remove `"aarch64-unknown-linux-musl"` and `"armv7-unknown-linux-musleabihf"`, keeping `"armv7-unknown-linux-gnueabihf"`, `"wasm32-unknown-unknown"`, and `"wasm32-wasip1"`.
- **Update documentation ([`README.md`](/README.md) or split testing docs if [PR #344](https://github.com/kixel-ai/rattle2/pull/344) has landed):**
  - Update the testing matrix, 32-bit section, and Mac section so they accurately state that `neon` runs natively on ARM64 Linux and macOS (not QEMU), `armv7` is cross-compiled (`armv7-gnu`) with 32-bit `spike` refusal and `mir2rs`'s `u128` alignment check on non-arm hosts and executes natively only on `arm` Linux, and `qemu-x86_64` remains only for `no-avx2`/`no-fma` on x86-64 Linux.
- **Verification (tested, not proven):**
  - Rattle proves 64-bit MIR; target matrix selection, native NEON tests, `qemu-x86_64` fallback tests, and `armv7-gnu` cross-compile checks are **tested** only.
  - On x86-64 Linux: verify `command -v qemu-aarch64` and `command -v qemu-arm` fail while `command -v qemu-x86_64` succeeds inside `nix develop`; run `cargo test -p snek -p mir2rs`, `just test --target no-avx2,no-fma,armv7-gnu`, and `just ci` via `quest gate`.
  - On ARM64 Linux (`just on azure-arm test --target neon` and `nix develop --command sh -c '! command -v qemu-x86_64 && ! command -v qemu-aarch64 && ! command -v qemu-arm'`): verify `neon` runs natively without QEMU and no `qemu-*` binary is on `PATH`.
  - Note composition: if [`snek-test-caching-and-rt`](/quest/m9/ci-speedup/snek-test-caching-and-rt.md) lands before or after this quest, both compose cleanly (`no-avx2`/`no-fma` build sharing and `mir2rs-rt` extraction are orthogonal to dropping `qemu-aarch64`/`qemu-arm`).

## Hosts

- linux - verifies `qemu-x86_64` (`no-avx2`/`no-fma`) exemption, structural removal of `qemu-aarch64`/`qemu-arm` from the x86-64 devShell, `armv7-gnu` cross-compile/refusal, and `just ci`
- x86_64

## Closes

- [#360](https://github.com/kixel-ai/rattle2/issues/360)

## Related

- [Eliminate snek test translation, cross-compile, and cache-bust overhead](/quest/m9/ci-speedup/snek-test-caching-and-rt.md) - complementary `snek test` caching, `no-avx2`/`no-fma` build sharing, and `mir2rs-rt` extraction
- [Decouple snek registries, backend builds, and flake.nix modules](/quest/m9/dag-and-conflicts/decouple-snek-and-flake-hotspots.md) - moves `shell.packages` to `nix/shells/default.nix` and `RUN_ON_32_BITS` to per-crate `snek.toml`
- [Trim Cargo features, Nix flake inputs, snek rustix, and workspace dep pins](/quest/m9/dep-trim/manifest-and-flake-trims.md) - orthogonal `flake.nix` input deduplication
