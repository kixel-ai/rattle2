# [S] Drop qemu-aarch64 and qemu-arm emulation in favor of native arm64 and compile-only armv7

## Goal

Align `rattle2` with the no-architecture-emulation policy by removing `qemu-aarch64` and `qemu-arm` emulation from `snek test` and the Nix devShell: run `neon` natively on `aarch64` Linux and macOS hosts without musl cross-compilation, drop the `qemu-arm` `armv7` execution target while keeping `armv7-gnu` cross-compile and 32-bit refusal checks on every host, switch `armv7` Linux futexes in `mir2rs` to the tested `std` fallback so no untested raw ARM syscall ships, drop the unused `aarch64-unknown-linux-musl` and `armv7-unknown-linux-musleabihf` Rust targets, and restrict QEMU in the devShell to `qemu-x86_64` on `x86_64` Linux solely for the exempt `no-avx2` and `no-fma` ISA-feature fallback checks.

Non-goals: dropping the exempt `qemu-x86_64` ISA-feature fallback targets (`no-avx2` with `QEMU_CPU=qemu64`, `no-fma` with `QEMU_CPU=Haswell-noTSX,-fma`), dropping `wasmtime` (`wasm32`/`simd128`), adding `.github/workflows/` or a `public-aarch32` (`pi`) CI leg (this repository has no GitHub Actions workflows, and host policy reserves `pi` for `rind`'s `main` bench with no builds), or duplicating `no-avx2`/`no-fma` build sharing in [`snek-test-caching-and-rt`](/quest/m9/ci-speedup/snek-test-caching-and-rt.md).

## Plan

Decided 2026-12-25 (maintainer, `/quest-plan` in [#360](https://github.com/kixel-ai/rattle2/issues/360); `armv7` and `rt.rs` details settled `afk`, `/quest-afk`):
- ✅ Remove `qemu-aarch64` and `qemu-arm` emulation everywhere, keeping only the `qemu-x86_64` exemption (`no-avx2`, `no-fma`) on `x86_64` Linux (per [#360](https://github.com/kixel-ai/rattle2/issues/360)).
- ✅ Run `neon` natively on both `aarch64` Linux and `aarch64` macOS using the host triple (`emulator: None`, `triple: None`) instead of cross-compiling to `aarch64-unknown-linux-musl` (verified: [`mir2rs/src/simd.rs`](/mir2rs/src/simd.rs) and [`mir2rs/src/test/simd.rs`](/mir2rs/src/test/simd.rs) gate purely on `target_arch = "aarch64"` + `target_feature = "neon"`, with no Linux-only guards). Accept and document that `just ci` on `x86_64` Linux skips `neon` and NEON execution happens natively on ARM64 hosts (`azure-arm`, macOS, e.g. `just on azure-arm test --target neon` when editing `mir2rs/src/simd.rs` or SIMD crates).
- ✅ Drop the `armv7` run target (`qemu-arm` + `armv7-unknown-linux-musleabihf`) and keep only compile-only `armv7-gnu` (`is_only_built: true`, `group: "armv7"`, `refuses: Some(WIDE)`) plus [`mir2rs/tests/refuse.rs`](/mir2rs/tests/refuse.rs)'s `a_slice_of_u128_on_armv7` compile-check, rather than keeping an unexercised native-`arm` run target with no fleet host, dropping `armv7` completely, or wiring a `public-aarch32` (`pi`) CI leg — preserves the sole compile-time check of `mir2rs`'s 8-byte `u128` alignment on `armv7` (`wasm32` aligns `u128` to 16 bytes) and `spike` 32-bit refusal with zero dead run-target machinery and zero churn across 20 `snek.toml` files (rejected: keeping a native-only `armv7` run target that no host runs; rejected: dropping `armv7`/`Runner::Armv7`/`armv7-gnu` completely; rejected: wiring a `public-aarch32` CI leg on `pi`).
- ✅ Remove `target_arch = "arm"` (and `const FUTEX: c_long = 240;`) from the raw Linux futex `cfg` in [`mir2rs/src/rt.rs`](/mir2rs/src/rt.rs) so `armv7` uses the tested `std` `Mutex`/`Condvar` fallback (`sleepers`) instead of shipping an untested raw syscall and 32-bit `Timespec` once `qemu-arm` stops executing `armv7` runtime tests — preserving `rt.rs`'s invariant (`"Linux's own futexes, on the machines where our tests have run"`) (rejected: leaving untested ARM syscall 240 active with only a comment note).
- ✅ Expose only `bin/qemu-x86_64` in the devShell on `x86_64` Linux via a symlink wrapper around `${pkgs.qemu-user}/bin/qemu-x86_64` (matching `flake.nix`'s existing `llvm-tools` pattern) so Nix reuses cached `pkgs.qemu-user` without compiling QEMU from source, `aarch64` Linux drops `qemu-user` entirely, and `qemu-aarch64`/`qemu-arm` are structurally absent from `PATH` (rejected: overriding `pkgs.qemu-user` `hostCpuTargets`, which builds QEMU from source; rejected: leaving full `pkgs.qemu-user` on `PATH` for all Linux hosts).

Implementation:

- **Remove `qemu-aarch64` and `qemu-arm` targets/emulators ([`snek/src/testing/targets.rs`](/snek/src/testing/targets.rs), [`snek/src/testing/targets/test.rs`](/snek/src/testing/targets/test.rs)):**
  - Change `neon` to plain `vectors("neon", "")` (host triple, `emulator: None`) so it runs natively on `aarch64` Linux and `aarch64` macOS; delete the now-unused `neon` triple constant, `is_arm_linux` local, and `Target::linked_for` method (zero remaining callers).
  - Delete the `armv7` (`qemu-arm` / `armv7-unknown-linux-musleabihf`) target entry, and add `refuses: Some(WIDE)` onto `armv7-gnu` (`is_only_built: true`, `group: "armv7"`, `listed: Runner::Armv7`, `built_for("armv7-unknown-linux-gnueabihf")`) so every host compile-checks all 32-bit-eligible crates and verifies `spike` 32-bit refusal on `armv7` (`--target armv7` continues to select the `armv7` group, which now runs the compile-only `armv7-gnu` check).
  - Update `foreign(host, target)`:
    - `"avx2"` when `host.arch != "x86_64"` -> `Some("it needs an x86-64 CPU")`
    - `"no-avx2" | "no-fma"` when `host.arch != "x86_64" || host.os != "linux"` -> `Some("it needs x86-64 Linux")`
    - `"neon"` when `host.arch != "aarch64"` -> `Some("it needs an aarch64 CPU")`
  - Update unit tests in [`snek/src/testing/targets/test.rs`](/snek/src/testing/targets/test.rs):
    - `few_crates_run_on_32_bits_and_the_others_have_to_build` and `only_slow_builds_have_few_random_inputs`: `wasm32` is now the only target with `run: &RUN_ON_32_BITS` (`smoked` is `["debug", "wasm32"]`), and `armv7-gnu` carries `refuses == Some("spike")`.
    - `a_crate_is_tested_where_its_file_says_and_one_without_a_file_everywhere`: test `crates("armv7-gnu")` instead of removed `crates("armv7")`.
    - `all_but_miri_and_the_interpreter_run_unasked` (`x86_64`/`linux`): `neon` is skipped, `armv7-gnu` runs, and `armv7` is gone.
    - `a_host_names_what_it_cannot_run`: on `aarch64`/`macos`, `neon` runs (`emulator == None`, `triple == None`) and is included in `choose(&mac, &["host"])`, while `avx2`, `no-avx2`, `no-fma` are skipped and `armv7-gnu` runs; on `aarch64`/`linux`, `neon` has `emulator == None` and `triple == None`; on `x86_64`/`linux`, explicitly asking for `neon` errors loudly while `armv7` / `armv7-gnu` runs the build-only check.
- **Drop untested ARM futex syscall path ([`mir2rs/src/rt.rs`](/mir2rs/src/rt.rs), [`mir2rs/src/test.rs`](/mir2rs/src/test.rs)):**
  - In [`mir2rs/src/rt.rs`](/mir2rs/src/rt.rs) (or `mir2rs-rt/src/rt.rs` if [`snek-test-caching-and-rt`](/quest/m9/ci-speedup/snek-test-caching-and-rt.md) lands first), remove `target_arch = "arm"` from both `sleepers` `cfg` attributes, delete `#[cfg(target_arch = "arm")] const FUTEX: c_long = 240;`, and update the `Timespec` comment so `armv7` uses the tested `std` `Mutex`/`Condvar` fallback.
  - In [`mir2rs/src/test.rs`](/mir2rs/src/test.rs) (or `mir2rs-rt/src/test.rs`), align the `cfg` guards on `a_futex_wakes_as_many_as_asked_and_only_of_its_word` to match `rt.rs`'s 64-bit x86-64/aarch64 Linux condition so `armv7` test builds do not reference private `rt::sleepers::wake`.
- **Update pass-cache tool hashing and comments ([`snek/src/tester/passes.rs`](/snek/src/tester/passes.rs), [`snek/src/tester/process.rs`](/snek/src/tester/process.rs), [`snek/src/manifest.rs`](/snek/src/manifest.rs)):**
  - In [`snek/src/tester/passes.rs`](/snek/src/tester/passes.rs), change `TOOLS` from `["rustc", "cc", "ld", "wasmtime", "qemu-arm", "qemu-aarch64"]` to `["rustc", "cc", "ld", "wasmtime", "qemu-x86_64"]` (dropping removed emulators and hashing the exempt `qemu-x86_64` binary used by `no-avx2`/`no-fma`).
  - Update the stale `armv7 in QEMU` comments in [`snek/src/tester/process.rs`](/snek/src/tester/process.rs) (keeping `MOST_CPU = 200` unchanged) and [`snek/src/manifest.rs`](/snek/src/manifest.rs) (`Runner::Armv7`).
- **Restrict Nix devShell QEMU to `qemu-x86_64` on `x86_64` Linux and trim unused Rust targets ([`flake.nix`](/flake.nix), [`rust-toolchain.toml`](/rust-toolchain.toml)):**
  - In [`flake.nix`](/flake.nix) `shell.packages` (or `nix/shells/default.nix` if [`decouple-snek-and-flake-hotspots`](/quest/m9/dag-and-conflicts/decouple-snek-and-flake-hotspots.md) lands first), remove `pkgs.qemu-user` from `lib.optionals isLinux` and add a `lib.optionals (isLinux && pkgs.stdenv.hostPlatform.isx86_64)` entry wrapping only `${pkgs.qemu-user}/bin/qemu-x86_64` via `pkgs.runCommand "qemu-x86_64"`.
  - In [`rust-toolchain.toml`](/rust-toolchain.toml), remove `"aarch64-unknown-linux-musl"` and `"armv7-unknown-linux-musleabihf"`, keeping `"armv7-unknown-linux-gnueabihf"`, `"wasm32-unknown-unknown"`, and `"wasm32-wasip1"`.
- **Update documentation ([`README.md`](/README.md) or split testing/crate docs if [PR #344](https://github.com/kixel-ai/rattle2/pull/344) has landed):**
  - Audit every `armv7`, `NEON`, and `QEMU` testing claim across [`README.md`](/README.md) (using `git grep`, including the testing matrix, 32-bit section, Mac section, SIMD rows, `kuic_*`/`slab`/`moq_wire` rows, and `kongest` note — or their split counterparts if [PR #344](https://github.com/kixel-ai/rattle2/pull/344) has landed) so every claim accurately states:
    - `neon` runs natively on ARM64 Linux (`azure-arm`) and ARM64 macOS (`mini`), and is skipped by `just ci` on x86-64 Linux (run `just on azure-arm test --target neon` when editing `mir2rs/src/simd.rs` or SIMD crates).
    - `armv7` is compile-checked only (`armv7-gnu`, `spike` 32-bit refusal, and `mir2rs`'s `u128` 8-byte alignment refusal) and uses `std`'s futex fallback rather than raw Linux syscall 240; 32-bit runtime test execution runs on `wasm32` (`wasmtime`).
    - `qemu-x86_64` stays only for `no-avx2`/`no-fma` on x86-64 Linux.
- **Verification (tested, not proven):**
  - Rattle proves 64-bit MIR; target matrix selection, native NEON tests, `qemu-x86_64` fallback tests, `std` futex fallback, and `armv7-gnu` cross-compile checks are **tested** only.
  - On x86-64 Linux: verify `command -v qemu-aarch64` and `command -v qemu-arm` fail while `command -v qemu-x86_64` succeeds inside `nix develop`; run `cargo test -p snek -p mir2rs`, `just test --target no-avx2,no-fma,armv7`, and `just ci` via `quest gate`.
  - On ARM64 Linux (`just on azure-arm test --target neon` and `nix develop --command sh -c '! command -v qemu-x86_64 && ! command -v qemu-aarch64 && ! command -v qemu-arm'`): verify `neon` runs natively without QEMU and no `qemu-*` binary is on `PATH`.
  - Note composition: if [`snek-test-caching-and-rt`](/quest/m9/ci-speedup/snek-test-caching-and-rt.md) lands before or after this quest, both compose cleanly (`no-avx2`/`no-fma` build sharing and `mir2rs-rt` extraction are orthogonal; only `rt.rs`/`test.rs` paths move from `mir2rs/src/` to `mir2rs-rt/src/`).

## Hosts

- linux - verifies `qemu-x86_64` (`no-avx2`/`no-fma`) exemption, structural removal of `qemu-aarch64`/`qemu-arm` from the x86-64 devShell, `armv7-gnu` cross-compile/refusal, and `just ci`
- x86_64

## Closes

- [#360](https://github.com/kixel-ai/rattle2/issues/360)

## Related

- [Eliminate snek test translation, cross-compile, and cache-bust overhead](/quest/m9/ci-speedup/snek-test-caching-and-rt.md) - complementary `snek test` caching, `no-avx2`/`no-fma` build sharing, and `mir2rs-rt` extraction
- [Decouple snek registries, backend builds, and flake.nix modules](/quest/m9/dag-and-conflicts/decouple-snek-and-flake-hotspots.md) - moves `shell.packages` to `nix/shells/default.nix` and `RUN_ON_32_BITS` to per-crate `snek.toml`
- [Trim Cargo features, Nix flake inputs, snek rustix, and workspace dep pins](/quest/m9/dep-trim/manifest-and-flake-trims.md) - orthogonal `flake.nix` input deduplication
