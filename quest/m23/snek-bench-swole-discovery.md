# [M] Replace Valgrind Callgrind in snek bench with SwoleSim and native bench discovery

## Goal

Lower [`kixel-ai/rattle#243`](https://github.com/kixel-ai/rattle/issues/243)'s portable SwoleSim client-request intrinsic across [`mir2llvm`](/mir2llvm), [`mir2rs`](/mir2rs), and [`mir2llvm-tv`](/mir2llvm-tv), expose structured `snek build --bench --json` discovery with `--debug` DWARF `.rt` line info for `SWOLE_PROTOCOL` v3 (superseding `#935`'s `SWOLE_PROTOCOL=2` request), calibrate against pinned baselines, and retire Linux/Nix-only Valgrind Callgrind plus the x86-64 ELF 9 MB stack-touch stub from `snek bench` and [`nix/shells/bench.nix`](/nix/shells/bench.nix).

Non-goals: building on `SWOLE_PROTOCOL=2` without `kixel-ai/rattle#243`'s compiler-collected `#[bench]` + SwoleSim intrinsic, weakening `mir2llvm-tv` SMT equivalence for the no-op client-request intrinsic, or deleting Valgrind before calibration baselines confirm parity.

## Plan

Verified baseline on `main`:
- `snek bench` shells out to Nix's `valgrind --tool=callgrind` ([`snek/src/measure.rs:182, 389-396`](/snek/src/measure.rs#L182), [`snek/src/sandbox/run.rs:221-251`](/snek/src/sandbox/run.rs#L221-L251)), patches x86-64 ELFs with a 9 MB stack-touch stub solely for Valgrind ([`snek/src/bench.rs:219-240`](/snek/src/bench.rs#L219-L240)), and textually rewrites `src/main.rt` ([`snek/src/bench.rs:80-125`](/snek/src/bench.rs#L80-L125), [`snek/src/bench/driver.rt`](/snek/src/bench/driver.rt)).
- [`flake.nix:16`](/flake.nix#L16) pins `swole` at `59ad9a24` and [`nix/shells/bench.nix:15`](/nix/shells/bench.nix#L15) installs `pkgs.valgrind`.
- `mir2llvm`, `mir2rs`, and `mir2llvm-tv` have no lowering for `kixel-ai/rattle#243`'s SwoleSim client-request intrinsic yet.
- **Sequencing note:** `snek build --bench --json` layers onto `snek build` from [`native-rattle-workspace-workflow.md`](/quest/m24/native-rattle-workspace-workflow.md) (tracked in `## Waiting` alongside the upstream `rattle#243` and `swole` waits because `quest check` forbids `m23` listing an `m24` quest under `## Required`).

Implementation steps:

1. **Lower the SwoleSim client-request intrinsic in `rattle-ir`, `mir2llvm`, `mir2rs`, and `mir2llvm-tv`:**
   - Decode the new MIR intrinsic from [`kixel-ai/rattle#243`](https://github.com/kixel-ai/rattle/issues/243) in [`rattle-ir`](/rattle-ir) / [`rattle/mirtext`](/rattle/mirtext) / [`rattle-lower`](/rattle-lower).
   - Lower it in [`mir2llvm`](/mir2llvm) to the exact `SWOLE_PROTOCOL` v3 architecture-specific 5-instruction no-op client-request sequence (on x86-64 and AArch64; explicit no-op on targets without SwoleSim) and mirror it cleanly in [`mir2rs`](/mir2rs) / [`mir2rs-rt`](/mir2rs-rt).
   - Validate the intrinsic in [`mir2llvm-tv`](/mir2llvm-tv) so SMT translation validation proves the client-request lowering is semantically a side-effect-free no-op on Rattle state (with a negative control confirming register/memory clobbering is rejected).
2. **Expose `snek build --bench --json` with `--debug` DWARF `.rt` line info and migrate `snek bench`:**
   - Extend `snek build` (from [`native-rattle-workspace-workflow.md`](/quest/m24/native-rattle-workspace-workflow.md)) with `--bench --json` emitting the `SWOLE_PROTOCOL` v3 benchmark discovery payload and DWARF `.rt` line tables for `swole sim` / `swole bench` / `swole inspect`.
   - Bump `swole` in [`flake.nix:16`](/flake.nix#L16) to the `SWOLE_PROTOCOL` v3 revision, wire `snek bench` onto `swole sim`/`swole bench`, and calibrate instruction counts against pinned Valgrind Callgrind baselines (recording the calibration delta in docs).
3. **Retire Valgrind Callgrind and the x86-64 ELF stack-touch stub:**
   - Delete `valgrind` lookup/execution from [`snek/src/measure.rs:182, 389-396`](/snek/src/measure.rs#L389-L396) and [`snek/src/sandbox/run.rs:221-251`](/snek/src/sandbox/run.rs#L221-L251), delete the 9 MB x86-64 ELF stack-touch patch ([`snek/src/bench.rs:219-240`](/snek/src/bench.rs#L219-L240)) and textual `src/main.rt` rewrite ([`snek/src/bench/driver.rt`](/snek/src/bench/driver.rt)) once replaced by `#[bench]` discovery, and remove `pkgs.valgrind` from [`nix/shells/bench.nix:15`](/nix/shells/bench.nix#L15).
   - Coordinate carry-forward into [`rattle-snek-cli-backends-and-test.md`](/quest/m24/rattle-snek-cli-backends-and-test.md).
4. **Verification (proven vs SMT-validated vs tested):**
   - **Proven (64-bit Rattle MIR):** Rattle proves benchmarked library MIR unchanged.
   - **SMT-validated (`mir2llvm-tv`):** SwoleSim client-request intrinsic validates cleanly in `mir2llvm-tv`.
   - **Tested only:** end-to-end `snek build --bench --json` + `swole sim`/`swole bench`/`swole inspect` runs on x86-64 Linux, ARM64 Linux, and Apple Silicon confirming `.rt` DWARF line attribution and deterministic instruction counts; negative control confirming broken client-request encoding or missing `swole` fails closed; `just fix` + `nix develop --command quest gate just ci`.

## Waiting

- kixel-ai/snek: [Add native Rattle workspace workflow (snek build, snek run, snek test --native)](/quest/m24/native-rattle-workspace-workflow.md) lands on `main` so `snek build` exists to extend with `--bench --json` (kept in `## Waiting` instead of `## Required` because `quest check` forbids `m23` requiring `m24`). Check `test ! -e quest/m24/native-rattle-workspace-workflow.md`.
- kixel-ai/rattle: compiler-collected `#[bench]` and portable SwoleSim client-request intrinsic ([`kixel-ai/rattle#243`](https://github.com/kixel-ai/rattle/issues/243)) land on `kixel-ai/rattle` `main`. Check `gh issue view 243 --repo kixel-ai/rattle --json state` and `[rattle].commit` in [`snek.toml`](/snek.toml).
- kixel-ai/swole: `SWOLE_PROTOCOL` v3 release supporting native Rattle `--bench --json` discovery and DWARF `.rt` line info lands and is ready to pin in [`flake.nix`](/flake.nix). Check `kixel-ai/swole` `main` commits/releases beyond `59ad9a24`.

## Closes

- [Replace Valgrind Callgrind in snek bench with swole and expose native Rattle benchmark discovery](https://github.com/kixel-ai/snek/issues/942)

## Related

- [Add native Rattle workspace workflow (snek build, snek run, snek test --native)](/quest/m24/native-rattle-workspace-workflow.md) - establishes `snek build` CLI onto which `--bench --json` layers (logical prerequisite in `m24`)

- [Add native Rattle test/oracle runner (mir2llvm #[test] + [foreign] C libs), libFuzzer driver (snek fuzz), and swole protocol-2 benchmarks (snek bench --swole)](https://github.com/kixel-ai/snek/issues/935) - Part 3 (`snek bench --swole`) superseded here by `SWOLE_PROTOCOL` v3
- [Link [foreign.hosted] C reference oracles and dual mir2llvm/mir2rs checks in snek test --native](/quest/m23/native-rattle-oracle-and-dual-backend-tests.md) - sibling native test runner
- [Wire rs, c, js, ffi, tv, release, build, run, and test into native-Rattle snek](/quest/m24/rattle-snek-cli-backends-and-test.md) - self-hosted `snek` carries forward `snek build --bench --json` and `swole` benching

## Hosts

- linux - verifies x86-64 + ARM64 `swole sim`/`bench`, `mir2llvm-tv`, and `just ci`
- macos - verifies Apple Silicon `swole` benchmark discovery and DWARF `.rt` line attribution
- x86_64
- aarch64
