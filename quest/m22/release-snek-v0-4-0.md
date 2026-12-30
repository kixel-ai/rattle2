# [XS] Release snek-v0.4.0 across all distribution channels

## Goal

Publish `snek-v0.4.0` from `main` via [`.github/workflows/release.yml`](/.github/workflows/release.yml) with all new packages and channels live (GitHub Release tarballs + Windows `.zip` + `.deb` + `.rpm` + attestations, `kixel-ai/homebrew-tap`, signed `https://snek.kixel.me/apt` and `https://snek.kixel.me/rpm`, `winget` `kixel-ai.snek` bootstrap, auto-managed LLVM 23 + Binaryen 133 bundles from `https://snek.kixel.me/mir`, standalone `snek toolchain`, and `snek init`), confirm `install-check.yml` passes green, and file downstream pin-update issues in `moq-dev/moq` and `moq-dev/kodecs`.

Non-goals: replacing or delaying [`/quest/m19/release-snek-v0-3-0.md`](/quest/m19/release-snek-v0-3-0.md) (which ships macOS proving first as `snek-v0.3.0`), or publishing website copy before `snek-v0.4.0` channels pass live verification (handled next in [`website-downloads-and-getting-started.md`](/quest/m22/website-downloads-and-getting-started.md)).

## Plan

- Confirm [`/quest/m19/release-snek-v0-3-0.md`](/quest/m19/release-snek-v0-3-0.md) has shipped (or bump past whatever latest `snek-v*` release exists).
- Trigger `gh workflow run release.yml --ref main -f version=0.4.0` and wait for:
  - All 4 platform builds + `.deb`/`.rpm` checks + `SHA256SUMS` + `actions/attest-build-provenance` + `gh release create snek-v0.4.0 --latest`.
  - Dispatched publishers: `release-brew.yml` (`kixel-ai/homebrew-tap`), `apt-repo.yml` (`https://snek.kixel.me/apt`), and `rpm-repo.yml` (`https://snek.kixel.me/rpm`).
- Bootstrap the one-time initial `microsoft/winget-pkgs` manifest PR for `kixel-ai.snek` (pointing at `snek-x86_64-windows.zip` on `snek-v0.4.0`) so subsequent releases auto-submit through `release-winget.yml`.
- Run `.github/workflows/install-check.yml` for `tag=snek-v0.4.0` and confirm every channel (`install.sh`, `install.ps1`, `brew`, `apt`, `dnf`, `mise`, Windows `.zip`, `gh attestation verify`) passes green.
- File follow-up issues in `moq-dev/moq` and `moq-dev/kodecs` noting the `kixel-ai/rattle2` -> `kixel-ai/snek` URL update and Windows `.tar.gz` -> `.zip` change when bumping past `snek-v0.2.0` (per `AGENTS.md`), and file a launch-promotion reminder issue on `kixel-ai/snek` once `website-downloads-and-getting-started.md` lands.
- Note what is proven vs tested: release artifacts, installers, package repositories, and `install-check.yml` are **tested only**; Rattle MIR proofs were verified on `main` prior to release.

## Waiting

- Maintainer (action): trigger `gh workflow run release.yml --ref main -f version=0.4.0`, submit the one-time initial `kixel-ai.snek` PR to `microsoft/winget-pkgs` via `wingetcreate new`, and confirm `install-check.yml` passes for `snek-v0.4.0` — verify with `gh release view snek-v0.4.0` and `gh run list --workflow install-check.yml`.

## Required

- [Standalone `snek toolchain` and `snek init` project scaffolding](/quest/m22/standalone-toolchain-and-init.md) - ships `snek init` and standalone `snek toolchain` in `v0.4.0`
- [Publish LLVM/Binaryen tool bundles and cut over `mir-url` to `snek.kixel.me/mir`](/quest/m22/publish-tools-bundles-and-mir-cutover.md) - ships pinned `[tools.hosts]` bundles and `snek.kixel.me/mir` default in `v0.4.0`
- [Live install-check CI across all distribution channels](/quest/m22/live-install-check-ci.md) - verifies all channels live on `v0.4.0`

## Related

- [Release snek-v0.3.0 with macOS proving and universal LLVM backend fallback](/quest/m19/release-snek-v0-3-0.md) - ships macOS proving first as `snek-v0.3.0`
- [Publish website download links, install tabs, and getting-started docs](/quest/m22/website-downloads-and-getting-started.md) - unblocks immediately once `snek-v0.4.0` is live
