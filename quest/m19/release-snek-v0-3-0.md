# [XS] Release snek-v0.3.0 with macOS proving and universal LLVM backend fallback

## Goal

Publish attested `snek-v0.3.0` archives from `main` via [`.github/workflows/release.yml`](/.github/workflows/release.yml) for `x86_64-linux`, `aarch64-linux`, `aarch64-darwin`, and `x86_64-windows` as **one batched breaking release** right after the two remaining breaking `m12` PRs ([`fail-closed-mir-freshness-and-materialization.md`](/quest/m12/fail-closed-mir-freshness-and-materialization.md) `#691` and [`stand-ins.axioms`](/docs/mir2rs.md#stand-ins) `#752`) land — shipping native Apple Silicon macOS proving, automatic `mir2llvm` hosted executable execution on non-x86-64 hosts, and all six coordinated breaking format/manifest/schema changes (`#717` `sources.sha256`, `#705` `rpkg` v2, `#702` kebab-case `snek.toml`, `#706` `[rattle.hosts].manifest`, `#691` fail-closed freshness/materialization, `#752` `stand-ins.axioms`) in a single downstream upgrade per repo.

Non-goals: editing `.github/workflows/release.yml` (already completed), Windows proving, `x86_64-darwin` or `aarch64-windows` archives, standalone non-`snek` releases on `kixel-ai/rattle` (tracked in [`kixel-ai/rattle#8`](https://github.com/kixel-ai/rattle/issues/8)), or migrating downstream repos to C FFI (none have `snek ffi` C callers on `main`; bogus `#707` issues `moq#15016`, `kodecs#893`, and `metrics#67` were closed as not applicable).

## Plan

Decided 2026-12-30 (maintainer, `/quest-plan` 24h PR audit):
- ✅ Gate `snek-v0.3.0` directly behind the two remaining breaking `m12` PRs (`#691` and `#752`) so downstream repos (`moq-dev/moq`, `moq-dev/kodecs`, `moq-dev/metrics`) execute one consolidated `v0.2.0 -> v0.3.0` pin bump and migration checklist instead of six fragmented breaking migrations (rejected: cutting `v0.3.0` ahead of `#691`/`#752` and forcing another breaking jump immediately after).

Steps after `#691` and `#752` land on `main`:

- Trigger `gh workflow run release.yml --ref main -f version=0.3.0` and wait for all four build jobs (`x86_64-linux`, `aarch64-linux`, `aarch64-darwin`, `x86_64-windows`, each verified by `snek/tests/standalone.sh`) and the `publish` job to succeed.
- Verify `gh release view snek-v0.3.0` has all four platform archives + `SHA256SUMS` + passing `gh attestation verify`, and verify `snek toolchain` fetches the pre-compiled `aarch64-darwin` `stdlib` bundle cleanly from `https://mir.moq.dev`.
- File **one** consolidated `snek-v0.3.0` upgrade issue (linking/superseding the fragmented `#717`/`#705`/`#702`/`#706`/`#691` migration issues) in each active downstream repo (`moq-dev/moq`, `moq-dev/kodecs`, `moq-dev/metrics`) covering: kebab-case `snek.toml` keys (`crates-dir`, `mir-url`, `avx2-roots`), `[rattle.hosts].manifest`, `.gitattributes` `rattle/** -text` + updated `build.rs`/`include`, `stand-ins.axioms` if used, and one `snek prove --write` pass for `rpkg` v2 + new `sources.sha256`.
- Note what is proven vs tested: release archives and standalone smoke tests are tested only; Rattle MIR proofs were checked across Linux and macOS prior to merge.

## Required

- [Enforce fail-closed MIR freshness, sibling hashes, and materialized-source integrity](/quest/m12/fail-closed-mir-freshness-and-materialization.md) - penultimate breaking change (`#691`) batched into `snek-v0.3.0`

## Waiting

- Maintainer (action): trigger `gh workflow run release.yml --ref main -f version=0.3.0` after `#691` and `#752` land on `main`, verify `gh release view snek-v0.3.0` and `gh attestation verify` pass, and consolidate the downstream `v0.3.0` upgrade issues.

## Related

- [snek-v0.2.0 release](https://github.com/kixel-ai/rattle2/releases/tag/snek-v0.2.0) - shipped bwrap-free ARM64 Linux proving
- [`kixel-ai/rattle#8`](https://github.com/kixel-ai/rattle/issues/8) - low-priority standalone non-`snek` GitHub Releases on `kixel-ai/rattle`
