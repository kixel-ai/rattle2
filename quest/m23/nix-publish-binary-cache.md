# [S] Publish snek and snek-rs Nix packages to nix.kixel.quest on main

## Goal

Publish `packages.{x86_64,aarch64}-linux.{snek,snek-rs}` (and `packages.aarch64-darwin.{snek,snek-rs}` where built) to `https://nix.kixel.quest` automatically on `main` via `.github/workflows/` with CI store-path readback verification, and document exact `inputs.quest.follows` cache-hit trade-offs — so downstream Nix CI (`kixel-ai/klaw`, `moq-dev/moq`, `moq-dev/kodecs`) substitutes prebuilt `snek` / `snek-rs` store paths instead of cold-compiling `snek` + `zstd-sys` from source.

Non-goals: delaying `m22`'s off-Nix `snek-v0.4.0` release, building downstream Rattle packages (tracked in [`nix-build-rattle-package.md`](/quest/m23/nix-build-rattle-package.md)), or pushing untrusted PR branches to `https://nix.kixel.quest`.

## Plan

Verified baseline on `main`:
- [`flake.nix:5-8`](/flake.nix#L5-L8) configures `extra-substituters = [ "https://nix.kixel.quest" ]`, but zero workflows in [`.github/workflows/`](/.github/workflows) currently build and push `packages.*.snek` or `packages.*.snek-rs` to `nix.kixel.quest`.
- [`nix-lightweight-snek-rs-package.md`](/quest/m23/nix-lightweight-snek-rs-package.md) adds the LLVM-free `packages.${system}.snek-rs` output so both `snek` and `snek-rs` are published together.

Implementation steps:

1. **Add `main`-only binary-cache publish workflow in `.github/workflows/`:**
   - Trigger on `main` pushes (and `workflow_dispatch`) on trusted runners (`x86_64-linux`, `aarch64-linux`, and `aarch64-darwin` where a runner is available), never pushing from untrusted fork PRs.
   - Build `.#snek` and `.#snek-rs`, push their closures to `https://nix.kixel.quest` using the provisioned Attic/Nix-cache CI write secret (unprinted), and perform an explicit store-path readback check (`nix path-info --store https://nix.kixel.quest <store-path>` or equivalent HTTP `.narinfo` verification) so silent upload failures fail the job closed.
2. **Document `inputs.quest.follows` cache-hit trade-offs:**
   - Document in [`docs/proving.md`](/docs/proving.md) / [`README.md`](/README.md) how overriding `snek`'s `inputs.nixpkgs.follows` or `inputs.quest.follows` changes derivation hashes and misses `nix.kixel.quest` binary cache hits, alongside the recommended consumer `flake.nix` snippet using `snek.packages.${system}.snek-rs` without overriding `snek`'s `nixpkgs` input.
3. **Verification (proven vs tested):**
   - **Proven (64-bit Rattle MIR) / SMT-validated (`mir2llvm-tv`):** unchanged.
   - **Tested only:**
     - Verify workflow syntax, runner allowlist rules (`repo-settings` / `kixel-ai/dotfiles` if applicable), and a live run on `main` (or `workflow_dispatch`) confirming `.#snek` and `.#snek-rs` store paths read back cleanly from `https://nix.kixel.quest`.
     - Run `just fix` and `nix develop --command quest gate just ci`.

## Required

- [Expose lightweight LLVM-free packages.snek-rs in flake.nix](/quest/m23/nix-lightweight-snek-rs-package.md) - defines `packages.${system}.snek-rs` to publish alongside `packages.${system}.snek`

## Waiting

- Maintainer (action): provision the `nix.kixel.quest` Attic/Nix-cache CI write secret in `kixel-ai/snek`'s GitHub Actions repository/environment secrets for `.github/workflows/` — verify by checking secrets in `kixel-ai/snek` and confirming Attic push authorization against `https://nix.kixel.quest`.

## Closes

- [Publish snek binary to nix.kixel.quest and offer a lightweight snek-rs package without LLVM 23](https://github.com/kixel-ai/snek/issues/996)

## Related

- [Expose hermetic lib.buildRattlePackage helper in flake.nix](/quest/m23/nix-build-rattle-package.md) - complementary downstream Nix fleet packaging helper
- [Verify stage-1 == stage-2 self-hosting bootstrap and retire Rust snek](/quest/m24/self-host-bootstrap-and-retire-rust-snek.md) - continues publishing `packages.*.snek` and `packages.*.snek-rs` after self-hosted cutover

## Hosts

- linux - builds and pushes `x86_64-linux` and `aarch64-linux` packages to `nix.kixel.quest` and runs `just ci`
- macos - builds and pushes `aarch64-darwin` packages where runner is available
- nix - verifies `nix path-info` readback against `https://nix.kixel.quest`
- x86_64
- aarch64
