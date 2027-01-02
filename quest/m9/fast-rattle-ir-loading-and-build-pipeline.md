# [XS] Re-evaluate gate promotion of ffi-release-reproduce and ffi-release-consume after #919

## Goal

After [`#919`](https://github.com/kixel-ai/snek/pull/919) lands its `quest.toml` tier changes, measure `ffi-release-reproduce` and `ffi-release-consume` with the root-cause speedups shipped in [`#1021`](https://github.com/kixel-ai/snek/pull/1021) and re-promote either check back from `tier = "nightly"` to `tier = "gate"` if it fits within blocking gate latency and CPU budgets.

Non-goals: weakening release-reproducibility or external-consumer checks, editing `rattle-ir`/`mir2rs`/`mir2llvm`/`snek` pipeline code (completed in `#1021`), or changing `quest.toml` path lists by hand (`just quest-paths` only).

## Plan

Completed in [`#1021`](https://github.com/kixel-ai/snek/pull/1021) (steps 1–3 + measurements, 5× alternating A/B via `quest gate` on ARM64 Neoverse-V3):
- **Step 1 (`rattle-ir` opt-in `native-zstd`, single-pass `pkg::parse`/`pkg::text`/`pkg::hosted`, `-O3` `serde`/`serde_json`):** all 93 proven crates (33.19 MB `.rpkg.zst`, 297.15 MB JSON) dropped from `8,276.0 ms` (`35.9 MB/s`) to `3,469.6 ms` (`85.6 MB/s`, **2.39×**) with default pure-Rust `ruzstd` and `3,183.0 ms` (`93.4 MB/s`, **2.60×**) with `native-zstd` (hardware ceiling `zstd -dc` + `sha256` = `432.1 ms` / `687.7 MB/s`; remaining ~2.75 s is `serde_json` + AST `decode::program`). Pure-Rust `ruzstd` remains default so `rattle-ir`, `mir2rs`, and generated crates build without a C compiler.
- **Step 2 (`mir2rs::build()` dedup + shared `~/.cache/snek/rs`, `-O3` `toml`, `pre_exec` `RLIMIT_CPU`, `LOCK_SH` pass lookups, batched `[tests.emit]`):**
  - `mir2rs::build()` (`slab`..`kuic_connection`, 5 trials): cold `419.7 ms` → `97.6 ms` (`slab`) and `1,184.0 ms` → `869.3 ms` (`kuic_connection`) from load-path + `-O3 toml`; warm `~/.cache/snek/rs` drops `slab` to `31.2 ms` (**3.1×** cache gain) and `kuic_connection` to `58.0 ms` (**15.0×**).
  - `[tests.emit]` (62 `[rs]` crates, 16 workers): cold `5,223.4 ms` → `4,521.1 ms` (**1.16×**); warm `1,776.7 ms` → `288.3 ms` (**6.16×**).
- **Step 3 (parallel `mir2llvm` CGU emit + small-callee pre-emit + parallel `llvm-lto2 dump-symtab`, parallel `snek c` targets, in-process `snek ffi pack` with shared `Manifest`/glues/`runtime.ll`):**
  - `mir2llvm` multi-CGU (1+4+64 units, `hosted_example`): `188.2 ms` → `159.8 ms` (**1.18×**).
  - `snek c slab_c --target all` (10 targets at `-O3`): `23,078.8 ms` → `2,852.5 ms` (**8.09×**, 80.9% of the 10-target parallel floor).
  - `snek ffi pack slab --lang c,cpp,go,python,node,swift` (26 native libraries, default `quest gate` CPUs): `10,489.4 ms` → `8,516.5 ms` (**1.23×**, 100% byte-identical across all 182 packaged outputs and `module0.ll`).

Remaining work once `#919` merges:
1. Measure full `[tests.crates]` (`snek test` end-to-end wall/CPU time against base), `ffi/release/reproduce.sh slab --lang python,swift,kotlin,c,cpp,go,node,web`, and `ffi/release/consume.sh` wall time and peak CPU/RSS on Linux x86-64 and ARM64.
2. If `ffi-release-reproduce` or `ffi-release-consume` fits within blocking gate budgets, re-promote it to `tier = "gate"` in [`quest.toml`](/quest.toml), run `just fix`, and verify `nix develop --command just ci`. Otherwise document why it stays in `tier = "nightly"` and close this quest.

## Waiting

- kixel-ai/snek#919: [`#919`](https://github.com/kixel-ai/snek/pull/919) merges its `quest.toml` tier split so re-promotion can be evaluated against the landed nightly tiers. Check `gh pr view 919 --json state --jq .state` equals `"MERGED"`.

## Related

- [Move heavy non-PR-blocking validation suites to Quest nightly and release-gate tiers](/quest/m9/tier-heavy-gate-checks-to-nightly-and-release.md) - defines the `nightly` tier split evaluated here
- [Measure inline submodules for parallel mir2rs release code generation](/quest/m23/mir2rs-parallel-cgu-submodules.md) - companion `rustc` CGU parallelism speedup for `[tests.crates]` (`#970`)

## Hosts

- linux - measures `ffi-release-reproduce` and `ffi-release-consume` and runs `just ci`
- aarch64 - verifies ARM64 gate budgets
- x86_64 - verifies x86-64 gate budgets
