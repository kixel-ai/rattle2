# [S] Isolate migrate into its own Cargo workspace

## Goal

Move [`migrate/`](/migrate) out of the root Cargo workspace into its own standalone `[workspace]` with a dedicated `paths`-scoped `quest.toml` CI gate, purging `ra_ap_syntax` and its ~20 transitive crates (including 3 of the 8 major-version duplicates in root `Cargo.lock`: `hashbrown 0.14`, `rustc-hash 1.1`, and 40k-LOC `winnow 0.7`) from root `Cargo.lock` and `[tests.clippy]` without weakening `migrate`'s own CI coverage.

Non-goals: replacing `ra_ap_syntax` inside `migrate` (lossless CST trivia preservation is required for source rewrites) or changing `just migrate`'s CLI behavior.

## Plan

Decided 2026-12-25: ✅ move `migrate` into its own standalone Cargo workspace with a `paths`-scoped `quest.toml` gate (rejected: keeping `migrate` in the root workspace where its ~20 transitive deps and 3 major-version duplicates slow every workspace clippy/lockfile resolution).

- **Split `migrate` out of the root workspace:**
  - In root [`Cargo.toml`](/Cargo.toml), remove `"migrate"` from `[workspace].members` and add `"migrate"` to `[workspace].exclude` (alongside `".tmp"`).
  - In [`migrate/Cargo.toml`](/migrate/Cargo.toml), add `[workspace]`, set `edition = "2024"` and `publish = false` directly (dropping `.workspace = true`), and inline `[lints.clippy] undocumented_unsafe_blocks = "deny"`.
  - Generate and commit `migrate/Cargo.lock` and refresh root [`Cargo.lock`](/Cargo.lock).
- **Update scripts, `snek`, and CI gates:**
  - In [`rattle/migrate.sh`](/rattle/migrate.sh) (`lines 40-41`), pass `--manifest-path migrate/Cargo.toml` to `cargo build` and `cargo run`.
  - In [`justfile`](/justfile) (`miri` recipe), drop `--exclude migrate`.
  - In [`snek/src/testing/targets.rs`](/snek/src/testing/targets.rs) (`TOOLS`), remove `"migrate"`.
  - In [`quest.toml`](/quest.toml): remove `"migrate/src/**"` from `[tests.clippy]` and `"migrate/**"` + `-p migrate` from `[tests.tools]`, and add a dedicated `[tests.migrate]` gate (`tier = "gate"`, `paths = ["migrate/**", "rust-toolchain.toml"]`) running `cargo clippy --manifest-path migrate/Cargo.toml --all-targets -- -D warnings` and `cargo test --manifest-path migrate/Cargo.toml`.
- **Verification (tested, not proven):**
  - Run `cargo tree --locked -d` on the root workspace and confirm `hashbrown 0.14.5`, `rustc-hash 1.1.0`, `winnow 0.7.15`, `ra_ap_syntax`, and `rowan` are absent from root `Cargo.lock`.
  - Run `just ci` and (on x86-64 Linux) `just test-migrate`.

## Hosts

- linux - `just test-migrate` requires Rattle on x86-64 Linux
- x86_64
