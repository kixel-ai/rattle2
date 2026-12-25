# [M] Package snek as a standalone multi-repo toolchain

## Goal

`snek` runs in any external repository (`moq-dev/kodecs`, `moq-dev/moq`, or `rattle2`) without copying scripts from `rattle2/rattle/`, shipped both as `packages.${system}.snek` in [`flake.nix`](/flake.nix) (with `rattle-root` wired on x86-64 Linux) and as prebuilt GitHub Release binaries for `x86_64-linux`, `aarch64-linux`, `aarch64-darwin`, and `x86_64-windows`.

Non-goals: publishing `snek` or `mir2rs` to `crates.io`, or changing `rattle2`'s proof semantics.

## Plan

Decided 2026-12-25: ✅ move graduated `.rt` + `proofs/` into their owning repositories (`kodecs`, `moq`) with `snek` pinned as an external toolchain, distributed via Nix flake plus prebuilt GitHub Release binaries for non-Nix CI (`windows-latest`, `macos-latest`) (rejected: keeping `.rt` + `proofs/` in `rattle2` and publishing generated packages; consuming `rattle2` as a git submodule).

- **Decouple `snek` from `rattle2`'s repo layout ([`snek/src/repo.rs`](/snek/src/repo.rs)):**
  - Stop reading `PRINTING` (`print.sh`, `interpret.sh`, `steps.py`, `mirtext`, `interpret`), `rattle/sandbox.sh`, `rattle/toolchain.sh`, and the shared call-recording harness [`rattle/record`](/rattle/record) from `<repo>/rattle/`. Bundle the proof/print/runner assets (including `step.sh` and `record` as a built-in toolchain crate) inside `snek` (embedded or alongside the binary in a `share/` directory) and follow the canonical sealed-spec cache-key rule in [direct `bwrap`](/quest/m9/snek-direct-bwrap.md) (hashing bundled proof/print scripts, `step.sh`, `root`, bind-mounted `ld.so.cache` bytes, and canonical mounts/env — never host-side `sandbox.sh` bootstrap code) so proofs invalidate only when sandbox-visible inputs change and external repositories (`kodecs`, `moq`) never duplicate `record` or depend back on `rattle2` for call recording.
  - Replace the `"is in no checkout of rattle2"` root discovery check with generic `snek.toml` root discovery (defaulting to `rattle/` or an optional `crates_dir` key in root `snek.toml`; TOML parsing stays in the untrusted Rust shell per [Trim m12 native Rattle TCB](/quest/m12/snek-kernel-trim.md) — if this lands before `snek-kernel-trim.md` retires `snek_manifest`, accept `crates_dir` in `snek_manifest` so `parity/tests/manifest` stays green).
  - Move `rattle/toolchain.sh` into a `snek toolchain` subcommand so downstream repos need zero shell scripts to fetch and verify the pinned Rattle compiler and stdlib bundle.
- **Nix flake package ([`flake.nix`](/flake.nix)):**
  - Export `packages.${system}.snek` wrapping the `snek` binary with its bundled `mirtext`/`interpret`/sandbox assets and, on `x86_64-linux`, pointing `SNEK_RATTLE_ROOT` (or equivalent) at `packages.x86_64-linux.rattle-root` and `bubblewrap` so downstream repos inherit the exact FHS sandbox automatically.
  - Switch `rattle2`'s own [`rattle/snek.sh`](/rattle/snek.sh) / tests cleanly so `rattle2` dogfoods the same bundled path.
- **Prebuilt cross-platform release binaries:**
  - Add a release build workflow/script producing versioned `snek` archives for `x86_64-linux`, `aarch64-linux`, `aarch64-darwin`, and `x86_64-windows` (mirroring `quest`'s prebuilt release pattern used by `moq`'s `platform.yml` and `kodecs`'s `nightly.yml` on non-Nix runners). Windows/macOS/ARM64 binaries ship `fetch`, `rs`, `js`, `ffi`, `drift`, and `status` (refusing `prove`/`check` loudly with a clear x86-64 Linux error).
- **Verification:**
  - Add an integration test that creates a throwaway external repository outside `rattle2` containing only a minimal `snek.toml` and one `.rt` crate (zero copied scripts), proves it on x86-64 Linux via the standalone `snek` binary, emits Rust, and checks that editing a bundled proof/print asset (`step.sh` or `print.sh`) changes the proof key.

## Related

- [Graduate kodecs-h265 and rbsp from rattle2 as native Rattle](https://github.com/moq-dev/kodecs/issues/539) - first downstream consumer of standalone `snek`
- [Graduate moq_auth from rattle2 as native Rattle](https://github.com/moq-dev/moq/issues/13783) - second downstream consumer of standalone `snek`

## Hosts

- linux - end-to-end proof smoke test requires x86-64 Linux
- x86_64
