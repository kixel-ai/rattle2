# [M] Measure and consolidate quest.toml and snek test Cargo target directories

## Goal

Measure per-directory worktree disk usage and `mbx` artifact materialization across `.tmp/targets/*` and `.tmp/targets/crates/*`, then consolidate compatible [`quest.toml`](/quest.toml) Cargo tasks onto a bounded 3–4 lane `flock` target pool (or 2–3 grouped persistent buckets if measurements show equivalent wall time) and prune redundant `.tmp/targets/crates/*` isolation, while fixing leaked default `target/` at [`quest.toml:203,220`](/quest.toml#L203) and keeping `just ci` p95 wall time free of `target/.cargo-lock` serialization convoys.

Non-goals: changing [`Cargo.toml`](/Cargo.toml) per-package `opt-level` overrides without separate benchmark justification, removing [`nix/shells/llvm.nix`](/nix/shells/llvm.nix) or [`nix/shells/tv.nix`](/nix/shells/tv.nix), weakening `snek test` sanitizer or cross-target coverage, or removing `rust2` (tracked in [`delete-rust2.md`](/quest/m14/delete-rust2.md)).

## Plan

Decided 2026-12-28 (maintainer, `/quest-import` [#647](https://github.com/kixel-ai/snek/issues/647)): ✅ revise commit `ce9909909` (2026-12-25, PR #424) with a measurement-gated consolidation — measure per-directory disk usage and `mbx` materialization first, then consolidate compatible [`quest.toml`](/quest.toml) Cargo tasks onto a bounded 3–4 lane `flock` target pool (or 2–3 grouped persistent buckets if benchmarks show equivalent p95 wall time) and prune redundant `.tmp/targets/crates/*` isolation without reintroducing `target/.cargo-lock` serialization convoys (rejected: collapsing all tasks onto a single shared `target/` without lock-convoy measurement, which risks regressing the 730–1,250 s p95 wall times measured before `ce9909909`; rejected: keeping all 11+ per-task target directories and relying solely on host-side `dotfiles clean-worktrees` eviction, which bounds post-merge disk only and saves zero active compile/write I/O).

1. **Measure baseline worktree disk usage, `mbx` materialization, and `just ci` p95 wall time:**
   - Run a clean `just ci` and record `du -sh target .tmp/targets/* .tmp/targets/crates/*` to attribute the measured 27–34 GiB/worktree footprint (146 GiB across active `azure-arm` worktrees and 27.6 TiB/48h host write amplification) across:
     - the 11 explicit [`quest.toml`](/quest.toml) `.tmp/targets/<task>` directories: `setup` ([`quest.toml:63,69`](/quest.toml#L63)), `clippy` ([`quest.toml:294`](/quest.toml#L294)), `tools` ([`quest.toml:387`](/quest.toml#L387)), `plans` ([`quest.toml:468`](/quest.toml#L468)), `plans-standing` ([`quest.toml:548`](/quest.toml#L548)), `mir2llvm` ([`quest.toml:632`](/quest.toml#L632)), `mir2llvm-web` ([`quest.toml:699`](/quest.toml#L699)), `mir2llvm-tv` ([`quest.toml:744`](/quest.toml#L744)), `snek-ffi` ([`quest.toml:781`](/quest.toml#L781)), `native` ([`quest.toml:1020`](/quest.toml#L1020)), and `ffi` ([`quest.toml:1589`](/quest.toml#L1589)), plus [`rattle/snek.sh:21`](/rattle/snek.sh#L21) (`.tmp/targets/snek-core`);
     - leaked default `target/` from ARM64 `[tests.prove]` ([`quest.toml:203`](/quest.toml#L203)), `[tests.standalone]` ([`quest.toml:220-221`](/quest.toml#L220-L221)), and [`rattle/test_runner.sh:45-49`](/rattle/test_runner.sh#L45-L49);
     - `.tmp/targets/crates/<target>` ([`snek/src/tester/scratch.rs:62-97`](/snek/src/tester/scratch.rs#L62-L97), [`snek/src/testing/targets.rs:163-169,265-402`](/snek/src/testing/targets.rs#L163-L169)): up to ~11 default persistent target dirs per host (`debug`, `release`, `scalar`, `neon` or `avx2`/`no-avx2-fma`, `simd128`, `asan`, `tsan`, `wasm32`, `web`, `armv7`, `armv7-gnu`) plus Miri targets (`miri`, `miri-scalar`, `miri-i686`, `miri-s390x`, `miri-i586`) and ephemeral lock-contention fallback dirs.
   - Check how `mbx` materializes cached `.rlib`/`.rmeta`/binary artifacts into each target dir (link counts / `stat` inodes: byte copy vs hardlink/reflink). Because [`Cargo.toml:98-145`](/Cargo.toml#L98-L145) compiles 9 crates (`sha2`, `zstd-sys`, `ruzstd`, `klaw`, `mir2llvm`, `mir2llvm-tv`, `mir2rs`, `rattle-ir`, `rattle-lower`) at `opt-level = 3` in `dev`, `snek` at `opt-level = 2`, and 4 `snek_*` crates at `opt-level = 1`, byte-copying cached units into 11+ directories multiplies disk usage and write amplification. If `mbx` copies rather than hardlinks/reflinks cached artifacts, file an upstream `mbx` issue with measured numbers, use-case, and alternatives.
   - Record baseline `just ci` p50/p95 wall time and `Blocking waiting for file lock on build directory` counts so the revision of `ce9909909` (originally introduced after measuring 730–1,250 s p95 `target/.cargo-lock` convoys before `[setup.snek]` existed) is benchmark-verified.

2. **Consolidate compatible `quest.toml` Cargo target directories without lock convoys:**
   - Toolchain compatibility is already verified: [`nix/shells/llvm.nix:22`](/nix/shells/llvm.nix#L22) and [`nix/shells/tv.nix:4`](/nix/shells/tv.nix#L4) both use `pkgs.mkShellNoCC`, giving identical Rust CC/`RUSTFLAGS` to [`nix/shells/default.nix:12-17,89`](/nix/shells/default.nix#L12-L17). Thus `mir2llvm`, `mir2llvm-web`, and `mir2llvm-tv` do not need isolated target directories for toolchain reasons.
   - Replace the 11 per-task `.tmp/targets/<task>` dirs with:
     - **Default design — a bounded 3–4 lane `flock` target pool** (e.g., `.tmp/targets/lane-0..lane-3` acquired by a small `flock` wrapper script, keeping `.tmp/targets/setup` dedicated to `[setup.snek]`/`[setup.mir]` executables so running tests never contend with or overwrite setup binaries), OR
     - **2–3 grouped persistent buckets** (e.g., `setup` for `snek`/FFI binaries, `cargo` for `tools`/`plans`/`plans-standing`/`snek-ffi`/`native`/`ffi`, and `llvm`/`clippy` where warranted) if Step 1/Step 4 measurements demonstrate equivalent concurrent `just ci` p95 wall time without `.cargo-lock` convoys.
   - Verify whether mixing `cargo clippy` (`[tests.clippy]`, [`quest.toml:294`](/quest.toml#L294)) into a `cargo test` lane triggers dependency rebuild churn; if so, keep `clippy` in its own dedicated bucket.
   - Ensure ARM64 `[tests.prove]` ([`quest.toml:203`](/quest.toml#L203)), `[tests.standalone]` ([`quest.toml:220-221`](/quest.toml#L220-L221)), and [`rattle/test_runner.sh:45-49`](/rattle/test_runner.sh#L45-L49) reuse `.tmp/targets/setup` (or a lane dir) instead of creating a default `target/` directory (if not already landed by `worktree-disk-and-redundant-nix-cleanup.md`), and keep [`rattle/snek.sh:21`](/rattle/snek.sh#L21) (`.tmp/targets/snek-core`) from proliferating an extra untracked target dir when `CARGO_TARGET_DIR` is unset.
   - Keep every [`quest.toml`](/quest.toml) `run` command checkout-independent so `quest test --explain-key` cache keys stay identical across worktree paths (preserving `ce9909909`'s key-stability invariant).

3. **Audit and prune redundant `.tmp/targets/crates/*` isolation in `snek test`:**
   - Audit each target in [`snek/src/testing/targets.rs:163-169,265-402`](/snek/src/testing/targets.rs#L163-L169) and [`snek/src/tester/scratch.rs:62-97`](/snek/src/tester/scratch.rs#L62-L97) against Cargo's built-in target-triple and profile namespacing:
     - Keep separate target directories only where identical `(triple, profile)` runs use conflicting `RUSTFLAGS`/`RUSTC_BOOTSTRAP`/`CARGO_PROFILE_DEV_OPT_LEVEL`/`-Zbuild-std` (e.g., `asan`, `tsan`, `scalar`, `avx2`/`neon`, and `simd128` vs `wasm32`, which both target `wasm32-wasip1` with conflicting `opt-level`/`target-feature`) or where concurrently scheduled targets would serialize on `.cargo-lock`.
     - Consolidate targets that already have disjoint Cargo namespaces (distinct triples such as `wasm32-wasip1`, `wasm32-unknown-unknown`, `armv7-unknown-linux-musleabihf`, `armv7-unknown-linux-gnueabihf`, or distinct profiles `debug` vs `release`) onto shared directories or a bounded crate-lane pool where Step 1 shows meaningful disk savings without `.cargo-lock` serialization or fingerprint thrashing.
     - Verify whether ephemeral fallback dirs (`scratch.rs:90-96`) trigger during normal `just ci` and confirm they are always removed on drop/exit.

4. **Verification (proven vs tested):**
   - **Proven:** None (CI/Cargo target-dir configuration and `snek test` scratch plumbing only; no Rattle MIR changes).
   - **Tested only:** Compare before/after `du -sh target .tmp/targets/* .tmp/targets/crates/*` after a clean `just ci` (confirming significant disk reduction from the 27–34 GiB/worktree baseline and zero default `target/` directory created), compare concurrent `just ci` p50/p95 wall time and Cargo lock-wait counts (confirming no return of `ce9909909`'s 730–1,250 s p95 convoy), confirm `quest test --tier gate --explain-key` stays checkout-independent across two paths, run `cargo test -p snek`, and run `just ci`.

## Hosts

- linux - measures full gate target-dir disk usage, `flock` lane concurrency, and `mbx` materialization

## Closes

- https://github.com/kixel-ai/snek/issues/647

## Related

- [Narrow quest.toml FFI blast radius, remove double packing, and parallelize serial FFI scripts](/quest/m9/narrow-gate-blast-radius-and-ffi-parallelism.md) - reuses `.tmp/targets/setup` (not a new `setup-ffi` dir) for feature-scoped `[setup.snek-ffi]`
- [Remove rust2, and say what it still holds](/quest/m14/delete-rust2.md) - concurrent PR simplifying `quest.toml` `[tests.ffi]`
