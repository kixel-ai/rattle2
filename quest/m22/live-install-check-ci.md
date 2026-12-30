# [S] Live install-check CI across all distribution channels

## Goal

Add `.github/workflows/install-check.yml` (modeled on `kixel-ai/quest/.github/workflows/install-check.yml`) that installs a published `snek-v*` release as a real user would across every supported channel and platform — `install.sh`, `install.ps1`, `brew`, `apt`, `dnf`, `mise`, and Windows `.zip` — verifying `gh attestation verify`, `snek --version`, `snek toolchain --can-prove`, and `snek init` smoke flows on clean GitHub-hosted runners.

Non-goals: running full Rattle proof suites on low-RAM GitHub-hosted runners (which `just ci` covers on our own hosts), or replacing offline unit tests in `just ci`.

## Plan

- **Workflow structure (`.github/workflows/install-check.yml`):**
  - Triggers: `workflow_call` (called automatically after `release.yml` finishes publishing and downstream repo publishers settle) and `workflow_dispatch` with `tag` input (e.g. `snek-v0.4.0`) to re-check any published release.
  - **macOS (`macos-15`, `aarch64-darwin`):**
    - Test `curl -fsSL https://snek.kixel.me/install.sh | sh -s -- --version <ver> --dir <tmp>`
    - Test `brew install kixel-ai/tap/snek` (and `brew test kixel-ai/tap/snek`)
    - Test `mise use -g github:kixel-ai/snek@<tag>`
    - Verify `gh attestation verify` against the downloaded archive.
  - **Linux (`ubuntu-24.04` for `x86_64-linux` and `ubuntu-24.04-arm` for `aarch64-linux`):**
    - Test `curl -fsSL https://snek.kixel.me/install.sh | sh -s -- --version <ver> --dir <tmp>`
    - Test signed APT install inside clean `debian:12` and `ubuntu:22.04` / `ubuntu:24.04` containers using the exact commands documented for users (`curl -fsSL https://snek.kixel.me/apt/snek-keyring.gpg ... && apt-get update && apt-get install -y snek`)
    - Test signed RPM install inside clean `almalinux:9` and `fedora:latest` containers (`curl -fsSL https://snek.kixel.me/rpm/snek.repo -o /etc/yum.repos.d/snek.repo && dnf install -y snek`)
    - Test `mise use -g github:kixel-ai/snek@<tag>`
    - Verify `gh attestation verify` against `.tar.gz`, `.deb`, and `.rpm` release assets.
  - **Windows (`windows-2022`, `x86_64-windows`):**
    - Test `install.ps1` with `-Version <ver> -InstallDir <tmp>`
    - Test direct download + `SHA256SUMS` verification + `Expand-Archive` of `snek-x86_64-windows.zip`
    - Verify `gh attestation verify` against `snek-x86_64-windows.zip`.
  - **Common binary smoke check on every installed binary:**
    - `snek --version` matches `<ver>`.
    - `snek toolchain --can-prove` exits `0` on `x86_64-linux`, `aarch64-linux`, `aarch64-darwin` and `1` on `x86_64-windows`.
    - `snek init demo` (outside any Git repo) creates a valid project; `snek status` and `snek fetch` (on a small fixture) behave as expected.
    - Verify the auto-managed LLVM 23 + Binaryen 133 bundle (`snek toolchain --llvm` + `snek js` without Nix) on the oldest promised Linux containers (`debian:12` / `ubuntu:22.04` and `almalinux:9`) as well as `macos-15` (with `SDKROOT` unset) and `windows-2022`, catching glibc/libstdc++/SDK floor regressions directly in CI.
- **Verification (tested only):**
  - Validate workflow YAML (`actionlint` / `just ci`) and dispatch `install-check.yml` against `snek-v0.4.0` during [`release-snek-v0-4-0.md`](/quest/m22/release-snek-v0-4-0.md).

## Required

- [POSIX shell (`install.sh`) and Windows PowerShell (`install.ps1`) installers](/quest/m22/install-scripts.md) - exercises `install.sh` and `install.ps1`
- [Extend `snek-kixel-me` Worker for `/apt`, `/rpm`, `/mir` and add signed repo publishing](/quest/m22/snek-kixel-me-apt-rpm-mir-worker.md) - exercises signed `apt` and `dnf` installs from `snek.kixel.me`
- [Brew tap (`kixel-ai/homebrew-tap`) and `winget` publishing workflows](/quest/m22/brew-tap-and-winget-publish.md) - exercises `brew install kixel-ai/tap/snek`

## Related

- [Standalone `snek toolchain` and `snek init` project scaffolding](/quest/m22/standalone-toolchain-and-init.md) - exercises `snek init` smoke checks on installed binaries
- [Publish LLVM/Binaryen tool bundles and cut over `mir-url` to `snek.kixel.me/mir`](/quest/m22/publish-tools-bundles-and-mir-cutover.md) - exercises `snek toolchain --llvm` on clean runners
- [Release `snek-v0.4.0` across all channels](/quest/m22/release-snek-v0-4-0.md) - first live release verified by `install-check.yml`
