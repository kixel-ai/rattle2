# [S] Narrow quest.toml invalidations, split snek-std and plans, and optimize loom

## Goal

Cut false task-cache invalidations by 2×–5× across `quest.toml` (eliminating stale `"rattle/**/snek.toml"` and redundant default-shell `"flake.*"` globs), stop re-running `snek-std`'s 56.3 s debug `loom` models on 73% of merges (and speed them up 3× with `[profile.dev.package.loom]`), stop re-running `parity`'s 21 s `scale` test on 79% of merges, and tune excessive `-O3` dev-test compile profiles where measured beneficial.

Non-goals: breaking Cargo/FFI lock convoys or adding `[setup.snek]` (owned by [`cargo-lock-convoy-and-setup`](/quest/m9/ci-speedup/cargo-lock-convoy-and-setup.md)), removing `snek-std` early (owned by [`ffi-glue-direct`](/quest/m13/ffi-glue-direct.md)), or caching `[tests.native]` across hosts (its Linux `UDP_SEGMENT`/`UDP_GRO` tests exercise real host kernels).

## Plan

Decided 2026-12-25:
- ✅ Split `[tests.snek-std]` out of `[tests.snek-ffi]` and add `[profile.dev.package.loom] opt-level = 3` now rather than waiting for [`ffi-glue-direct`](/quest/m13/ffi-glue-direct.md) to delete `snek-std`, since the split is ~15 lines and saves ~50 s on 73% of merges immediately (measured: `snek-std` drops from 56.3 s to 18.7 s optimized, and skips ~99% of merges via cache).
- ✅ Split `[tests.plans-standing]` (`cargo test -p parity --test standing`, ~4–12 s) out of `[tests.plans]` so `rattle/**/{src,proofs,specs,lemmas}/**` no longer triggers the 21 s `scale` + `plan`/`ledger`/`schedule` suite on 79% of merges (rejected: dropping repo-wide standing parity coverage).
- ✅ Keep `[tests.native]` `cache = false` because [`native/tests/contracts/udp.rs`](/native/tests/contracts/udp.rs) exercises host kernel UDP behavior (rejected: sharing `[tests.native]` passes across hosts).

**The `loom` models of `snek-std` are gone** since https://github.com/kixel-ai/rattle2/pull/333, and its 56.3 s and 18.7 s above were measured with them. Only `fanout` and `lock_free` use `loom` now, so measure again before the split and the `loom` profile.

Implementation:

- **Remove stale `"rattle/**/snek.toml"` and redundant `"flake.*"` globs ([`quest.toml`](/quest.toml), [`snek/src/tester/test.rs`](/snek/src/tester/test.rs)):**
  - PR #337 already changed `mir2rs::build()` to read only its own crate's `snek.toml`. Replace `"rattle/**/snek.toml"` in `mir2js`, `mir2wasmgc`, `snek-ffi`, `snek-ffi-c`, `snek-ffi-libraries`, `snek-ffi-python`, and `ffi` with only the specific `rattle/<crate>/snek.toml` files each task actually reads (matching the crates whose `mir/**` are already listed in each task).
  - Remove `"flake.*"` from `paths` on tasks that only use the default dev shell (`snek-ffi`, `mir2js`, `mir2wasmgc`, `ffi` — `quest test` already hashes the default devShell derivation, so listing `"flake.*"` reads raw bytes and falsely busts caches on edits to `devShells.android`/`bench`/`fmt`). Keep `"flake.*"` only on tasks that explicitly invoke another flake output (`prove` -> `.#rattle-root`, `mir2llvm` -> `.#llvm`, `mir2llvm-tv` -> `.#tv`, `snek-ffi-{c,libraries}` -> `.#go`, `snek-ffi-python` -> `.#pythons`).
  - Extend `the_passes_of_quest_toml_name_what_they_depend_on` in [`snek/src/tester/test.rs`](/snek/src/tester/test.rs) to assert `"rattle/**/snek.toml"` appears only on whole-workspace tasks (`clippy`, `crates`, `emit`, `tools`, `plans-standing`).
- **Split `[tests.snek-std]` and optimize `loom` ([`quest.toml`](/quest.toml), [`Cargo.toml`](/Cargo.toml)):**
  - Split `[tests.snek-ffi]` into `[tests.snek-ffi]` (`cargo test -p snek-ffi`, dropping `"snek-std/**"`) and `[tests.snek-std]` (`cargo test -p snek-std`, `paths = ["*/Cargo.toml", "Cargo.*", "generated/*/Cargo.toml", "rust-toolchain.toml", "snek-std/**"]`, no `after = ["mir"]` needed).
  - Add `[profile.dev.package.loom] opt-level = 3` and `[profile.dev.package.snek-std] opt-level = 2` in root [`Cargo.toml`](/Cargo.toml).
- **Split `[tests.plans-standing]` out of `[tests.plans]` ([`quest.toml`](/quest.toml)):**
  - Move `rattle/**/{src,proofs,specs,lemmas}/**` and `rattle/**/snek.toml` onto a dedicated `[tests.plans-standing]` gate running `cargo test -p parity --test standing`, and run the remaining integration tests (`cargo test -p parity --test ledger --test plan --test recorded --test scale --test schedule`) in `[tests.plans]` watching only `snek/**`, `parity/**`, `mir2rs/**`, `mir2llvm/src/**`, `rattle-ir/**`, `rattle/snek_*/mir/**`, `rattle/snek_*/snek.toml`, `generated/build.rs`, `generated/lib.rs`, `snek.toml`, and workspace manifests (ensuring every test binary in `parity/Cargo.toml` is covered by one of the two tasks).
- **Benchmark and tune dev-profile `-O3` on `rattle-ir` / `mir2llvm-tv` ([`Cargo.toml`](/Cargo.toml)):**
  - Measure cold compile + test runtime of `rattle-ir`, `mir2llvm-tv`, and downstream translation (`emit` / `mir2js`) at `opt-level = 2` vs `3` via `quest gate` (baseline `cargo test -p rattle-ir` spends 33.4 s compiling vs 1.78 s running at `-O3`), lowering `opt-level` to `2` (or `1` for `mir2llvm-tv`) only where cold compile drops materially without regressing warm translation speed.
- **Verification (tested, not proven):**
  - Run `quest test --explain-key` on every modified task to confirm keys change when real inputs change and stay identical on unrelated `rattle/<other>/snek.toml` and `flake.nix` `devShells.android` edits.
  - Benchmark `[tests.snek-ffi]`, `[tests.snek-std]`, `[tests.plans]`, and `[tests.plans-standing]` via `quest gate` before and after, and run `just ci`.

## Related

- [Write Python's extension in Rattle](/quest/m13/ffi-glue-direct.md) - removes `snek-std`
