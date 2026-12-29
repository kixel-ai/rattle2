# [M] Rewrite snek ffi pack in pure Rust and make it standalone in external repos

## Goal

Make `snek ffi pack` work out-of-the-box as a self-contained pure-Rust command inside external repositories (`moq-dev/moq`, `moq-dev/kodecs`) with zero Python and zero repo-local scripts or Nix flake shells:

1. Delete [`ffi/release/package.py`](/ffi/release/package.py) (854 lines) and the `python3 repo.root.join("ffi/release/package.py")` shell-out in [`snek/src/ffi/pack.rs:192-197`](/snek/src/ffi/pack.rs#L192-L197).
2. Remove the remaining snek-repo-only assumptions in [`snek/src/ffi/pack.rs`](/snek/src/ffi/pack.rs): `llvm_shell` (`nix develop .#llvm`), `build_kotlin` (`nix develop .#kotlin`), `build_web` (`nix shell --inputs-from . nixpkgs#binaryen`), and `root_rattle_commit` (which fails when a repo's `snek.toml` omits `[rattle]`, even though `Repo::settings` defaults it).

Non-goals: publishing packages to registries (owned by [`snek-ffi-publish.md`](/quest/m20/snek-ffi-publish.md)), changing the packed artifact formats or `snek-ffi.json` attestation schema, or claiming Rattle proofs over packaging.

## Plan

Decided 2026-12-28 (maintainer, `/quest-plan`):
- ✅ Port [`ffi/release/package.py`](/ffi/release/package.py) into pure Rust inside `snek`, delete the Python builder, and remove snek-repo-only Nix shell and `[rattle]` assumptions in [`snek/src/ffi/pack.rs`](/snek/src/ffi/pack.rs) so `snek ffi pack` and `snek ffi publish` work standalone in external repos (rejected: keeping `package.py` in-repo or embedding Python).

Implementation steps:

1. **Remove snek-repo-only tool/config assumptions in `snek/src/ffi/pack.rs`:**
   - Replace `llvm_shell` (`nix develop .#llvm`), `build_kotlin` (`nix develop .#kotlin`), and `build_web` (`nix shell --inputs-from . nixpkgs#binaryen`) with direct tool discovery on `PATH` (resolving `clang`/`opt`/`llc`/`lld`/`wasm-ld`, `javac`/`kotlinc`/`jar`, and `wasm-opt` from the active environment — checking required versions and failing loud with the exact missing tool name, while optionally falling back to `.#llvm`/`.#kotlin` only when running inside a flake that explicitly defines them or via a clear flag).
   - For Kotlin packaging ([`snek/src/ffi/pack.rs:728-733`](/snek/src/ffi/pack.rs#L728-L733)), resolve the Kotlin stdlib and coroutines jars from `$KOTLIN_STDLIB` / `$COROUTINES` when set or from the `kotlinc` installation's `lib/` directory (failing loud with the exact missing jar name instead of failing on an unset shell variable under `set -u`).
   - Replace `root_rattle_commit` ([`snek/src/ffi/pack.rs:393`](/snek/src/ffi/pack.rs#L393)) with `Repo::pins` / `Repo::settings`'s resolved Rattle commit so external repositories that rely on `snek`'s bundled `[rattle]` default (without repeating `[rattle] commit = ...` in root `snek.toml`) pack cleanly.

2. **Pure-Rust deterministic archive & package builders inside `snek`:**
   - Replace the `python3 ffi/release/package.py` invocation in [`snek/src/ffi/pack.rs`](/snek/src/ffi/pack.rs) with pure-Rust builders (using `tar`, `flate2`, `sha2`, `serde_json`, `toml` already in workspace `Cargo.toml`, plus a minimal deterministic zip writer or `zip` crate with zero-epoch `EPOCH = 0` timestamps, fixed permissions, and sorted entries).
   - Port all metadata resolution (`Cargo.toml` `[package]` + `[workspace.package]` `license`/`repository` validation via `toml`, deleting `package.py`'s hand-rolled Python-3.9 fallback parser) and all package formats:
     - C & C++ tarballs (`CMakeLists.txt`, `pkg-config`, symbol verification against headers).
     - Python `cp311-abi3` / `cp315-abi3t` wheels (`RECORD` SHA-256 digests, `WHEEL`/`METADATA`) and sdist.
     - Swift SwiftPM zip + static XCFramework (`Info.plist`, no Xcode required).
     - Kotlin/Java JAR + Android AAR (`pom.xml` / manifest, replacing hardcoded `snek.ffi` with a configurable `--maven-group` / `[release.ffi.<name>].maven_group` defaulting to `ai.kixel` per the 2026-12-28 maintainer decision in [`snek-ffi-publish.md`](/quest/m20/snek-ffi-publish.md)).
     - Go cgo module (`go.mod`, headers, static libs).
     - Node npm package (`package.json`, `.node` binaries) and Web (`--lang web`, `snek js` npm package).
   - Embed deterministic `snek-ffi.json` attestations (version, git commit, Rattle commit, MIR digests, targets, per-file SHA-256) and enforce all existing fail-closed checks (stale library, missing symbol, non-zero archive timestamps, missing license/repository, incompatible semver break).

3. **Delete `ffi/release/package.py` and port its unit tests to Rust:**
   - Delete [`ffi/release/package.py`](/ffi/release/package.py) and migrate the unit/negative checks from `ffi/release/test_package.py` into Rust tests in [`snek/src/ffi/pack/test.rs`](/snek/src/ffi/pack/test.rs) (deleting `ffi/release/test_package.py` once every assertion is covered).
   - Update `quest.toml`, `docs/snek-ffi.md`, and `ffi/release/reproduce.sh` / `consume.sh` so nothing references `package.py`.

4. **Verification (proven vs tested):**
   - **Proven:** Rattle's 64-bit MIR proofs are unchanged; packaging is **tested only**.
   - **Tested only:**
     - Run `just ffi-release slab` (`ffi/release/reproduce.sh`: byte-identical artifacts across two checkouts at different paths) and `just ffi-release-consume` (`ffi/release/consume.sh`: installing and replaying `moq_wire` across C, C++, Go, Python 3.11/3.15/3.15t, sdist, Kotlin, Node, Bun, Web).
     - Add an external-repo standalone test (in [`snek/tests/standalone.sh`](/snek/tests/standalone.sh) or `snek/src/ffi/pack/test.rs`) running `snek ffi pack` inside a temp repo that has **no** `ffi/release/package.py`, **no** `flake.nix` `.#llvm`/`.#kotlin` shells, **no** `[rattle]` table in its `snek.toml`, and **no** `python3` on `PATH` (for non-Python targets), verifying true standalone portability for `moq` and `kodecs`.
     - Run `just ci`.

## Related

- [Add snek ffi publish over platform CLIs](/quest/m20/snek-ffi-publish.md) - directly unblocked for standalone external repositories
