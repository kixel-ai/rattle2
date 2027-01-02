# [S] Publish LLVM and Binaryen bundles and cut over mir-url to snek.kixel.me

## Goal

Seed `https://snek.kixel.me/mir` with the current Rattle `stdlib-*.tar.zst` bundles and repo `.rpkg.zst`/`.lines.zst` objects, build and publish the initial 4 platform LLVM 23 + Binaryen 133 bundles (`tools-<sha256>.tar.zst`), commit `[tools.hosts]` hashes and `mir-url = "https://snek.kixel.me/mir"` in root [`snek.toml`](/snek.toml), and prove end-to-end that `snek c`, `snek js`, `snek ffi pack`, and ARM64 hosted builds succeed completely outside Nix.

Non-goals: modifying or retiring `https://mir.moq.dev` (which stays live for `moq-dev/moq` and `moq-dev/kodecs`), or changing Rattle's proof boundary.

## Plan

Decided 2027-01-02 (maintainer, `/quest-run`): ✅ point the `mir-write` environment at `snek-mir`. It is a bucket of its own, which the Worker of `snek.kixel.me` serves. The environment had the key of `mir-moq-dev`, and now has one that reads and writes `snek-mir` only. Until the cutover, `just mir --upload` keeps writing to `mir.moq.dev` with the `SNEK_R2_*` keys of `bws`. That covers `tools-bundle.yml`, but not the seeding and local uploads below, which need a key in `bws`. The first [bundle run](https://github.com/kixel-ai/snek/actions/runs/53257715567) with `upload=true` started on 2027-01-02.

- **Seed `snek-mir` R2 bucket:**
  - If `snek-mir` is a dedicated bucket (rather than an alias to the existing `mir.moq.dev` bucket), copy all pinned `stdlib-*.tar.zst` archives and every currently committed `.rpkg.zst` and `.lines.zst` object referenced by `rattle/*/mir/` into `snek-mir` via `rclone copy` / `snek upload`. Verify `snek upload --check` passes against `https://snek.kixel.me/mir`.
- **Build & publish the 4 platform LLVM 23 + Binaryen 133 bundles:**
  - Run `.github/workflows/tools-bundle.yml` on `main` with `upload=true` to produce and create-only upload `tools-<sha256>.tar.zst` for `x86_64-linux`, `aarch64-linux`, `aarch64-darwin`, and `x86_64-windows` to `snek-mir`.
  - Record each platform's SHA-256 under `[tools.hosts.<platform>]` in root [`snek.toml`](/snek.toml) and update `mir-url = "https://snek.kixel.me/mir"` in root `snek.toml`, [`snek/tests/standalone.sh`](/snek/tests/standalone.sh), and [`docs/proving.md`](/docs/proving.md) (because `snek init` and standalone `snek toolchain` read embedded `snek.toml`, they switch automatically).
  - Note: local `just mir --upload` needs a `snek-mir` key in `bws` before the cutover. `mir-write` has its own.
- **End-to-end off-Nix verification (tested only; Rattle proofs stop at 64-bit MIR):**
  - On `x86_64-linux`, `aarch64-linux`, and `aarch64-darwin` with a stripped `PATH` (no Nix, no system LLVM/Binaryen, and `SDKROOT` unset on macOS):
    - Run `snek toolchain --all` into a fresh `XDG_CACHE_HOME` and verify both `stdlib-*.tar.zst` and `tools-*.tar.zst` download from `https://snek.kixel.me/mir` and pass SHA-256 checks.
    - Run `snek init demo` (outside any Git repo), `snek prove --write demo`, `snek js demo`, `snek ffi demo --lang c` + `snek c demo_c`, and (on ARM64 Linux and Apple Silicon macOS with `SDKROOT` unset) `snek prove --executable demo` using only the auto-managed cache.
    - Verify downstream `mir-url` isolation: inside a throwaway repo setting `mir-url = "https://mir.moq.dev"` with no `[tools]` (and no `[rattle]`), confirm inherited `tools-*.tar.zst` and `stdlib-*.tar.zst` fetch from `https://snek.kixel.me/mir` while crate `.rpkg.zst` packages still fetch from `https://mir.moq.dev`.
  - Run full `just ci` confirming no regressions in `snek` or `mir/sources.sha256` (`mir-url` is not part of `sources.sha256`).

## Waiting

- Maintainer (action): unlock Bitwarden so that a read and write key for the `snek-mir` bucket can be saved in `bws` as `SNEK_MIR_R2_ACCESS_KEY_ID` and `SNEK_MIR_R2_SECRET_ACCESS_KEY` (project `Deploy`), or add it there yourself. Verify with `bws exists SNEK_MIR_R2_ACCESS_KEY_ID`.

## Related

- [Release `snek-v0.4.0` across all channels](/quest/m22/release-snek-v0-4-0.md) - ships the cutover and pinned `[tools.hosts]` hashes to users

## Hosts

- linux
- macos - verify relocatable `aarch64-darwin` LLVM 23 + Binaryen 133 bundle off Nix
- x86_64
- aarch64
