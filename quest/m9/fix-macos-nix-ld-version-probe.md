# [S] Fix macOS Nix dev-shell ld version probe in snek sandbox

## Goal

Fix `snek/src/sandbox.rs:142-146` so `snek prove` on ARM64 macOS inside the Nix dev shell queries `ld`'s version with a flag combination that exits 0 (never ignoring exit status), keeping the `image_tools` cache digest fail-closed and deterministic, and add a macOS test covering the probe.

Non-goals: ignoring `ld`'s exit status, weakening `image_tools` cache-key attestation for foreign image builds, or changing Linux `ld --version` behavior.

## Plan

Triage (2026-12-31, `/quest-import` for [`#826`](https://github.com/kixel-ai/snek/issues/826)): plan as a `[S]` macOS-hosted quest because verifying the Nix dev shell's Darwin `ld` wrapper requires an `aarch64-darwin` host.

Verified baseline on `main`:
- [`snek/src/main.rs:679-684`](/snek/src/main.rs#L679-L684) sets `need_image_tools` whenever any crate in the manifest declares `[foreign]` and passes it to `Sandbox::new_with_images`.
- [`snek/src/sandbox.rs:89-109,137-155`](/snek/src/sandbox.rs#L89-L109) runs `tool_version("ld", &["-v"])` when `cfg!(target_os = "macos")` and fails closed (`ensure!(output.status.success(), ...)`) with `error: ld failed while reading its version: 1`. Inside this repo's ARM64 macOS Nix dev shell, `ld -v` prints its version and search paths and exits 1 with `ld: warning: -arch not specified` and `ld: no object files specified`.

Implementation steps:

1. **Fix the macOS `ld` version probe in [`snek/src/sandbox.rs`](/snek/src/sandbox.rs):**
   - On ARM64 macOS inside `nix develop`, verify which `ld` invocation (for example `ld -arch arm64 -v` / `ld -arch <host-arch> -v` or the Nix `ld` wrapper's version query) prints the linker version and exits 0 on both Nix-wrapped `ld` and Apple's stock `/usr/bin/ld` (Command Line Tools / Xcode).
   - Keep `tool_version` fail-closed on non-zero exit status (never silently accept exit 1), and verify whether `need_image_tools` in [`snek/src/main.rs:679`](/snek/src/main.rs#L679) should remain repository-wide or stay untouched so cache keys stay invariant.
2. **Add regression tests:**
   - Add a unit test in `snek` covering the macOS `ld` probe (including a fake failing `ld` negative control proving non-zero exit is still refused).
   - Verify `nix develop --command rattle/snek.sh prove --check rattle/spike` passes on ARM64 macOS without any `PATH` wrapper and matches committed MIR.
3. **Verification (proven vs SMT-validated vs tested):**
   - **Proven / SMT-validated:** unchanged (host Rust sandbox version-probe code only; no `.rt`, `.antt`, or MIR changes).
   - **Tested only:** `cargo test -p snek` (including new probe + negative-control test), `nix develop --command rattle/snek.sh prove --check rattle/spike` on ARM64 macOS, and `just ci`.

## Closes

- [snek prove fails on ARM64 macOS because the dev shell's ld -v exits 1](https://github.com/kixel-ai/snek/issues/826)

## Hosts

- macos - reproduces and verifies Nix dev-shell `ld` wrapper + Apple `ld` behavior
- aarch64
