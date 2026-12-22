# [M] Non-Bazel driver, pre-checked stdlib bundle, Ubuntu sandbox, and native migrator

## Goal

Running a Rattle proof locally takes 2–10 seconds with zero Bazel and zero sudo on Ubuntu and NixOS via a downloadable vanilla `3237c149` pre-checked stdlib bundle (~450 MB `zstd`), a thin `rattle2` CLI driver, and an automated Rust→native-Rattle migrator.

## Plan

- **Zero-sudo Ubuntu sandbox fix (`rattle/sandbox.sh`)**: on Ubuntu hosts where `/proc/sys/kernel/apparmor_restrict_unprivileged_userns` is `1`, exec `/usr/bin/bwrap` (covered by Ubuntu's shipped `/etc/apparmor.d/bwrap-userns-restrict`) instead of Nix's `bwrap` on `PATH`; fall back to `PATH` `bwrap` elsewhere (such as NixOS `azure-x64`). Keep an optional remote `azure-x64` flag for heavy compiler/stdlib builds.
- **Pre-checked vanilla `3237c149` stdlib bundle (~450 MB `zstd -3`)**: build on `azure-x64` and publish a reproducible release tarball containing `rattle` (107 MiB), `checked_logic` + `checked_linux_logic` (deduped, ~157 MiB), logic `.antt` sources + `.hashes`, and all 7 pre-proved stdlib crates (`core`, `os`, `access`, `heap`, `global`, `alloc`, `std`) excluding `*.cache` dirs (~2.74 GiB uncompressed -> ~450 MB `zstd -3`). Pin its URL and SHA-256 in `rattle/pin.sh`, keeping `just bootstrap` working from source inside `rattle/sandbox.sh`.
- **Non-Bazel CLI driver**: drive `interface -> bodies -> contracts -> theorem -> typing -> verdict --mir` directly via `rattle` CLI (modeled on `omnet-systems/rattle-http`'s `scripts/prove`), mounting the pre-checked stdlib bundle read-only. **Always `rm -rf <output>.cache`** before every `contracts`/`theorem`/`typing`/`verdict` step so stale AnTT caches cannot introduce soundness bugs (`THREAT_MODEL.md`).
- **Automated Rust→native-Rattle migrator**: adapt `pingdotgg/ts-rattle`'s standalone `ra_ap_syntax` CLI (`tools/native` at commit `c0af881d`, MIT — ~49 KB, no compiler fork needed) into `rattle2` for mechanical `strip`, `derive(Drop)`, `bounds`, and `casts` conversion of Rust crates into native `.rt`, addressing the four gaps recorded in [`rattle/PORTING.md`](/rattle/PORTING.md) §1.4 (`--feature`/`--cfg-off` CLI flags, `mod.rs` → `<dir>.rt` rename, mixed `cfg_attr(..., expect(...))` erasure, and `: Sized` stripping).
- Keep `just ci` independent of Rattle itself; verify cold & warm proof timings on `rattle/spike` on both Ubuntu and `azure-x64` and record them in README.

## Hosts

- linux - Rattle and `bwrap` only run on x86-64 Linux
- x86_64
