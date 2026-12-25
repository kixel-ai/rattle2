# [M] Fetch MIR and stdlib over unauthenticated HTTPS with Cloudflare R2 upload

## Goal

`snek fetch` and `snek toolchain` download content-addressed `<sha256>.rpkg.zst` bundles, optional debug line-map objects (`<sha256>.lines.zst` for committed `lines.sha256`), and `stdlib-<sha256>.tar.zst` over unauthenticated HTTPS (verifying SHA-256 on every read, needing no `gh` CLI or GitHub login on Windows, macOS, ARM64, or contributor forks), and `snek upload` supports pushing missing objects to a shared Cloudflare R2 bucket via S3-compatible SigV4 HTTP.

Non-goals: cutting `rattle2`'s `snek.toml` over and backfilling existing MIR objects (handled in [Cut rattle2 over from GitHub Releases to mir.moq.dev](/quest/m9/graduate/r2-bucket-cutover.md)).

## Plan

Decided 2026-12-25: ✅ fetch committed-hash `.rpkg.zst` MIR+interface bundles and stdlib artifacts over unauthenticated HTTPS from a shared Cloudflare R2 public bucket (`mir.moq.dev`, keyed by `<sha256>.rpkg.zst`) instead of per-repo `gh release download` (rejected: per-repo GitHub Releases `mir-0`..`mir-f`; shipping legacy text `.mir.zst` + `interface.txt` to R2 and migrating later; committed generated `.rs` in Git; source-hash-only CI cache).

- **Unauthenticated HTTPS reads ([`snek/src/mir.rs`](/snek/src/mir.rs), `snek toolchain`):**
  - Add a `mir_url` (or `[store]` `url`) field to root `snek.toml` naming the base HTTPS URL for content-addressed `<sha256>.rpkg.zst`, `<sha256>.lines.zst`, and `stdlib-<sha256>.tar.zst` (`snek.toml` parsing stays in the untrusted Rust shell per [Trim m12 native Rattle TCB](/quest/m12/snek-kernel-trim.md); if this lands before `snek-kernel-trim.md` retires `snek_manifest`, accept the new key in `snek_manifest` so `parity/tests/manifest` stays green).
  - Replace `gh release download` with direct HTTPS GET (with parallel per-object downloads, atomic temp-file writes, zstd decompression, and strict SHA-256 verification before moving into `~/.cache/snek/mir/` or `~/.cache/rattle2/`). Send an explicit `User-Agent: snek/<version>` header on every request to `mir_url` (both `GET` and `HEAD`) so Cloudflare does not 403 default script user-agents. Refuse corrupted, truncated, or mismatched digests loudly.
  - Keep `repository` / public GitHub Release HTTPS download URL (`https://github.com/<owner>/<repo>/releases/download/mir-<h>/<sha256>.rpkg.zst`) working cleanly until [the R2 bucket cutover](/quest/m9/graduate/r2-bucket-cutover.md) migrates `rattle2`'s `snek.toml` to `https://mir.moq.dev`, then drop the `gh release` MIR path in that cutover.
- **Cloudflare R2 upload (`snek upload`, `snek upload --check`, `snek upload --backfill`):**
  - Check presence via unauthenticated HTTPS `HEAD <mir_url>/<sha256>.{rpkg,lines}.zst` (`snek upload --check` needs zero credentials!).
  - Upload missing objects via S3-compatible SigV4 `PUT` using env credentials (`SNEK_R2_ENDPOINT` / `SNEK_R2_BUCKET` / `SNEK_R2_ACCESS_KEY_ID` / `SNEK_R2_SECRET_ACCESS_KEY`, never printing secrets). Never overwrite an existing content-addressed key if `HEAD` already returns 200.
  - Provide a backfill command/flag so [the R2 bucket cutover](/quest/m9/graduate/r2-bucket-cutover.md) can copy every committed `rattle2` `.rpkg.zst` bundle, committed `<sha256>.lines.zst` debug line map, and the pinned `stdlib.tar.zst` into R2 in one pass.
- **Verification:**
  - Add unit and integration tests against a local stub HTTP server exercising parallel fetch, `HEAD` check, SigV4 `PUT` upload, SHA-256 mismatch refusal, 404 failure, and offline cache hit (zero network calls when `~/.cache/snek/mir` already holds the hash).
  - Verify `just ci` passes without `gh auth` on a read-only fetch path.

## Required

- [Package snek as a standalone multi-repo toolchain](/quest/m9/graduate/snek-standalone.md) - introduces the `snek toolchain` subcommand that this quest switches to unauthenticated HTTPS
- [Replace text program.mir and interface.txt with typed .rpkg.zst bundles](/quest/m9/graduate/rpkg-artifact-format.md) - defines the `<sha256>.rpkg.zst` artifact format uploaded to and fetched from `mir.moq.dev`
