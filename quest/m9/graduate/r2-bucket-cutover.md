# [XS] Provision mir.moq.dev R2 bucket and cut rattle2 over from GitHub Releases

## Goal

`https://mir.moq.dev/` holds all current `rattle2` MIR objects and the pinned `stdlib-3237c149` bundle, [`snek.toml`](/snek.toml) points at `https://mir.moq.dev`, the legacy `gh release` MIR path in `snek` is removed, and `just ci` fetches cleanly on Linux and macOS with zero `gh auth`.

## Plan

- Backfill every committed `program.sha256` MIR in `rattle2` plus `stdlib-3237c149`'s `stdlib.tar.zst` into the `mir.moq.dev` R2 bucket via `snek upload --backfill`.
- Update root [`snek.toml`](/snek.toml) to use `https://mir.moq.dev` and remove the old `gh release` `mir-0`..`mir-f` upload/download code from [`snek/src/mir.rs`](/snek/src/mir.rs) and [`rattle/toolchain.sh`](/rattle/toolchain.sh) (keep existing GitHub Release assets intact so old commits stay buildable).
- Verify `snek upload --check` passes on x86-64 Linux and `snek fetch` + `just ci` pass on a clean cache without `gh` credentials.

## Waiting

- Maintainer (action): provision a public Cloudflare R2 bucket behind `https://mir.moq.dev` (public read for `<sha256>.mir.zst` and `stdlib-<sha256>.tar.zst`, immutable object policy where possible) and store scoped R2 write credentials (`SNEK_R2_ENDPOINT`, `SNEK_R2_BUCKET`, `SNEK_R2_ACCESS_KEY_ID`, `SNEK_R2_SECRET_ACCESS_KEY`) in Bitwarden Secrets Manager (`bws`) and protected-branch CI environments for `kixel-ai/rattle2`, `moq-dev/kodecs`, and `moq-dev/moq`. Verify by running `curl -sI https://mir.moq.dev/` (reaches Cloudflare/R2, not NXDOMAIN) and confirming write credentials exist in `bws`.

## Required

- [Fetch MIR and stdlib over unauthenticated HTTPS with Cloudflare R2 upload](/quest/m9/graduate/mir-https-r2.md) - implements the HTTPS fetch and R2 upload client in `snek`

## Hosts

- linux - x86-64 Linux verifies proofs and backfills MIR to R2
- x86_64
