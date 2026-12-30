# [S] Proof-canary snek release archives on self-hosted runners before promoting --latest

## Goal

Eliminate the blast-radius gap in [`.github/workflows/release.yml`](/.github/workflows/release.yml) where release archives are smoke-tested only with `SNEK_STANDALONE_PROVE=0` (because GitHub-hosted runners lack RAM for Rattle proofs) and promoted straight to `--latest`: add a `main`-only self-hosted `canary` job between `build` and `publish` that downloads the built `x86_64-linux` and `aarch64-linux` release tarballs, verifies `snek/tests/standalone.sh` with real Rattle proving (`SNEK_STANDALONE_PROVE=1`) on `public-async` and `public-async-arm64`, and smoke-checks a pinned external consumer crate before `publish` creates the GitHub Release and flips `--latest`.

Non-goals: moving the four archive `build` jobs off GitHub-hosted runners (keeping clean reproducible builds on `ubuntu-24.04`, `ubuntu-24.04-arm`, `macos-15`, and `windows-2022` per `HOSTS.md`), adding Windows or x86-64 macOS proving, or cutting a release inside this PR.

## Plan

Decided 2026-12-29 (maintainer, `/quest-plan` vision/agents audit):
- ✅ Gate `release.yml`'s `publish` job behind a `main`-only self-hosted proof canary (`public-async` for `x86_64-linux` + `public-async-arm64` for `aarch64-linux`, with `SNEK_STANDALONE_PROVE=1` and a pinned external consumer smoke check) once [`kixel-ai/dotfiles#2035`](https://github.com/kixel-ai/dotfiles/issues/2035) allowlists `snek/.github/workflows/release.yml@refs/heads/main` (rejected: continuing to promote `snek` releases to `--latest` with `SNEK_STANDALONE_PROVE=0`; paying for larger hosted runners without Nix/mbx cache).

Verified baseline on `main`:
- [`.github/workflows/release.yml`](/.github/workflows/release.yml) lines 72–91 run `snek/tests/standalone.sh` with `SNEK_STANDALONE_PROVE: "0"` on all four hosted runners, and `publish` depends only on `needs: build`.
- `HOSTS.md` allows `main`-only self-hosted runner jobs for allowlisted `kixel-ai` workflows; non-`main` `workflow_dispatch` dry runs must not target `public-async` / `public-async-arm64`.

Implementation steps:

1. **Add `canary` matrix job to [`.github/workflows/release.yml`](/.github/workflows/release.yml):**
   - Trigger `canary` only when `github.repository == 'kixel-ai/snek' && github.ref == 'refs/heads/main'` (`needs: build`), with a two-entry matrix:
     - `x86_64-linux` on `[self-hosted, public-async]`
     - `aarch64-linux` on `[self-hosted, public-async-arm64]`
   - Download the matching `snek-${{ matrix.platform }}.tar.gz` artifact, extract the release binary, and run:
     - `SNEK_STANDALONE_PROVE=1 snek/tests/standalone.sh "$program"` (real `snek toolchain` download from `mir.moq.dev`, real Rattle proof, `snek rs` emit, `snek ffi` pack, and `snek prove --check`).
     - A pinned external-repo consumer smoke test (`snek fetch` + `snek prove --check` on a small pinned `moq-dev/kodecs` or `snek` standalone fixture checkout in `.tmp/`) verifying the released binary proves external crates cleanly with zero host scripts.
   - Keep `permissions: contents: read` on `canary` (minimal privileges; `contents: write` / `attestations: write` remain strictly on `publish`).
2. **Gate `publish` on `canary`:**
   - Update `publish` to `needs: [build, canary]` so no release archive can be attested or promoted to `--latest` if either Linux architecture's real proof canary fails.
   - Preserve non-`main` `workflow_dispatch` dry runs (skipping `canary` and `publish` cleanly when `github.ref != 'refs/heads/main'`).
3. **Verification (proven vs tested):**
   - **Proven:** The canary executes real Rattle 64-bit MIR proofs inside `standalone.sh` using the pinned stdlib bundle; the workflow orchestration, release packaging, and archive download are **tested only**.
   - Validate workflow YAML syntax + `quest check` + `just ci`, and test with a non-`main` `workflow_dispatch` dry run before the next tagged release.

## Waiting

- kixel-ai/dotfiles: allowlist `snek/.github/workflows/release.yml@refs/heads/main` on `('public-async', 'kixel-ai')` and `('public-async-arm64', 'kixel-ai')` in `py/dotfiles/cli/repo_settings.py` and apply ([`kixel-ai/dotfiles#2035`](https://github.com/kixel-ai/dotfiles/issues/2035)). Check `gh issue view 2035 --repo kixel-ai/dotfiles --json state`.

## Related

- [Release snek-v0.3.0 with macOS proving and universal LLVM backend fallback](/quest/m19/release-snek-v0-3-0.md) - next release that benefits from proof-canaried promotion

## Hosts

- linux - validates workflow syntax and `SNEK_STANDALONE_PROVE=1 snek/tests/standalone.sh` locally
- x86_64
- aarch64
