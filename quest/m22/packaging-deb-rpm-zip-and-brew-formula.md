# [M] Native deb, rpm, Windows zip, Homebrew formula, and Nix default package

## Goal

Upgrade [`snek/release.sh`](/snek/release.sh), [`.github/workflows/release.yml`](/.github/workflows/release.yml), [`flake.nix`](/flake.nix), and [`snek/package.nix`](/snek/package.nix) so every `snek` release builds, smoke-tests, checksums, and attests static Linux `.tar.gz`/`.deb`/`.rpm`, Apple Silicon macOS `.tar.gz`, and Windows `.zip`, renders the Homebrew formula for `kixel-ai/homebrew-tap`, and makes `nix profile add github:kixel-ai/snek` work directly with all required LLVM tools.

Non-goals: pushing to `kixel-ai/homebrew-tap` or `winget-pkgs` (handled in [`brew-tap-and-winget-publish.md`](/quest/m22/brew-tap-and-winget-publish.md)), hosting APT/RPM repo metadata on Cloudflare R2 (handled in [`snek-kixel-me-apt-rpm-mir-worker.md`](/quest/m22/snek-kixel-me-apt-rpm-mir-worker.md)), Apple Developer ID notarization, or expanding beyond the 4 settled targets.

## Plan

- **Windows `.zip` & archive naming (`snek/release.sh`):**
  - Keep `snek-x86_64-linux.tar.gz` (static musl), `snek-aarch64-linux.tar.gz` (static musl), and `snek-aarch64-darwin.tar.gz` containing `snek`, `COPYRIGHT`, `LICENSE-APACHE`, `LICENSE-MIT`.
  - Switch `x86_64-windows` from `.tar.gz` to `snek-x86_64-windows.zip` (containing `snek.exe`, `COPYRIGHT`, `LICENSE-APACHE`, `LICENSE-MIT`) for native Windows Explorer, PowerShell `Expand-Archive`, and `winget` compatibility. Update `release.yml`'s Windows test step to unpack the `.zip`.
- **`.deb` and `.rpm` packaging (`packaging/snek/nfpm.yaml`):**
  - Add `packaging/snek/nfpm.yaml` (modeled on `moq-dev/moq`'s `nfpm.yaml`) driven by `VERSION`, `ARCH`, and `BINARY_PATH`:
    - Installs `/usr/bin/snek` (`0755`) and `COPYRIGHT`, `LICENSE-APACHE`, `LICENSE-MIT` under `/usr/share/doc/snek/` (`0644`).
    - Because the Linux `snek` binaries are static musl (`x86_64-unknown-linux-musl`, `aarch64-unknown-linux-musl`), `snek` itself declares zero glibc dependency (proving, `check`, `rs`, `ffi` codegen, and `fetch` run on any Linux distro, including older glibc distros and Alpine). Document clearly that the optional auto-managed Linux LLVM 23 + Binaryen 133 bundles (`snek c`/`js`/`ffi pack`/ARM64 `--executable`) require glibc at or above the floor verified by `tools-bundle.yml` (targeting Debian 12+, Ubuntu 22.04+, Fedora 39+, RHEL/Rocky/AlmaLinux 9+; musl-only or older-glibc hosts use Nix or system LLVM 23).
    - Declare `depends: [curl, git, ca-certificates]` (needed by `snek toolchain`, `snek fetch`, and external Git pins) and `recommends: [gcc]` (pulling in `cc` + `libc6-dev`/`glibc-devel` for `x86_64` `snek_runner` linking and ARM64 hosted executable builds, while letting minimal installs run `fetch`/`rs`/`ffi` cleanly).
  - Build `snek_${VERSION}_amd64.deb`, `snek_${VERSION}_arm64.deb`, `snek-${VERSION}-1.x86_64.rpm`, and `snek-${VERSION}-1.aarch64.rpm` inside `release.yml`'s Linux build jobs using pinned `nfpm`.
  - Smoke-test installing each `.deb` (`dpkg -i` + `snek --version` + `snek toolchain --can-prove`) on Ubuntu and verifying `.rpm` metadata/install (`rpm -qip` / container `dnf install` or `rpm --install`) before upload.
- **Homebrew formula template & renderer:**
  - Add `.github/homebrew/Formula/snek.rb.tmpl` and a small renderer script (`packaging/render-brew.py` or `.sh`) computing SHA-256s from the built `aarch64-darwin`, `aarch64-linux`, and `x86_64-linux` tarballs:
    - Installs `bin.install "snek"` and doc licenses (`doc.install "COPYRIGHT", "LICENSE-APACHE", "LICENSE-MIT"`).
    - Formula `test` block asserts `snek --version` matches the formula version and `snek toolchain --can-prove` exits 0.
  - Validate formula rendering in `release.yml` (including on non-`main` dry-run branches) and in local `just ci` tests.
- **Release workflow upgrades ([`.github/workflows/release.yml`](/.github/workflows/release.yml)):**
  - Keep explicit `workflow_dispatch` (no push/schedule auto-publish). Support explicit `version` (e.g. `0.4.0`) and validate semver format as today.
  - Compute `SHA256SUMS` over all archives and packages (`snek-*.tar.gz`, `snek-*.zip`, `snek_*.deb`, `snek-*.rpm`), attest every subject with `actions/attest-build-provenance` before `gh release create`, and attach all files to `snek-v${VERSION}`.
- **Nix flake polish ([`flake.nix`](/flake.nix) and [`snek/package.nix`](/snek/package.nix)):**
  - Expose `packages.default = packages.snek;` in `flake.nix` so `nix profile add github:kixel-ai/snek` and `nix run github:kixel-ai/snek -- --help` work without `#snek`.
  - Add the missing LLVM 23 tools (`llvm-lto2`, `dsymutil`, `llvm-objcopy`, `llvm-strip`) to `snek/package.nix`'s `libexec/snek-tools` wrapper so Nix-installed `snek` supports macOS/Windows ThinLTO and `snek c --debug` cleanly.
- **Verification (tested only; Rattle proofs stop at 64-bit MIR):**
  - Run `just ci`, verify `nix build .#default` and `nix run . -- --version`, test `nfpm` `.deb`/`.rpm` generation + Homebrew formula renderer locally, and run a non-`main` `workflow_dispatch` dry-run of `release.yml` confirming all 4 platform builds, `.deb`/`.rpm` checks, `.zip` unpack, and formula render succeed.

## Related

- [Brew tap (`kixel-ai/homebrew-tap`) and `winget` publishing workflows](/quest/m22/brew-tap-and-winget-publish.md) - consumes the rendered Homebrew formula and Windows `.zip`
- [Extend `snek-kixel-me` Worker for `/apt`, `/rpm`, `/mir` and add signed repo publishing](/quest/m22/snek-kixel-me-apt-rpm-mir-worker.md) - consumes the `.deb` and `.rpm` assets from `release.yml`
- [Release `snek-v0.4.0` across all channels](/quest/m22/release-snek-v0-4-0.md) - files downstream issues in `moq-dev/moq` and `moq-dev/kodecs` for Windows `.tar.gz` -> `.zip` when bumping past `snek-v0.2.0`
