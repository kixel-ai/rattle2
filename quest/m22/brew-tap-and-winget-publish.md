# [S] Homebrew tap and winget publishing workflows

## Goal

Automate publishing every `snek-v*` GitHub Release to `kixel-ai/homebrew-tap` (`brew install kixel-ai/tap/snek`) and `microsoft/winget-pkgs` (`winget install kixel-ai.snek` via `kixelated/winget-pkgs`), dispatched automatically from [`.github/workflows/release.yml`](/.github/workflows/release.yml) on `main`.

Non-goals: hosting APT/RPM Workers inside `kixel-ai/homebrew-tap` (keep the tap repo small so `brew tap kixel-ai/tap` stays fast), submitting Homebrew core PRs, or expanding release targets beyond the 4 settled platforms.

## Plan

Decided 2027-01-02 (maintainer, `/quest-run`): ✅ set up the publishing access through the browser. The GitHub App `kixel-ai-homebrew-tap` is installed on `kixel-ai/homebrew-tap` only, with `contents: write`, and its `APP_CLIENT_ID` and `APP_PRIVATE_KEY` are in the `publish` environment, beside the `WINGET_TOKEN` that was there. Nothing has used either yet, and the dry runs below can't, as only `main` and release tags get that environment. So add a check that runs on `main` and, without pushing, mints the App's token, reads the tap with it, and reads `kixelated/winget-pkgs` with `WINGET_TOKEN`, which needs the `public_repo` and `workflow` scopes. Run it before `snek-v0.4.0`.

- **Homebrew tap publishing (`.github/workflows/release-brew.yml`):**
  - Modeled directly on `moq-dev/moq/.github/workflows/release-brew.yml`:
    - Triggered via `workflow_dispatch` with `tag` input (e.g. `snek-v0.4.0`), serialized concurrency group `release-brew`, `environment: publish`.
    - Downloads `snek-aarch64-darwin.tar.gz`, `snek-aarch64-linux.tar.gz`, and `snek-x86_64-linux.tar.gz` (plus `SHA256SUMS` cross-check) from the release tag, renders `Formula/snek.rb` using `.github/homebrew/Formula/snek.rb.tmpl`, mints a short-lived GitHub App token scoped strictly to `kixel-ai/homebrew-tap` (`contents: write`), seeds `README.md` on first push if absent, commits `snek: bump to v<version>`, and pushes to `kixel-ai/homebrew-tap`.
    - Supports a non-`main` dry-run mode (renders and validates Ruby syntax `ruby -c Formula/snek.rb` without pushing).
- **Winget publishing (`.github/workflows/release-winget.yml`):**
  - Modeled directly on `moq-dev/moq/.github/workflows/release-winget.yml`:
    - Triggered via `workflow_dispatch` with `tag` input (`snek-v0.4.0`), running on `windows-latest`, `environment: publish`.
    - Matches `snek-x86_64-windows\.zip$` (`PackageIdentifier: kixel-ai.snek`).
    - On branches (dry run): verifies the release tag carries `snek-x86_64-windows.zip` and exits cleanly without touching `winget-pkgs`.
    - On `main` / release publish: if `WINGET_TOKEN` is unset, logs a clear skip message (clean no-op until bootstrapped); otherwise fast-forward-syncs `kixelated/winget-pkgs` and submits an update PR via pinned `vedantmgoyal9/winget-releaser`.
- **Wire dispatch in [`.github/workflows/release.yml`](/.github/workflows/release.yml):**
  - After `gh release create "$TAG"` succeeds on `main`, dispatch `release-brew.yml`, `release-winget.yml` (plus `apt-repo.yml` / `rpm-repo.yml` once landed) with `tag=$TAG` so a single `gh workflow run release.yml --ref main -f version=X.Y.Z` fans out to every distribution channel independently (a transient failure in one channel never rolls back the GitHub Release or blocks the others).
- **Verification (tested only):**
  - Run dry-run dispatches of `release-brew.yml` and `release-winget.yml` from a PR branch against a published tag, verifying rendered `Formula/snek.rb` passes `ruby -c` and `winget` asset regex check succeeds.

## Related

- [Live install-check CI across all distribution channels](/quest/m22/live-install-check-ci.md) - verifies live `brew install kixel-ai/tap/snek` on `macos-15`
- [Release `snek-v0.4.0` across all channels](/quest/m22/release-snek-v0-4-0.md) - performs the one-time initial `winget-pkgs` submission for `kixel-ai.snek` once `snek-v0.4.0` exists
