# [M] Enable snek test on Windows hosts for native and wasm32 targets

## Goal

Remove the `#[cfg(unix)]` gate compiling `snek test` out on Windows hosts so Windows x64/ARM64 contributors can run `snek test` natively for host targets (`debug`, `release`, `scalar`, `avx2`/`neon`) and WebAssembly (`wasm32`, `simd128`, `web`), while cleanly reporting Linux/Unix-only targets (`asan`, `tsan`, `miri`, `no-avx2`, `no-fma`, `armv7`) as `foreign` on Windows.

Non-goals: running Rattle proofs (`snek prove`) on Windows (Rattle's binary and `bwrap` sandbox are x86-64 Linux only), enabling ASan/TSan/Miri on Windows MSVC, or removing `qemu-aarch64`/`qemu-arm` on Linux/macOS (owned by [`drop-qemu-arm-emulation.md`](/quest/m9/drop-qemu-arm-emulation.md)).

## Plan

### Verified defects

- [`snek/src/main.rs`](/snek/src/main.rs) (lines 53–54, 323, 1436, 1505) and [`snek/src/rs.rs`](/snek/src/rs.rs) (line 195) gate `mod tester` and the `snek test` CLI subcommand behind `#[cfg(all(unix, feature = "rs"))]`, making `snek test` completely unavailable on Windows even though `mir2rs`, `rustc`, and `wasmtime` all run natively there.
- Four small Unix-only seams inside `snek/src/tester/` block compilation on Windows:
  1. [`snek/src/tester/process.rs`](/snek/src/tester/process.rs) (lines 4, 39–55, 89, 112): uses `CommandExt::process_group(0)`, `crate::unix::kill_process_group`, `crate::unix::leave_no_cores`, and `signal_hook::iterator::Signals` (`SIGHUP`/`SIGINT`/`SIGTERM`).
  2. [`snek/src/tester/environment.rs`](/snek/src/tester/environment.rs) (lines 69, 98, 105, 115): uses `std::os::unix::fs::PermissionsExt` (`0o111`) in `which()`, `sh -c "ulimit -S -t 200 && exec \"$@\""` in `limited()`, and `ExitStatusExt::signal()` to detect `SIGXCPU` timeout kills.
  3. [`snek/src/tester/checkout.rs`](/snek/src/tester/checkout.rs) (line 90): uses `std::os::unix::fs::MetadataExt::ino()` in the file-change stamp tuple `(modified, len, ino)`.
  4. [`snek/src/testing/targets.rs`](/snek/src/testing/targets.rs) (lines 250–252, 314–317 `all()`; lines 379–388 `foreign()`): `foreign()` does not mark `asan`, `tsan`, or `miri` (which requires the Linux/macOS Nix `#nightly` shell) as `foreign` on Windows (`host.os == "windows"`), and `all()` hardcodes `neon` to `aarch64-unknown-linux-musl` + `qemu-aarch64` whenever `!is_arm_linux` — so allowing `neon` on Windows ARM64 without updating `all()` would cross-compile a Linux binary and try to run `qemu-aarch64`.

### Implementation

- **Isolate OS process/signal/timeout helpers behind a small `tester/platform` module:**
  - Keep existing Unix behavior unchanged in `tester/platform/unix.rs` (`process_group(0)`, `kill_process_group`, `leave_no_cores`, `signal_hook`, `ulimit -S -t`, `PermissionsExt`, `ExitStatusExt::signal`).
  - Implement `tester/platform/windows.rs` (using minimal `[target.'cfg(windows)'.dependencies]` `windows-sys` features `Win32_System_JobObjects`, `Win32_System_Threading`, `Win32_System_Console`, `Win32_Foundation`):
    - Assign each spawned test child to a Win32 Job Object configured with `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` so closing/terminating the job kills the entire descendant tree cleanly (matching Unix process groups).
    - Register a `SetConsoleCtrlHandler` handler that signals cancellation and terminates active child jobs on Ctrl-C / Ctrl-Break.
    - Enforce `MOST_CPU` timeout on Windows via Job Object per-job user-time limit (`JOB_OBJECT_LIMIT_JOB_TIME` / wall-time watchdog calling `TerminateJobObject` and returning the dedicated timeout verdict).
    - Update `which()` on Windows to search `PATHEXT` (`.exe`, `.cmd`, `.bat`) without checking Unix mode bits `0o111`.
- **Portable file stamp ([`snek/src/tester/checkout.rs`](/snek/src/tester/checkout.rs), line 90):**
  - Replace `(SystemTime, u64, u64)` with a small `FileStamp` struct storing `(modified, len)` plus `ino` on `#[cfg(unix)]` (and `creation_time()` / `file_attributes()` on `#[cfg(windows)]`), preserving exact Unix cache semantics while compiling cleanly on Windows.
- **Target matrix for Windows hosts ([`snek/src/testing/targets.rs`](/snek/src/testing/targets.rs), lines 250–252, 314–317, 379–388):**
  - In `all(host)`: when `host.os == "windows" && host.arch == "aarch64"`, configure `neon` as plain `vectors("neon", "")` (host triple, `emulator: None`, matching [`drop-qemu-arm-emulation.md`](/quest/m9/drop-qemu-arm-emulation.md)'s native host-triple pattern so both quests compose cleanly regardless of merge order) instead of `.linked_for("aarch64-unknown-linux-musl")` with `qemu-aarch64`.
  - In `foreign(host, target)`: when `host.os == "windows"`, return `Some("it needs a Unix toolchain")` for `asan`, `tsan`, and `miri`, allow `neon` natively on `host.arch == "aarch64"` (`Some("it needs an aarch64 CPU")` on non-ARM64 Windows), and keep `no-avx2`, `no-fma`, and `armv7` marked foreign on Windows.
  - Remove the `unix` condition from `#[cfg(feature = "rs")] mod tester;` and `snek test` command dispatch in [`snek/src/main.rs`](/snek/src/main.rs) and [`snek/src/rs.rs`](/snek/src/rs.rs) (keeping `mod unix;` under `#[cfg(unix)]`).
- **Tests:**
  - Extend [`snek/src/testing/targets/test.rs`](/snek/src/testing/targets/test.rs) with `Host { os: "windows", arch: "x86_64" }` and `Host { os: "windows", arch: "aarch64" }` assertions confirming default targets select `debug`, `release`, `scalar`, host SIMD (`avx2` on x86_64; native `neon` with `emulator == None` and `triple == None` on aarch64), `wasm32`, `simd128`, `web`, and `armv7-gnu`, while skipping `asan`, `tsan`, `miri`, `no-avx2`, `no-fma`, and `armv7` with clear reasons.
  - Verify `cargo check -p snek` and `snek test` on a Windows host (including timeout kill and child-tree cleanup).
- **Proven vs tested:** Rattle proves 64-bit MIR; `snek test` process management, caching, and target execution on Windows are **tested** only.

## Related

- [Fix Windows path/shell assumptions and GNU-only script flags in snek and CI helpers](/quest/m9/snek-windows-path-and-script-portability.md) - fixes underlying Windows path parsing in `snek` used by `snek test`
- [Drop qemu-aarch64 and qemu-arm emulation in favor of native arm64 and pi public-aarch32 CI](/quest/m9/drop-qemu-arm-emulation.md) - edits the same `foreign()` target selector in `snek/src/testing/targets.rs`

## Hosts

- linux - runs `snek` unit tests and `just ci` to ensure zero Unix regressions
- windows - compiles and executes `snek test` natively on Windows x64/ARM64
