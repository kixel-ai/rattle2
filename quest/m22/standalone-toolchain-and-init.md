# [S] Standalone snek toolchain and snek init project scaffolding

## Goal

Let someone who just installed `snek` verify their host, fetch the pinned Rattle toolchain outside any checkout, and scaffold a minimal working Rattle project in one command (`snek init`) that proves and emits Rust immediately without cloning `kixel-ai/snek` or hand-writing manifests.

Non-goals: auto-fetching LLVM 23 / Binaryen 133 (handled in [`auto-managed-llvm-and-binaryen-bundles.md`](/quest/m22/auto-managed-llvm-and-binaryen-bundles.md)), switching root `snek.toml`'s `mir-url` away from `mir.moq.dev` before `snek.kixel.me/mir` is live (handled in [`publish-tools-bundles-and-mir-cutover.md`](/quest/m22/publish-tools-bundles-and-mir-cutover.md)), or changing any Rattle proof rules.

## Plan

- **Standalone `snek toolchain` and inherited-pin URL resolution:**
  - Update [`snek/src/cmd/host.rs`](/snek/src/cmd/host.rs) (`toolchain()`) so when invoked outside a repository containing a root `snek.toml`, it falls back to the embedded `snek.toml` bundled by [`snek/build.rs`](/snek/build.rs) instead of failing in `Repo::find()`. When invoked inside a repository with a root `snek.toml`, keep honoring that repo's `snek.toml` (including explicit `[rattle]` and `mir-url` declarations).
  - Fix pin-source URL coupling in [`snek/src/repo.rs`](/snek/src/repo.rs) (`Repo::settings` / `Repo::pins`): when a repository omits `[rattle]` and inherits `snek`'s bundled `[rattle]` pin, fetch `stdlib-<sha>.tar.zst` from `snek`'s bundled `mir-url` (unless `[rattle].url` overrides it), NOT from the repository's own `mir-url`. Keep using the repository's own `mir-url` for its `.rpkg.zst`/`.lines.zst` MIR packages and for explicitly declared `[rattle]` pins, so downstream repositories keeping `mir-url = "https://mir.moq.dev"` never 404 on future Rattle pin bumps stored in `snek-mir`.
  - Add clear up-front prerequisite checks and actionable diagnostics in `snek toolchain`:
    - Verify `curl` and `git` are on `PATH` before downloading/cloning, naming what is missing.
    - On `x86_64-linux` (when `SNEK_RUNNER` is not set to `rust` or an explicit path), verify a C compiler (`cc`) is on `PATH` before bootstrapping `rattle/snek_runner`, naming `cc` (e.g. install `gcc`/`clang` or `build-essential`) rather than letting `image.sh` fail late with a raw subshell error.
    - On macOS, if `xcrun --show-sdk-path` fails, print a clear note that `xcode-select --install` is required before hosted executable builds (`snek prove --executable`/`--tests`).
- **`snek init` subcommand:**
  - Add `Task::Init` in [`snek/src/main.rs`](/snek/src/main.rs) (`snek init [DIR] [--name CRATE] [--repository OWNER/NAME] [--mir-url URL]`), refusing to overwrite existing non-empty project files (`snek.toml`, `rattle/<name>/`) unless empty.
  - Validate `--name` (defaulting to the sanitized directory name, or `hello` if none is valid) as a legal Rattle crate identifier (`[a-z][a-z0-9_]*`, refusing reserved names like `core`, `std`, `alloc`, `arena`, `record`).
  - Initialize Git when needed: check `git rev-parse --is-inside-work-tree` in the target directory (with inherited `GIT_*` env vars cleared, matching [`snek/src/toolchain.rs`](/snek/src/toolchain.rs)); if not inside a Git work tree, run `git init -q` in the scaffolded root so [`Repo::listed_in`](/snek/src/repo.rs) (`git ls-files`) works immediately on the first `snek prove`.
  - Resolve `repository` for the root `snek.toml` so [`Repo::above`](/snek/src/repo.rs) recognizes the repository immediately: use `--repository OWNER/NAME` if given, else parse `owner/name` from `git remote get-url origin` when inside an existing repo with an `origin` remote, else fall back to `local/<name>` (validated with `snek::manifest` `check_word`).
  - Write:
    - Root `snek.toml` with `repository`, `mir-url` copied from the bundled default `snek.toml` (so cutting over to `https://snek.kixel.me/mir` later updates `snek init` automatically with zero hardcoded URL duplication), and `crates-dir = "rattle"`.
    - `.gitignore` ignoring `.tmp/` (appending `.tmp/` only if absent when `.gitignore` already exists).
    - `.gitattributes` with `rattle/** -text` (preventing Windows CRLF hash mismatches).
    - `rattle/<name>/snek.toml` (`deps = ["record"]`, `[rs]` with one `#[total]` export and recorded `calls` script), `rattle/<name>/src/main.rt` (minimal `#[total]` function with a real `ensures` contract plus `recorded()` / `main()`), and `rattle/<name>/proofs/Lib.antt` importing `default_tactic`.
  - Print a short plain-English next-steps block (`snek toolchain`, `snek check <name>`, `snek prove --write <name>`, `snek rs emit <name>`, `snek ffi <name> --lang python`).
- **Verification (tested only; Rattle proves the generated starter crate's 64-bit MIR):**
  - Add unit tests in `snek` for `snek init` validation, `repository` derivation, `git init` behavior inside vs outside an existing Git checkout, idempotent refusal on existing files, bundled-pin fallback for `snek toolchain`, and inherited vs declared `[rattle]` `mir-url` resolution.
  - Extend [`snek/tests/standalone.sh`](/snek/tests/standalone.sh) to run `snek toolchain` in an empty non-repo directory, then run `snek init demo` in a fresh **non-Git** temp directory followed directly by `snek check demo`, `snek prove --write demo`, and `snek rs emit demo` on proving hosts (`x86_64-linux`, `aarch64-linux`, `aarch64-darwin`), and verify `snek init` + `snek status` works cleanly on non-proving hosts too.

## Related

- [Auto-managed LLVM 23 and Binaryen 133 bundles](/quest/m22/auto-managed-llvm-and-binaryen-bundles.md) - adds `snek toolchain --llvm` on top of standalone `snek toolchain`
- [Publish LLVM/Binaryen tool bundles and cut over `mir-url` to `snek.kixel.me/mir`](/quest/m22/publish-tools-bundles-and-mir-cutover.md) - flips the bundled default `mir-url` inherited by `snek init` and standalone `snek toolchain`
