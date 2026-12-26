# [S] Split minimal rattle-root proof sandbox and speed up mir2llvm check gate

## Goal

Insulate the 22 GB `~/.cache/snek` proof cache from unrelated `nixpkgs` updates to bootstrap-only tools (`curl`, `git`, `cacert`, `rustup`, `zip`/`unzip`/`xz`), cut `mir2llvm check gate` wall time ~2× (from 63.3 s to ~25–35 s) by reusing compiled `runtime.o` objects and raising its 8-lane cap, and make `.githooks/pre-push` diff-scoped so doc-only and narrow-area pushes skip untouched gate tasks.

Non-goals: deduplicating `flake.nix` `.follows` inputs (owned by [`manifest-and-flake-trims`](/quest/m9/dep-trim/manifest-and-flake-trims.md)), changing `just ci`'s default `--all` behavior for explicit full sweeps, or weakening sandbox isolation.

## Plan

Decided 2026-12-25:
- ✅ Split `packages.rattle-root` (minimal proof-runtime FHS env) from `packages.rattle-bootstrap-root` (adds bootstrap-only tools for `rattle/toolchain.sh --build`), accepting one clean proof-cache key roll when this lands to permanently prevent `curl`/`git`/`cacert`/`rustup` updates from busting `~/.cache/snek` (rejected: keeping bootstrap tools inside `rattle-root`).
- ✅ Switch [`.githooks/pre-push`](/.githooks/pre-push) to diff-scoped `quest test --tier gate` (diffing against `origin/main`, where any `quest.toml`/`flake.*` edit still triggers every gate task) while keeping `just ci` on `--all` for explicit full-tree sweeps (rejected: removing `--all` from `just ci` globally, which could surprise callers expecting every gate task to run).

Implementation:

- **Split `packages.rattle-root` from `packages.rattle-bootstrap-root` ([`flake.nix`](/flake.nix), [`rattle/sandbox.sh`](/rattle/sandbox.sh)):**
  - Keep `packages.rattle-root` to the minimal tools Rattle proofs and steps actually execute inside the offline sandbox (`bash`, `coreutils`, `diffutils`, `findutils`, `gawk`, `gcc`, `gnugrep`, `gnused`, `gnutar`, `gzip`, `python3`, `stdenv.cc.cc.lib`, `util-linux`, `which`, `zlib`) — audit `rattle/steps.py`, `rattle/print.sh`, `rattle/interpret.sh`, and `rattle/toolchain.sh` to confirm no proof step invokes `curl`/`git`/`rustup`/`patch`/`file`/`zip`/`unzip`/`xz`/`cacert`.
  - Define `packages.rattle-bootstrap-root` adding `cacert`, `curl`, `git`, `patch`, `file`, `rustup`, `unzip`, `xz`, `zip`, and select it in [`rattle/sandbox.sh`](/rattle/sandbox.sh) only when `--build` is passed (for `rattle/toolchain.sh --build`).
  - Confirm `snek/src/sandbox.rs` still binds the minimal `rattle-root` (and drops `/etc/ssl` bind if unused by offline proof steps, or keeps `cacert` only if any step needs it — verify cleanly with `just test-prove` and `just prove --check`).
- **Cache `runtime.o` and raise lane parallelism in `mir2llvm check gate` ([`mir2llvm/tests/kit/tools.rs`](/mir2llvm/tests/kit/tools.rs), [`mir2llvm/tests/check.rs`](/mir2llvm/tests/check.rs)):**
  - In `mir2llvm/tests/check.rs` and `mir2llvm/tests/kit/tools.rs`, compile `runtime.c` once per `(Target, is_sanitized)` into a shared folder under `.tmp/mir2llvm/runtime/` (synchronised by a `Mutex`/once map) instead of recompiling `runtime.c` ~20+ times inside every variant directory.
  - Raise `run_all`'s concurrency cap at [`mir2llvm/tests/check.rs`](/mir2llvm/tests/check.rs) (currently `(cpus / 4).clamp(2, 8)`, using only 8 of 64 threads on `azure-x64`) to `(cpus / 2).clamp(2, 24)` (respecting `quest gate` admission).
- **Make `.githooks/pre-push` diff-scoped ([`.githooks/pre-push`](/.githooks/pre-push)):**
  - Replace `exec nix develop --command just ci` with `exec nix develop --command env MBX_LEARNED_INCREMENTAL=false quest test --tier gate` (and non-nix fallback), so pushes touching only docs/`quest/` or a single subsystem run only the affected gate tasks while `just ci` remains full `--all`.
- **Verification (tested, not proven):**
  - Run `just test-prove` and `just prove --check` on x86-64 Linux to verify every proof, test, and interpreter step passes inside the minimal `rattle-root` sandbox without missing tools.
  - Verify `nix build --no-link .#rattle-bootstrap-root` evaluates and builds cleanly.
  - Benchmark `mir2llvm` `check gate` via `quest gate` before and after, and run `just ci`.

## Hosts

- linux - verifies minimal `rattle-root` sandbox with Rattle proofs and `mir2llvm` LLVM gate on x86-64 Linux
- x86_64

## Related

- [Trim Cargo features, Nix flake inputs, snek rustix, and workspace dep pins](/quest/m9/dep-trim/manifest-and-flake-trims.md) - deduplicates `flake.lock` inputs separately
