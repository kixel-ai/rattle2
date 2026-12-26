# [M] Enable native aarch64-linux proving, mir --upload, and sandboxing in snek and Nix

## Goal

Promote `aarch64-linux` (`azure-arm`) to a full peer proving host alongside `x86_64-linux` across `snek`, `snek.toml`, `flake.nix`, and `quest.toml`: `just toolchain`, `just check`, `just prove`, `just mir --upload`, `just lines`, and `just ci` all prove natively on `aarch64-linux` and produce identical committed `rpkg.sha256` / `sources.sha256` hashes to `x86_64-linux`.

Non-goals: executing native x86-64 ELFs (`native_relay`, `native_ffi`, `asm fn`) on ARM64 (those stay gated to `x86_64-linux`), or macOS proving.

## Plan

Decided 2026-12-26 (maintainer): ✅ commit `rattle.commit` plus the sorted `(arch, compiler_sha256, stdlib_sha256)` entries from `snek.toml` into `sources.sha256` (preserving exact binary attestation for every pinned architecture while producing byte-identical `sources.sha256` on both `x86_64-linux` and `aarch64-linux`; rejected: omitting compiler binary hashes from `sources.sha256`; rejected: keeping separate per-architecture `sources.sha256` files).

- **Multi-arch `[rattle]` pins in [`snek.toml`](/snek.toml) and [`snek/src/manifest.rs`](/snek/src/manifest.rs):**
  - Point `SOURCE` in [`snek/src/toolchain.rs`](/snek/src/toolchain.rs) at `https://github.com/kixel-ai/rattle`, add per-arch `compiler` + `stdlib` SHA-256 entries for `x86_64-linux` and `aarch64-linux` in `snek.toml`, and upload both `stdlib` bundles to `https://mir.moq.dev`.
  - **Cross-arch `sources.sha256` attestation ([`snek/src/repo.rs`](/snek/src/repo.rs#L705-L707)):** replace the single-host `rattle.compiler` / `rattle.stdlib.sha256` lines in `sources.sha256` with `rattle.commit` plus the sorted `(arch, compiler_sha256, stdlib_sha256)` entries from `snek.toml` so `just mir --upload` on `azure-arm` and `azure-x64` produce **byte-identical** `mir/sources.sha256` and `mir/rpkg.sha256`, while `snek toolchain` and the local proof ledger/cache verify and key on the running host's exact `compiler` + `stdlib` SHA-256.
- **`snek` sandbox & Nix packaging on `aarch64-linux`:**
  - In [`flake.nix`](/flake.nix), pass `rattle-root` to `snek` on both `x86_64-linux` and `aarch64-linux` (not `x86_64-linux` only).
  - In [`snek/src/sandbox.rs`](/snek/src/sandbox.rs), detect the host dynamic loader (`ld-linux-x86-64.so.2` vs `ld-linux-aarch64.so.1`, and `lib` vs `lib64` symlinks) matching [`rattle/sandbox.sh`](/rattle/sandbox.sh) from [`/quest/m19/arm64-rattle-build-and-parity`](/quest/m19/arm64-rattle-build-and-parity.md).
  - In [`snek/src/main.rs`](/snek/src/main.rs#L1195), update `can_prove()` from `x86_64` Linux only to `x86_64` or `aarch64` Linux.
- **Native-x86 execution spikes & `snek_runner`:**
  - Keep `native_relay`, `native_ffi`, and `asm fn` execution steps gated to `x86_64-linux` (their MIR proofs still run on `aarch64-linux`; only running the emitted x86-64 ELF requires `x86_64-linux`).
  - Decided 2026-12-26: ✅ keep Rust `snek` deciding on `aarch64-linux` in this quest (leaving `snek_runner` x86-64-only until a separate follow-up after [`/quest/m12/snek-native-rattle`](/quest/m12/snek-native-rattle.md) lands; rejected: coupling an ARM64 `mir2llvm`-built `snek_runner` into the multi-arch proving cutover).
- **Verification (proven vs tested):**
  - **Proven:** 64-bit MIR of every proved crate (verified by AnTT inside the sandbox).
  - **Tested only:** run full `just ci` on BOTH `azure-arm` and `azure-x64`, verify `snek prove --check` passes identically on both hosts against the same committed `mir/sources.sha256` / `mir/rpkg.sha256`, and test `snek/tests/standalone.sh` on `aarch64-linux`.

## Required

- [/quest/m19/arm64-rattle-build-and-parity](/quest/m19/arm64-rattle-build-and-parity.md)

## Related

- [Let the native runner decide by default](/quest/m12/snek-native-rattle.md) - benefits from `aarch64-linux` `snek_runner` and faster ARM64 proving
- [`kixel-ai/dotfiles#1750`](https://github.com/kixel-ai/dotfiles/issues/1750) - follow-up to place `kixel-ai/rattle2` primarily on `azure-arm` in `fleet.toml` and `HOSTS.md` once this lands

## Hosts

- linux
- aarch64 - validates native ARM64 proving, sandboxing, `standalone.sh`, and `just ci`
- x86_64 - validates cross-arch `sources.sha256` / `rpkg.sha256` parity and `just ci`
