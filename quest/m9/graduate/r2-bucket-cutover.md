# [XS] Cut rattle2 over from GitHub Releases to mir.moq.dev

## Goal

`https://mir.moq.dev/` holds all current `rattle2` `.rpkg.zst` bundles, committed `<sha256>.lines.zst` debug line maps (`lines.sha256`), and the pinned `stdlib-3237c149` bundle, [`snek.toml`](/snek.toml) points at `https://mir.moq.dev`, the legacy `gh release` MIR path in `snek` is removed, and `just ci` fetches cleanly on Linux and macOS with zero `gh auth`.

## Plan

Infrastructure is provisioned and verified (2026-12-25): Cloudflare R2 bucket `mir-moq-dev` served at `https://mir.moq.dev` (`minTLS 1.2`, `r2.dev` off), scoped bucket-only write token (`mir-moq-dev-write`) stored as `SNEK_R2_ENDPOINT`, `SNEK_R2_BUCKET`, `SNEK_R2_ACCESS_KEY_ID`, and `SNEK_R2_SECRET_ACCESS_KEY` in Bitwarden Secrets Manager (`Deploy`) and in `main`-only `mir-write` GitHub Environments on `kixel-ai/rattle2`, `moq-dev/kodecs`, and `moq-dev/moq`.

- Backfill every committed `mir/rpkg.sha256` bundle (`<sha256>.rpkg.zst`), every committed `lines.sha256` line map (`<sha256>.lines.zst`), and `stdlib-3237c149`'s `stdlib.tar.zst` into the `mir-moq-dev` R2 bucket via `snek upload --backfill` (reading `SNEK_R2_*` from `bws` without printing values).
- Update root [`snek.toml`](/snek.toml) to use `https://mir.moq.dev` and remove the old `gh release` `mir-0`..`mir-f` upload/download code from [`snek/src/mir.rs`](/snek/src/mir.rs) and `snek toolchain` (keep existing GitHub Release assets intact so old commits stay buildable).
- Verify `snek upload --check` passes on x86-64 Linux and `snek fetch` + `just ci` pass on a clean cache without `gh` credentials.

## Required

- [Fetch MIR and stdlib over unauthenticated HTTPS with Cloudflare R2 upload](/quest/m9/graduate/mir-https-r2.md) - implements the HTTPS fetch and R2 upload client in `snek`

## Hosts

- linux - x86-64 Linux verifies proofs and backfills MIR to R2
- x86_64
