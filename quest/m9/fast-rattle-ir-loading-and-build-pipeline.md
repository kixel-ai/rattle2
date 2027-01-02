# [M] Fast rattle-ir package loading, mir2rs build pipeline, and parallel C/FFI builds

## Goal

Fix the root causes behind slow `.rpkg.zst` loading, `[tests.crates]` (`snek test`, measured up to 1,033s), `[tests.emit]`, and multi-target `snek c` / `snek ffi pack` builds — replacing the unstarted `tier-snek-test-targets-for-gate-vs-nightly.md` nightly-demotion workaround with actual hardware-limit throughput across package decompression/parsing, `mir2rs` build-script reuse, test harness execution, and parallel C/FFI/CGU compilation.

Non-goals: dropping any `snek test` target (`release`, `wasm32`, `web`, `armv7-gnu`, `asan`, `tsan`, SIMD) from blocking `tier = "gate"`, weakening SHA-256 package/source verification in `rattle-ir` or `mir2rs::build()`, changing `.rpkg.zst` wire schema, or altering `mir2rs` generated crate layouts (`#970` benchmarks inline submodules separately).

## Plan

Decided 2027-01-02 (maintainer, `/quest-plan` root-causes & physics-limits audit):
- ✅ Replace unstarted `tier-snek-test-targets-for-gate-vs-nightly.md` (which demoted full 58-crate `release`, `web`, and `armv7-gnu` tests to nightly) with root-cause speedups across `rattle-ir`, `mir2rs::build()`, `snek test`, `[tests.emit]`, `snek c`, `snek ffi pack`, and `mir2llvm/src/units.rs` (rejected: leaving pure-Rust `ruzstd`, unoptimized double-parsed `serde_json`, cache-ignoring `build.rs`, `sh -c ulimit` shells, exclusive pass-cache `flock`, and sequential/30×-subprocess C/FFI builds in place while demoting test coverage to nightly).

