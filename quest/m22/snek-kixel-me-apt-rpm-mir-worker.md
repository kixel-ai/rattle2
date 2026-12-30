# [M] Extend snek-kixel-me Worker for apt, rpm, mir and signed repo publishing

## Goal

Serve signed Debian/Ubuntu APT packages at `https://snek.kixel.me/apt`, signed Fedora/RHEL/openSUSE RPM packages at `https://snek.kixel.me/rpm`, and content-addressed Rattle/LLVM/MIR artifacts at `https://snek.kixel.me/mir` from Cloudflare R2 buckets routed through the existing `snek-kixel-me` Cloudflare Worker, with automated GPG-signed publishing workflows triggered by `release.yml`.

Non-goals: using 2nd-level subdomains (`apt.snek.kixel.me`, `rpm.snek.kixel.me`, `mir.snek.kixel.me`) that require Cloudflare ACM or SaaS Custom Hostnames, deleting or altering `https://mir.moq.dev` (kept intact for `moq-dev/moq` and `moq-dev/kodecs`), or cutting over root `snek.toml`'s `mir-url` before seeding `snek-mir` (handled in [`publish-tools-bundles-and-mir-cutover.md`](/quest/m22/publish-tools-bundles-and-mir-cutover.md)).

## Plan

- **Cloudflare Worker (`site/src/worker.ts` + [`site/wrangler.jsonc`](/site/wrangler.jsonc)):**
  - Upgrade `site/wrangler.jsonc` to attach `main: "src/worker.ts"`, `assets: { directory: "./public", binding: "ASSETS", run_worker_first: ["/apt/*", "/rpm/*", "/mir/*"] }` (so normal static site pages and `/install.sh` stay zero-Worker-overhead static assets), and three R2 bindings: `APT` (`snek-apt`), `RPM` (`snek-rpm`), and `MIR` (`snek-mir`). Keep `workers_dev: false` and omit `route` as commented in `site/wrangler.jsonc` so `site.yml`'s Worker-scoped token keeps deploying without zone-wide permissions.
  - Implement `site/src/worker.ts`:
    - Only accept `GET` and `HEAD` (return `405` otherwise); reject path traversal (`..`, null bytes, invalid characters) fail-closed with `400`.
    - `/apt/*` -> read object from `env.APT`: set `Cache-Control: public, max-age=300` on `dists/*` metadata (`InRelease`, `Release`, `Release.gpg`, `Packages*`) and `public, max-age=31536000, immutable` on `pool/*.deb` and `/apt/snek-keyring.gpg`.
    - `/rpm/*` -> read object from `env.RPM`: set `Cache-Control: public, max-age=300` on `repodata/*`, `public, max-age=3600` on `snek.repo`, and `public, max-age=31536000, immutable` on `packages/*.rpm` and `/rpm/snek-keyring.gpg`.
    - `/mir/*` -> read object from `env.MIR`: support `GET` and `HEAD` (stripping query params such as `snek`'s `?snek_probe=...` when computing the R2 key, while passing `Cache-Control: no-store` on `404` and `public, max-age=31536000, immutable` on `200` content-addressed `.tar.zst`/`.rpkg.zst`/`.lines.zst` objects).
    - Fall back cleanly to `env.ASSETS.fetch(request)` for everything else.
  - Add Worker unit tests (Vitest/Miniflare or Bun mock R2 tests) verifying routing, `HEAD`, `404` non-caching, path-traversal rejection, and `Cache-Control` headers.
- **APT and RPM publishing scripts & workflows (adapted from `moq-dev/moq`'s `infra/{apt,rpm}`):**
  - `infra/apt/publish.sh`: pulls existing `pool/` additively from `r2:snek-apt` via `rclone`, merges incoming `.deb` packages (`amd64`, `arm64`), regenerates `dists/stable/main/binary-{amd64,arm64}/Packages{,.gz}` and `dists/stable/Release` via `apt-ftparchive`, signs `Release.gpg` + `InRelease` with GPG (requiring exactly one secret key in `SIGNING_KEY`, failing loud otherwise), publishes the public keyring at `snek-keyring.gpg`, uploads `pool/` additively, and syncs `dists/`.
  - `infra/rpm/publish.sh`: pulls existing `packages/` additively from `r2:snek-rpm`, merges incoming `.rpm` packages (`x86_64`, `aarch64`), signs every RPM with `rpmsign`, regenerates `repodata/` via `createrepo_c`, GPG-signs `repodata/repomd.xml.asc`, uploads `snek-keyring.gpg` and `snek.repo` (`baseurl=https://snek.kixel.me/rpm`, `gpgcheck=1`, `repo_gpgcheck=1`, `gpgkey=https://snek.kixel.me/rpm/snek-keyring.gpg`), uploads `packages/` additively, and syncs `repodata/`.
  - Add `.github/workflows/apt-repo.yml` and `.github/workflows/rpm-repo.yml` (`workflow_dispatch` with `tag` input, `concurrency` serialized with `cancel-in-progress: false`, `environment: publish`), and dispatch both from [`release.yml`](/.github/workflows/release.yml) after publishing `snek-v*` on `main`.
- **Verification (tested only):**
  - Local Worker unit tests pass; local dry-run tests of `infra/apt/publish.sh` and `infra/rpm/publish.sh` against an ephemeral GPG key and local directory (verifying `gpgv` signature verification and `apt-ftparchive`/`createrepo_c` outputs) pass.
  - After merge, `site.yml` deploys `snek-kixel-me` cleanly and `curl -I https://snek.kixel.me/apt/...` / `/rpm/...` / `/mir/...` return expected status codes without breaking `https://snek.kixel.me/`.

## Waiting

- Maintainer (action): create Cloudflare R2 buckets `snek-apt`, `snek-rpm`, and `snek-mir` (or confirm reusing the existing MIR bucket name for the `MIR` binding), generate an ASCII-armored GPG package-signing key for `snek`, ensure the `site` environment's `CLOUDFLARE_API_TOKEN` can deploy `snek-kixel-me` with R2 bindings, and create a `publish` GitHub environment on `kixel-ai/snek` (restricted to `main` / release tags) holding `R2_ACCOUNT_ID`, `R2_ACCESS_KEY_ID`, `R2_SECRET_ACCESS_KEY`, `SIGNING_KEY`, and `SIGNING_PASSWORD` — verify with `wrangler r2 bucket list` and `gh api repos/kixel-ai/snek/environments`.

## Required

- [Native `.deb`, `.rpm`, Windows `.zip`, Homebrew formula template, and Nix default package](/quest/m22/packaging-deb-rpm-zip-and-brew-formula.md) - produces the `.deb` and `.rpm` release assets that `apt-repo.yml` and `rpm-repo.yml` ingest

## Related

- [Publish LLVM/Binaryen tool bundles and cut over `mir-url` to `snek.kixel.me/mir`](/quest/m22/publish-tools-bundles-and-mir-cutover.md) - populates `snek-mir` and switches root `snek.toml`
- [Live install-check CI across all distribution channels](/quest/m22/live-install-check-ci.md) - tests real `apt` and `dnf` installs from `https://snek.kixel.me/apt` and `https://snek.kixel.me/rpm`
