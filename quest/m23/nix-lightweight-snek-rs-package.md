# [XS] Expose lightweight LLVM-free packages.snek-rs in flake.nix

## Goal

Expose `packages.${system}.snek-rs` in [`flake.nix`](/flake.nix) built with `--no-default-features --features rs` (leveraging the existing feature split in [`snek/Cargo.toml:15-18`](/snek/Cargo.toml#L15-L18)) and zero `llvmPackages_23` / `binaryen` build or runtime dependencies — retaining `curl`, `git`, and `gnutar` on `PATH` for `snek fetch` and `snek rs verify-package` — so downstream Rust/Miri/TSan CI shells (`kixel-ai/klaw`, `moq-dev/moq`, `moq-dev/kodecs`) stop pulling multi-hundred-megabyte LLVM 23 closures when they only run `snek rs emit` / `materialize` / `verify-package`.

Non-goals: publishing to `https://nix.kixel.quest` (tracked in [`nix-publish-binary-cache.md`](/quest/m23/nix-publish-binary-cache.md) once CI cache write secrets are provisioned), modifying `packages.${system}.snek`, or delaying `m22`'s off-Nix `snek-v0.4.0` release.

## Plan

Verified baseline on `main`:
- [`snek/Cargo.toml:15-18`](/snek/Cargo.toml#L15-L18) already isolates `rs = ["dep:mir2rs"]` from `llvm = ["dep:mir2llvm"]`, `ffi`, and `release`.
- [`snek/package.nix:79-112`](/snek/package.nix#L79-L112) unconditionally builds default features and wraps `$out/bin/snek` with `llvmPackages_23.{clang,llvm,lld,clang-unwrapped}` and `binaryen`, and [`flake.nix:42-60`](/flake.nix#L42-L60) exposes only the full `snek` package.

Implementation steps:

1. **Parameterize `snek/package.nix` and expose `packages.${system}.snek-rs` in `flake.nix`:**
   - Parameterize [`snek/package.nix`](/snek/package.nix) (e.g. `withLlvm ? true`) so the `snek-rs` variant passes `--no-default-features --features rs` in `cargoBuildFlags`, omits `llvmPackages_23` and `binaryen` completely from `postInstall` / `wrapProgram` (and drops `MIR2LLVM_CLANG`), while keeping `curl`, `git`, and `gnutar` on `PATH` so `snek fetch` and `snek rs verify-package` work out of the box.
   - Fix any `cfg(feature = "llvm")` compilation leaks uncovered by `cargo build -p snek --no-default-features --features rs` and ensure invoking LLVM-backed subcommands on `snek-rs` fails closed with a clear message.
   - Export `snek-rs` under `packages` in [`flake.nix:47-55`](/flake.nix#L47-L55) (keeping `packages.snek` and `packages.default` unchanged).
2. **Verification (proven vs tested):**
   - **Proven (64-bit Rattle MIR) / SMT-validated (`mir2llvm-tv`):** unchanged.
   - **Tested only:**
     - Assert via `nix path-info -r .#snek-rs` that zero `llvm`, `clang`, `lld`, or `binaryen` store paths appear in the runtime closure (negative control: `nix path-info -r .#snek` DOES contain them).
     - Run offline smoke checks using the built `snek-rs` binary for `snek rs emit`, `snek rs materialize`, and `snek rs verify-package` (confirming `git`/`tar` work on a minimal `PATH`), plus `just fix` and `nix develop --command quest gate just ci`.

## Related

- [Publish snek binary to nix.kixel.quest and offer a lightweight snek-rs package without LLVM 23](https://github.com/kixel-ai/snek/issues/996) - closed by [`nix-publish-binary-cache.md`](/quest/m23/nix-publish-binary-cache.md)
- [Publish snek and snek-rs Nix packages to nix.kixel.quest on main](/quest/m23/nix-publish-binary-cache.md) - publishes `snek` and `snek-rs` to the Nix binary cache
- [Verify stage-1 == stage-2 self-hosting bootstrap and retire Rust snek](/quest/m24/self-host-bootstrap-and-retire-rust-snek.md) - once `snek/package.nix` switches to self-hosted `rattle/snek_bin`, `snek-rs` becomes the unwrapped binary without LLVM/Binaryen

## Hosts

- linux - builds `.#snek-rs`, checks `nix path-info -r` closure, runs smoke tests and `just ci`
- macos - verifies Apple Silicon `.#snek-rs` closure and smoke tests
- nix - verifies `nix build .#snek-rs` and closure assertions
- x86_64
- aarch64
