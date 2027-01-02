# [M] Expose hermetic lib.buildRattlePackage helper in flake.nix

## Goal

Expose a hermetic, offline `lib.buildRattlePackage` helper in [`flake.nix`](/flake.nix) for reproducible multi-binary NixOS fleets (`moq-dev/moq.pro`, `moq-dev/metrics`, and later self-hosted `snek` itself) with an explicit derivation and cache-key contract covering backend (`x86-model` verified default vs hosted `mir2llvm`), target/ABI, pinned Rattle/stdlib/MIR inputs, `[foreign.hosted]` libraries, compiler flags, and reproducible SBOM/timestamps — verified on one pure-Rattle binary and one hosted foreign binary with clean-machine byte/metadata readback and cache-invalidation tests.

Non-goals: keeping `crate2nix` + `mir2rs` for native Rattle services, bundling `snek`'s own Nix binary-cache publishing (tracked independently in [`nix-publish-binary-cache.md`](/quest/m23/nix-publish-binary-cache.md)), or allowing network access during non-fixed-output build derivations.

## Plan

Verified baseline on `main`:
- [`flake.nix:23-74`](/flake.nix#L23-L74) exports `packages.{snek, default, ...}` and `devShells.*`, with zero `lib.buildRattlePackage` helper for downstream flakes.
- [`snek/package.nix:1-123`](/snek/package.nix#L1-L123) only builds `snek` via `buildRustPackage`, forcing downstream NixOS fleets to hand-roll `runCommand` wrappers around offline stdlib/MIR/foreign wiring.
- **Sequencing note:** This quest wraps `snek build` / `--from-mir` from [`native-rattle-workspace-workflow.md`](/quest/m24/native-rattle-workspace-workflow.md) (tracked in `## Waiting` because `quest check` forbids `m23` listing an `m24` quest under `## Required`, preventing premature scheduling once `hosted-llvm-foreign-linking.md` lands) alongside [`hosted-llvm-foreign-linking.md`](/quest/m21/hosted-llvm-foreign-linking.md) (`[foreign.hosted]` schema) rather than wrapping ad-hoc `snek prove --executable` / `image.sh` scripts.

Implementation steps:

1. **Define the hermetic `lib.buildRattlePackage` derivation and cache-key contract:**
   - Export `lib.buildRattlePackage` (plus the shared fixed-output MIR-fetching primitive `lib.fetchMir` coordinated with [`mir2rs-offline-nix-emit-and-map-flag.md`](/quest/m23/mir2rs-offline-nix-emit-and-map-flag.md), which downloads `<hash>.rpkg.zst`, decompresses it with `zstd`, and outputs the decompressed `rpkg.json` so Nix's `outputHash` matches `mir/rpkg.sha256` per [`docs/proving.md`](/docs/proving.md) line 245 and [`snek/src/baseline.rs:51-59`](/snek/src/baseline.rs#L51-L59)) from [`flake.nix`](/flake.nix).
   - Model every build input explicitly in the derivation inputs so Nix cache keys are exact and fail-closed:
     - **Backend & verification mode:** verified `x86-model` default on `x86_64-linux` vs explicit `hosted = true` (`mir2llvm`) vs `--from-mir` (never silently downgrading verified builds to `--unproved`).
     - **Target, ABI, & compiler flags:** explicit target triple/CPU profile (`--o3`, `--debug`, feature flags) and pinned `snek` + Rattle/stdlib/MIR fixed-output inputs.
     - **`[foreign.hosted]` inputs:** declared C/system `buildInputs` / archives and `imports.axioms`, hashed into the derivation cleanly.
     - **Reproducibility & provenance metadata:** deterministic `SOURCE_DATE_EPOCH` / prefix-mapped paths and an emitted provenance/SBOM JSON file recording exact `rpkg.sha256`, `sources.sha256`, verification tier (`proven`, `conditional`, `tested (mir2llvm)`), and pinned compiler commit.
2. **Verify on two real vertical slices + cache-invalidation tests:**
   - Build one pure-Rattle verified binary and one hosted `[foreign.hosted]` binary through `lib.buildRattlePackage` inside offline Nix sandboxes (zero network access outside fixed-output MIR/stdlib fetchers).
   - Verify clean-machine byte/metadata readback (running the output binary in an empty environment with zero `snek`/Rust toolchain on `PATH`, checking `ldd`/`otool` closure hygiene and the emitted provenance JSON).
   - Add negative / cache-invalidation controls confirming that modifying a Rattle source file, `mir/rpkg.sha256`, a `[foreign.hosted]` C source or `imports.axioms`, or backend/CPU flags changes the derivation hash and fails closed on mismatched hashes.
3. **Document & verify (proven vs tested):**
   - **Proven (64-bit Rattle MIR):** preserved intact when `buildRattlePackage` runs verified `x86-model` or consumes verified proved MIR; Nix packaging and hosted `mir2llvm` builds are **tested only**.
   - **Tested only:** document `lib.buildRattlePackage` usage in [`docs/proving.md`](/docs/proving.md) (noting future dogfooding in [`self-host-bootstrap-and-retire-rust-snek.md`](/quest/m24/self-host-bootstrap-and-retire-rust-snek.md)), run `nix flake check` / `nix build` tests, `just fix`, and `nix develop --command quest gate just ci`.

## Required

- [Support declared [foreign] linking and conditional axioms in hosted mir2llvm builds](/quest/m21/hosted-llvm-foreign-linking.md) - settles the `[foreign.hosted]` schema for hosted foreign binaries

## Waiting

- kixel-ai/snek: [Add native Rattle workspace workflow (snek build, snek run, snek test --native)](/quest/m24/native-rattle-workspace-workflow.md) lands on `main` so `snek build` / `--from-mir` exist to wrap (kept in `## Waiting` instead of `## Required` because `quest check` forbids `m23` requiring `m24`). Check `test ! -e quest/m24/native-rattle-workspace-workflow.md`.

## Closes

- [Add Nix flake packaging helpers (buildRattlePackage / snek nix) for reproducible multi-binary NixOS fleets](https://github.com/kixel-ai/snek/issues/956)

## Related

- [Add native Rattle workspace workflow (snek build, snek run, snek test --native)](/quest/m24/native-rattle-workspace-workflow.md) - settles the `snek build` / `--from-mir` CLI wrapped by `buildRattlePackage` (logical prerequisite in `m24`)

- [Gate mir.map behind --map and add offline Nix mir2rs emit helper](/quest/m23/mir2rs-offline-nix-emit-and-map-flag.md) - shares the fixed-output MIR-fetching primitive
- [Expose lightweight LLVM-free packages.snek-rs in flake.nix](/quest/m23/nix-lightweight-snek-rs-package.md) - sibling Nix packaging improvement
- [Verify stage-1 == stage-2 self-hosting bootstrap and retire Rust snek](/quest/m24/self-host-bootstrap-and-retire-rust-snek.md) - can dogfood `lib.buildRattlePackage` to replace `buildRustPackage` in `snek/package.nix`

## Hosts

- linux - verifies pure-Rattle and hosted `[foreign.hosted]` `buildRattlePackage` derivations and `just ci`
- macos - verifies Apple Silicon hosted `buildRattlePackage` derivation
- nix - runs hermetic offline Nix sandbox builds and cache-invalidation tests
- x86_64
- aarch64
