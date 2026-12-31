# [S] Block HTTPS downgrade redirects in installers and eliminate APT/RPM publish race windows

## Goal

Close verified supply-chain and repository-availability bugs in `snek`'s off-Nix distribution stack ([`site/public/install.sh`](/site/public/install.sh), [`site/public/install.ps1`](/site/public/install.ps1), [`infra/`](/infra), and [`site/src/worker.ts`](/site/src/worker.ts)):

1. **Block HTTPS->HTTP redirect downgrades in `wget`/PowerShell 5.1 and harden `$dest` in both installers:**
   - [`site/public/install.sh`](/site/public/install.sh#L70-L75): `curl --proto '=https'` already refuses `http` on redirects per curl's `--proto` semantics, whereas GNU `wget` follows `https -> http` redirects on single-file downloads (and `--https-only` only applies in recursive mode); enforce HTTPS-only redirects for `wget` via `--max-redirect=0` with a bounded redirect loop that verifies each `Location` starts with `https://`.
   - [`site/public/install.ps1`](/site/public/install.ps1#L25-L37,L97,L130-L136): forbid `https -> http` redirects on Windows PowerShell 5.1 (where `Invoke-WebRequest` follows HTTPS->HTTP redirects; PowerShell 7 already refuses them by default), allow TLS 1.2 **and** TLS 1.3 on PowerShell 7 instead of pinning TLS 1.2 only, refuse replacing a symlink/reparse point or directory at `$dest` (matching `install.sh:128-129`), and strip trailing `/` from `SNEK_DOWNLOAD_URL` in both installers.
2. **Eliminate the 5-minute broken-repo window and path-traversal risk on APT/RPM publishes:**
   - [`infra/lib.sh`](/infra/lib.sh#L57-L60), [`infra/apt/publish.sh`](/infra/apt/publish.sh#L34-L70), [`infra/rpm/publish.sh`](/infra/rpm/publish.sh#L40-L78), [`site/src/worker.ts`](/site/src/worker.ts#L24-L45):
     - Currently `worker.ts` caches `dists/*` and `repodata/*` with `max-age=300` while `rclone sync --delete-after` overwrites APT `Packages` in place, updates `repomd.xml` and `repomd.xml.asc` non-atomically, and immediately deletes old hash-named `repodata/<OLD_HASH>-*.xml.gz` files — causing 404s, `Hash Sum mismatch`, and GPG signature mismatches for up to 5 minutes on every release.
     - Validate `.deb`/`.rpm` metadata (`Package`/`NAME == "snek"`, strict allowlist for `Version`/`Release` with no `/` or `..`) before building `$to`, and properly quote `"$GNUPGHOME/passphrase"` inside `rpm/publish.sh:52`.

Non-goals: changing release channels or adding new package managers (already scoped in existing `m22` quests).

## Plan

Decided 2026-12-31 (orchestrator, `/quest-plan` read-only bug hunt):
- ✅ Block HTTPS->HTTP redirect downgrades in `wget` (`install.sh`) and Windows PowerShell 5.1 (`install.ps1`), add `$dest` symlink/reparse-point guard in `install.ps1`, enable APT `Acquire-By-Hash` + retained hash-named RPM `repodata/*.xml.gz` across a grace window + short/no-cache TTL on mutable root metadata files (`InRelease`/`Release`/`Release.gpg`/`repomd.xml`/`repomd.xml.asc`) in `worker.ts`, and validate `.deb`/`.rpm` metadata names fail-closed (rejected: keeping `max-age=300` on mutable root indices while deleting previous hash-named RPM XML immediately; leaving `wget` and PowerShell 5.1 open to `https -> http` redirect downgrade).

1. **Harden installers ([`site/public/install.sh`](/site/public/install.sh), [`site/public/install.ps1`](/site/public/install.ps1), [`packaging/tests/install.test.sh`](/packaging/tests/install.test.sh), [`packaging/tests/install.test.ps1`](/packaging/tests/install.test.ps1)):**
   - In `install.sh`, keep `curl --proto '=https' --tlsv1.2 -fsSL` unchanged, replace bare `wget` with a bounded `--max-redirect=0` loop that checks every `Location` header is `https://` before following it, and strip trailing `/` from `base`.
   - In `install.ps1`, implement an `https://`-only redirect guard covering Windows PowerShell 5.1, set `-SslProtocol Tls12,Tls13` for PowerShell 7+ (where `Invoke-WebRequest` reads that argument), retaining the `ServicePointManager.SecurityProtocol` setting for Windows PowerShell 5.1, guard `$dest` against directories and reparse points (`FileAttributes::ReparsePoint`), and strip trailing `/` from `$base`.
   - Update `packaging/tests/install.test.sh` and `install.test.ps1` to assert `wget` refuses `http://` `Location` redirects (and follows `https://` ones), trailing-slash handling, and refusal on symlink/directory `$dest` and `http://` redirect targets.

2. **Eliminate APT/RPM publish races & validate metadata ([`infra/apt/publish.sh`](/infra/apt/publish.sh), [`infra/rpm/publish.sh`](/infra/rpm/publish.sh), [`infra/lib.sh`](/infra/lib.sh), [`site/src/worker.ts`](/site/src/worker.ts), [`infra/test.sh`](/infra/test.sh)):**
   - Validate `Package`/`NAME == "snek"` and strict version/release regexes (`^[0-9A-Za-z.+~:-]+$`, rejecting `/` and `..`) in `apt/publish.sh` and `rpm/publish.sh`, and fix quoting around `$GNUPGHOME/passphrase` in `rpm/publish.sh:52`.
   - Enable APT `by-hash` (`Acquire-By-Hash: yes` in `Release`/`InRelease` and upload `by-hash/SHA256/<hash>` before updating root `Release`/`InRelease`), retain previous hash-named `repodata/*.xml.gz` files (and APT `by-hash/` files) across at least one release window rather than deleting them immediately during `rclone sync`, and serve mutable root metadata (`InRelease`, `Release`, `Release.gpg`, `repomd.xml`, `repomd.xml.asc`) with `Cache-Control: no-cache` (or `max-age=0, must-revalidate`) in `site/src/worker.ts` while keeping immutable pool/packages/by-hash/hash-named `repodata/*.xml.gz` cached long-term.
   - Add regression tests in `infra/test.sh` and `site/src/` worker tests verifying metadata path-traversal rejection, `by-hash` / retained old `repodata/*.xml.gz` availability, and `Cache-Control` headers.

## Related

- [`/quest/m22/live-install-check-ci.md`](/quest/m22/live-install-check-ci.md) - live install checks across all channels
- [`/quest/m22/release-snek-v0-4-0.md`](/quest/m22/release-snek-v0-4-0.md) - `snek-v0.4.0` release
