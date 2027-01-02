# [S] Gate mir.map behind --map and add offline Nix mir2rs emit helper

## Goal

Eliminate two consumer friction points in `snek rs emit` and offline Nix Cargo builds ([`#998`](https://github.com/kixel-ai/snek/issues/998)):

1. Gate `mir.map` emission in `snek rs emit` behind an explicit `--map` flag (keeping `snek rs inspect` working via cache or `--map`) so `--out` never pollutes consumer source trees (or `m24` per-crate cutover trees like `snek-ts`) with `mir.map`.
2. Expose a reproducible offline Nix fixed-output MIR-fetch + `snek rs emit` helper in [`flake.nix`](/flake.nix) (sharing the fixed-output MIR-fetching primitive with [`nix-build-rattle-package.md`](/quest/m23/nix-build-rattle-package.md)) that preserves fail-closed `mir/rpkg.sha256` + `mir/sources.sha256` + translator-digest verification inside offline Nix sandboxes (`crane`/`crate2nix`/`buildRustPackage`) without checking `mir.rs` into git.

Non-goals: re-exposing `mir2rs` as a `crates.io` `build-dependency` (contradicts [`VISION.md:20`](/VISION.md)'s zero-`build-dep` policy and `m24` Wave 5 deletion of Rust `mir2rs`), changing `snek rs materialize` (which already strips `mir.map` at [`snek/src/rs/package.rs:36-37`](/snek/src/rs/package.rs#L36-L37) for `crates.io` tarballs), or replacing [`snek/tests/consumer/build.rs`](/snek/tests/consumer/build.rs)'s existing `OUT_DIR` pattern for online git checkouts.

## Plan

Verified baseline on `main`:
- External consumers already have a documented `OUT_DIR` `build.rs` pattern ([`snek/tests/consumer/build.rs:24-58`](/snek/tests/consumer/build.rs#L24-L58), [`docs/proving.md:257-271`](/docs/proving.md)) that avoids checking `src/generated/` into git, but invoking `snek rs emit` inside an offline Nix sandbox has no fixed-output MIR-fetching helper.
- [`mir2rs/src/config.rs:640-643`](/mir2rs/src/config.rs#L640-L643) and [`snek/src/rs.rs:219-240`](/snek/src/rs.rs#L219-L240) unconditionally write `mir.map` into `--out` during `snek rs emit`, even though only `snek rs inspect` ever reads it and `snek rs materialize` already filters it out ([`snek/src/rs/package.rs:36-37`](/snek/src/rs/package.rs#L36-L37)).

Implementation steps:

1. **Gate `mir.map` behind `--map` in `snek rs emit`:**
   - Add `--map` (default `false`) to `snek rs emit` in [`snek/src/rs.rs`](/snek/src/rs.rs) so `write_output` omits `mir.map` unless `--map` is passed (and cleans up any stale `mir.map` left in `--out` from previous runs).
   - Ensure `snek rs inspect` continues to read `mir.map` directly from `~/.cache/snek/rs` (or an explicit `--map` / emit output) without regressing any inspect tests.
2. **Expose a shared offline Nix fixed-output MIR-fetch + `snek rs emit` helper:**
   - Design one shared Nix fixed-output MIR-fetching primitive (`lib.fetchMir` / `lib.emitRust`, coordinated with [`nix-build-rattle-package.md`](/quest/m23/nix-build-rattle-package.md)) that reads `mir/rpkg.sha256` and `mir-url` from a crate/repo. Because `mir/rpkg.sha256` hashes the **decompressed** `rpkg.json` rather than the `.rpkg.zst` archive ([`docs/proving.md`](/docs/proving.md) line 245, [`snek/src/baseline.rs:51-59`](/snek/src/baseline.rs#L51-L59)), `lib.fetchMir` must download `<hash>.rpkg.zst`, decompress it with `zstd`, and emit the decompressed `rpkg.json` as the fixed-output derivation output so Nix's `outputHash` matches `mir/rpkg.sha256` identically regardless of zstd compression parameters — then either pass the verified `rpkg.json` directly via a `--mir` input flag on `snek rs emit` or recompress it when seeding an offline `SNEK_CACHE_DIR` / `XDG_CACHE_HOME` inside Nix Cargo builds.
   - Preserve fail-closed verification of `mir/rpkg.sha256`, `mir/sources.sha256`, and `snek`'s translator digest inside the sandbox — never skipping hash checks or falling back to network access.
   - Document the offline Nix `build.rs` / `crane` / `buildRustPackage` integration pattern in [`docs/proving.md`](/docs/proving.md).
3. **Verification (proven vs tested):**
   - **Proven (64-bit Rattle MIR) / SMT-validated (`mir2llvm-tv`):** unchanged.
   - **Tested only:**
     - Test `snek rs emit --out ...` omits `mir.map` by default, cleans up a pre-existing `mir.map`, writes `mir.map` with `--map`, and `snek rs inspect` continues passing.
     - Test the offline Nix helper in a network-disabled derivation building a consumer Cargo crate from a Rattle crate without checked-in `mir.rs`, plus a negative control confirming tampered `mir/rpkg.sha256` or stale `mir/sources.sha256` fails closed inside the sandbox.
     - Run `just fix` and `nix develop --command quest gate just ci`.

## Closes

- [mir2rs: support build-time or Nix-derivation generation of mir.rs for external consumers](https://github.com/kixel-ai/snek/issues/998)

## Related

- [Expose hermetic lib.buildRattlePackage helper in flake.nix](/quest/m23/nix-build-rattle-package.md) - shares the Nix fixed-output MIR-fetching primitive
- [Omit unused simd.rs and add opt-in shared mir2rs-rt crate](/quest/m23/mir2rs-optional-simd-and-shared-rt.md) - complementary workspace generated-file reduction
- [Wire rs, c, js, ffi, tv, release, build, run, and test into native-Rattle snek](/quest/m24/rattle-snek-cli-backends-and-test.md) - self-hosted `snek` preserves `--map` and offline MIR-cache flags

## Hosts

- linux - runs `snek rs emit`/`inspect` tests, offline Nix derivation tests, and `just ci`
- nix - verifies hermetic fixed-output MIR fetch and offline sandbox emit
- x86_64
- aarch64
