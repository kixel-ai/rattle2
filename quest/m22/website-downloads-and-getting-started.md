# [S] Publish website download links, install tabs, and getting-started docs

## Goal

Give external visitors clear, one-copy install commands, direct binary download links, verification instructions, and a 30-second getting-started guide on `https://snek.kixel.me` ([`site/public/index.html`](/site/public/index.html)), [`README.md`](/README.md), [`docs/proving.md`](/docs/proving.md), and [`site/public/llms.txt`](/site/public/llms.txt) once every `snek-v0.4.0` channel is live.

Non-goals: adding a JS build pipeline or framework to `site/` (keep zero-build static HTML/CSS/JS), hardcoding version strings in `index.html` that go stale on every release (use `/releases/latest/download/...` and package managers), or softening the proven-vs-tested claims on the page.

## Plan

- **Website ([`site/public/index.html`](/site/public/index.html), [`site/public/style.css`](/site/public/style.css), [`site/public/snek.js`](/site/public/snek.js)):**
  - Make it look great within the existing violet / night / mist / lime visual system (Gabarito + JetBrains Mono, responsive mobile/desktop grid, accessible keyboard tabs):
  - Update the hero's secondary CTA from the contributor-only `README.md#quickstart` link to **`Install`** (`href="#install"`), keeping `Copy agent prompt` as the primary CTA, and add an `Install` nav link beside `GitHub` in the header.
  - Add an **`#install`** section right after the `.targets` strip using the site's native radio `.tabs` pattern plus a copy-to-clipboard button on each command block (matching `[data-prompt]`'s fallback UX in `snek.js`):
    - **macOS (Apple Silicon):** `brew install kixel-ai/tap/snek` and `curl -fsSL https://snek.kixel.me/install.sh | sh` (noting both avoid browser Gatekeeper quarantine; Apple Silicon proves natively, and hosted `--executable` builds use Xcode Command Line Tools via `xcode-select --install`).
    - **Linux:** one-line `curl -fsSL https://snek.kixel.me/install.sh | sh`, Debian/Ubuntu APT setup (`https://snek.kixel.me/apt/snek-keyring.gpg` + `deb [signed-by=...] https://snek.kixel.me/apt stable main` + `sudo apt update && sudo apt install snek`), and Fedora/RHEL/openSUSE RPM setup (`sudo curl -fsSL https://snek.kixel.me/rpm/snek.repo -o /etc/yum.repos.d/snek.repo && sudo dnf install snek`), noting x86-64 and ARM64 prove natively (static `snek` runs on any Linux; `x86_64` runner setup and ARM64 hosted executables use `gcc`/libc dev headers, and auto-managed LLVM 23 + Binaryen 133 bundles support Debian 12+, Ubuntu 22.04+, Fedora 39+, RHEL/Rocky/AlmaLinux 9+; musl-only or older Linux use Nix or system LLVM 23).
    - **Windows:** `winget install kixel-ai.snek` and `irm https://snek.kixel.me/install.ps1 | iex` (noting Windows fetches proven MIR and builds Rust/FFI/Wasm; proving runs on Linux or Apple Silicon).
    - **Nix & mise:** `nix profile add github:kixel-ai/snek` (and `nix run github:kixel-ai/snek -- --help`, bundling LLVM 23 + Binaryen 133) and `mise use -g github:kixel-ai/snek`.
    - **Direct downloads:** clean download table linking directly to `/releases/latest/download/snek-aarch64-darwin.tar.gz`, `snek-x86_64-linux.tar.gz`, `snek-aarch64-linux.tar.gz`, `snek-x86_64-windows.zip`, plus [GitHub Releases](https://github.com/kixel-ai/snek/releases/latest) for `.deb`, `.rpm`, and `SHA256SUMS`, with `gh attestation verify` verification command and macOS `xattr -d com.apple.quarantine snek` note for unsigned browser downloads.
  - Add a compact **"First proof in 30 seconds"** getting-started block right beside/below the install tabs (`snek init demo && cd demo`, `snek toolchain`, `snek prove --write demo`, then `snek rs emit demo` / `snek js demo` / `snek ffi demo --lang python`), explaining that `snek` auto-fetches its pinned LLVM 23 + Binaryen 133 bundle on demand and stating clearly what is proven (64-bit MIR) vs only tested (installers, bundles, and codegen).
- **Documentation & agent instructions:**
  - Reorder [`README.md`](/README.md) so **Install** and **Quickstart (new project)** come first for external users (`brew`, `apt`, `dnf`, `winget`, `install.sh`/`install.ps1`, `nix profile add`, `snek init` -> `snek prove`), followed by a clear **Developing snek** subsection (`nix develop --command just ci`, `just toolchain`, etc.).
  - Update [`docs/proving.md`](/docs/proving.md) ("In another repository") to cover all install channels, `snek init`, standalone `snek toolchain` / `--llvm`, and `https://snek.kixel.me/mir`.
  - Update [`site/public/llms.txt`](/site/public/llms.txt) so agents know how to install `snek` (`brew`, `apt`, `dnf`, `install.sh`, `install.ps1`, `nix`), run `snek init`, and run `snek toolchain` without cloning `kixel-ai/snek`.
- **Verification (tested only):**
  - Run `just docs` (validates internal links and regenerates catalog/index) and `just ci`.
  - Visually inspect `just site` (`http://127.0.0.1:8788`) on desktop and mobile viewports (dark/light contrast, tab switching, copy buttons, no horizontal overflow), and curl-check every external download URL on the page (`200`/`302`) before merging so `site.yml` deploys a 100% live page to `https://snek.kixel.me`.

## Required

- [Release `snek-v0.4.0` across all distribution channels](/quest/m22/release-snek-v0-4-0.md) - every download link, package manager command, and `snek init` / auto-managed LLVM flow must be live before `site.yml` publishes them on `snek.kixel.me`