Verified baseline on `main`:
- **`rattle-ir` loading ([`rattle-ir/src/proof.rs:159-164`](/rattle-ir/src/proof.rs#L159-L164), [`rattle-ir/src/pkg.rs:135-195`](/rattle-ir/src/pkg.rs#L135-L195), [`rattle-ir/Cargo.toml:14`](/rattle-ir/Cargo.toml#L14), [`Cargo.toml:99-159`](/Cargo.toml#L99-L159)):**
  - `proof::unpacked()` always uses pure-Rust `ruzstd` (~150 MB/s at `-O3`) — intentionally kept as `rattle-ir`'s default so generated crates' `mir2rs` build-deps work on hosts without a C compiler (`rattle-ir/Cargo.toml:14`) — even when called from `snek` or `mir2llvm-tv`, which already run with a native C toolchain / `zstd-sys` (~1.2–1.5 GB/s).
  - `pkg::parse()` scans and discards the entire multi-MB JSON document via `deserialize::<Version>(json)` and then parses it a second time via `deserialize::<Whole>(json)` (`pkg::text()` parses it three times), while `serde_json` and `serde` are omitted from `[profile.dev.package.*]` in `Cargo.toml` and run at `opt-level = 0`.
- **`mir2rs::build()` and `snek test` ([`mir2rs/src/config.rs:64-135, 319-340, 565-580`](/mir2rs/src/config.rs#L64-L135), [`snek/src/tester/environment.rs:275-282`](/snek/src/tester/environment.rs#L275-L282), [`snek/src/tester/passes.rs:235-256`](/snek/src/tester/passes.rs#L235-L256), [`quest.toml:1875-1897`](/quest.toml#L1875-L1897)):**
  - Every generated crate's `build.rs` calls `mir2rs::build()`, which calls `proof::committed()` twice (`L97` and inside `proof::load` at `L571`), runs an $O(N^2)$ `listed.contains(&path)` check (`L331`), re-reads dependency `.rt` files in `program_sources()`, and re-runs full decompression + JSON parse + `mir2rs` emission into `OUT_DIR` without consulting `~/.cache/snek/rs`.
  - `tester/environment.rs:275-282` wraps every test binary in `sh -c "ulimit -S -t 200 && exec \"$@\""` instead of setting `RLIMIT_CPU` via `pre_exec`.
  - `tester/passes.rs:235-248` takes an exclusive `flock` on `~/.cache/snek/tests` for every single pass lookup, serializing parallel test lanes.
  - `[tests.emit]` (`quest.toml:1875-1897`) spawns a separate `bash` + `rattle/snek.sh` + `snek rs emit` process per `[rs]` crate.
- **Multi-target `snek c` / `snek ffi pack` / CGU emit ([`snek/src/c.rs:146-152`](/snek/src/c.rs#L146-L152), [`snek/src/ffi/pack.rs:658-702`](/snek/src/ffi/pack.rs#L658-L702), [`mir2llvm/src/units.rs:133-216`](/mir2llvm/src/units.rs#L133-L216), [`mir2llvm/src/whole.rs:230-241`](/mir2llvm/src/whole.rs#L230-L241)):**
  - `snek c --target all` builds targets sequentially; `snek ffi pack` spawns a separate `snek c` subprocess per `(kind, target)` (~30+ processes), each re-reading the workspace manifest, re-checking sources, re-loading `.rpkg.zst`, and recompiling `runtime.c`.
  - `mir2llvm/src/units.rs` emits all CGU IR sequentially on one thread and re-emits small callees (`<= 64` statements) per CGU; `mir2llvm/src/whole.rs:230-241` runs `llvm-lto2 dump-symtab` sequentially per CGU.

Implementation steps:

1. **Fast `rattle-ir` decompression and single-pass parsing:**
   - Keep pure-Rust `ruzstd` as `rattle-ir`'s default (preserving zero-C-compiler portability for `mir2rs` build-deps per [`rattle-ir/Cargo.toml:14`](/rattle-ir/Cargo.toml#L14)), and add an opt-in Cargo feature (e.g. `native-zstd`) using C `zstd` (streaming decompression with frame-size bounds and SHA-256 verification) enabled by `snek` and `mir2llvm-tv`, plus `[profile.dev.package.serde_json]` and `[profile.dev.package.serde]` `opt-level = 3` in [`Cargo.toml`](/Cargo.toml).
   - Rewrite [`rattle-ir/src/pkg.rs`](/rattle-ir/src/pkg.rs) to deserialize `Whole`/`Bare` in a single pass with a custom visitor or field-ordered `schema_version` check so wrong-version packages still fail closed with the exact version diagnostic without scanning multi-MB JSON twice or three times.

2. **Share verified `~/.cache/snek/rs` in `mir2rs::build()` and eliminate `snek test` / `[tests.emit]` overhead:**
   - Deduplicate `proof::committed()` (`config.rs:97,571`), replace $O(N^2)$ `listed.contains` (`config.rs:331`) with a `HashSet`, avoid redundant dependency `.rt` reads, and allow `mir2rs::build()` to read/populate the same digest-keyed `~/.cache/snek/rs` cache (preserving `cargo::rerun-if-changed` and fail-closed digest verification against translator + MIR + goal).
   - Replace `sh -c "ulimit -S -t ..."` in [`snek/src/tester/environment.rs:275-282`](/snek/src/tester/environment.rs#L275-L282) with Unix `CommandExt::pre_exec` calling `setrlimit(RLIMIT_CPU, ...)` directly (soft limit only, matching existing semantics without spawning `sh`).
   - Replace exclusive `flock` per pass lookup in [`snek/src/tester/passes.rs:235-256`](/snek/src/tester/passes.rs#L235-L256) with shared read locks (`LOCK_SH`) or lock-free atomic-rename pass files (keeping `LOCK_EX` strictly for `forget()` cleanup if needed).
   - Batch `[tests.emit]` in [`quest.toml`](/quest.toml) / [`scripts/quest_paths.py`](/scripts/quest_paths.py) into a single `snek rs emit` invocation over all `[rs]` crates instead of one subprocess per crate.

3. **Parallelize `snek c`, in-process `snek ffi pack`, and `mir2llvm` multi-CGU emission:**
   - Parallelize `snek c` across requested targets (`snek/src/c.rs:146-152`) sharing one loaded `Manifest` and decoded `Package` (loading once per crate even for `--python`/`--node` at `c.rs:201-249`).
   - Refactor `snek/src/ffi/pack.rs:658-702` (`build_one`) to invoke `c::build` in-process sharing the workspace `Manifest`, decoded `Package`s, and per-target compiled `runtime.bc` instead of spawning ~30 `snek c` subprocesses.
   - Parallelize CGU IR emission in [`mir2llvm/src/units.rs`](/mir2llvm/src/units.rs) (caching pre-emitted small callee bodies and precomputed `statements()` counts) and parallelize `llvm-lto2 dump-symtab` in [`mir2llvm/src/whole.rs:230-241`](/mir2llvm/src/whole.rs#L230-L241).

4. **Measure against hardware limits and evaluate nightly re-promotion:**
   - Measure `.rpkg.zst` load throughput (MB/s vs NVMe + libzstd ~1+ GB/s), `mir2rs::build()` warm/cold latency, `[tests.emit]`, `[tests.crates]`, and `snek ffi pack` / `ffi-release-consume` across ≥5 alternating A/B trials via `quest gate`. Keep only measured gains.
   - If `ffi-release-consume` and `ffi-release-reproduce` drop within blocking gate latency/CPU budgets, re-promote them back from `tier = "nightly"` to `tier = "gate"`.

5. **Verification (proven vs SMT-validated vs tested):**
   - **Proven (64-bit Rattle MIR) / SMT-validated (`mir2llvm-tv`):** unchanged; confirm byte-identical emitted Rust (`mir.rs`) and LLVM IR across single-pass `pkg::parse()` and parallel CGU emission.
   - **Tested only:** negative-control tests for wrong `schema_version` / corrupted `.rpkg.zst` / tampered `~/.cache/snek/rs` entries, `RLIMIT_CPU` soft-limit signal test in `snek/src/tester/`, concurrent `Passes::has`/`record` test, `cargo test -p rattle-ir -p mir2rs -p mir2llvm -p snek`, ≥5 alternating A/B trials via `quest gate`, and `nix develop --command just ci`.

## Related

- [Move heavy non-PR-blocking validation suites to Quest nightly and release-gate tiers](/quest/m9/tier-heavy-gate-checks-to-nightly-and-release.md) - re-promote `ffi-release-consume`/`reproduce` once fast
- [Measure inline submodules for parallel mir2rs release code generation](/quest/m23/mir2rs-parallel-cgu-submodules.md) - companion `rustc` CGU parallelism speedup for `[tests.crates]` (`#970`)
- [Port rattle-ir and fixtures to native Rattle](/quest/m24/rattle-ir-and-fixtures.md) - native Rattle port should keep single-pass package parsing
- [Port snek CLI backends and test runner to native Rattle](/quest/m24/rattle-snek-cli-backends-and-test.md) - native Rattle port should keep in-process `ffi pack`, `setrlimit`, and lock-free pass lookup

## Hosts

- linux - benchmarks `.rpkg.zst` load, `[tests.emit]`, `[tests.crates]`, and `snek ffi pack`
- aarch64 - verifies ARM64 `[tests.crates]` wall time and `just ci`
- x86_64 - verifies x86-64 parity and `just ci`
