# [M] Add snek fmt wrapping Rattle's tools/format and antt fmt

## Goal

Add `snek fmt [--check] [PATH...]` to format `.rt` files using Rattle's `tools/format` (`rattle_format`) and `.antt` files using `antt fmt`, bundling both static binaries in the `stdlib` tarball while keeping formatting opt-in / changed-files-only (and skipping generated `snek ffi` glue files) so frozen shadow ports and generated crates are never churned.

Non-goals: bulk-reformatting the ~300 frozen shadow `.rt`/`.antt` crates in `rattle/`, adding `snek fmt` as a blocking gate across untouched legacy crates, re-proving `tools/format` inside `snek`, or rewriting `tools/format`'s layout rules.

## Plan

Decided 2026-12-28 (maintainer, `/quest-plan`, refined in PR `#660` round-1 review):
- ✅ Bundle static `rattle_format` and `antt` binaries inside the `stdlib` tarball and expose opt-in / changed-files-only `snek fmt [--check] [PATH...]` (rejected: building `rattle_format` on demand on every repo and skipping `antt fmt`; bulk-reformatting frozen shadow crates).

1. **Bundle static `rattle_format` and `antt` binaries in `stdlib`:**
   - Build `antt` as a **static** executable on both `x86_64-linux` (`x86_64-unknown-linux-musl`) and `aarch64-linux` (`aarch64-unknown-linux-musl`) in [`rattle/stdlib.sh`](/rattle/stdlib.sh) — rather than reusing the existing dynamically linked `cargo build --release` binary — verify it with `rattle/static.sh`, and bundle it as `stdlib/antt` (recording its license notice if needed). Include native `antt` and `rattle_format` in the ARM64 macOS bundle as well.
   - Compile `rattle_format` (`tools/format/cli/src/main.rt`, depending only on `compiler/{base,base/walk,syntax}` + `library/std`) alongside `mirtext`/`interpret`/`lines` in [`rattle/steps.py`](/rattle/steps.py), [`rattle/hosted/compiler.py`](/rattle/hosted/compiler.py) (invoked by [`rattle/packages.sh`](/rattle/packages.sh)), and [`rattle/bootstrap-arm64-tools.sh`](/rattle/bootstrap-arm64-tools.sh) (verified static via `rattle/static.sh`), bundling it as `stdlib/rattle_format`.
   - Rebuild and upload the `x86_64-linux`, `aarch64-linux`, and `aarch64-darwin` `stdlib` tarballs and update [`snek.toml`](/snek.toml), which changes no `sources.sha256`. Note: `rattle_format` handles `#![...]` inner attributes and refuses BOMs, Unix shebang `#!` lines, or files where its token/AST equivalence check returns `WouldChangeProgram`.

2. **Implement `snek fmt [--check] [PATH...]` in [`snek/src/`](/snek/src):**
   - Accept files, crate names, or directories (defaulting to changed `.rt`/`.antt` files in git when no path is given, so callers and downstream repos like `moq`, `kodecs`, and `klaw` can run `snek fmt --check` on touched files).
   - **Skip generated and Rust-shared files in both `snek fmt` and `snek fmt --check`:**
     - Skip files starting with the `snek ffi` generated header (`Written by \`snek ffi\`. Do not edit.`, e.g. `rattle/slab_c/src/functions.rt`) and crates marked `[generated]` in `snek.toml`, so formatting never breaks `snek ffi` equality tests or dirties committed MIR hashes.
     - Skip the three Rust-shared `.rt` files kept under `rustfmt` in [`nix/fmt.nix`](/nix/fmt.nix), and let `rattle_format` honor `#[rattlefmt::skip]`.
   - Dispatch `.rt` files to `stdlib/rattle_format`: for `--check`, format into a temporary copy and diff against the source (exiting non-zero with a concise unified diff on mismatch), surfacing `rattle_format`'s explicit refusals loudly.
   - Dispatch `.antt` files to `stdlib/antt fmt [--check]`: verify upfront how `antt fmt` resolves operator fixities on crate `specs/*.antt` and `proofs/*.antt` files (mounting `stdlib/logic` or checking standalone fixity lookup); fail loudly rather than silently misformatting if fixity resolution fails on a file.

3. **Tests & docs:**
   - Add integration tests in `snek` covering `.rt` formatting, `.rt` `--check` pass/fail, `.rt` `WouldChangeProgram`/syntax refusal, `.antt` formatting and `--check`, idempotency (formatting twice is a no-op), skipping generated `snek ffi` files in both modes, and running on permanent crates (`rattle/snek_key`, `rattle/sha256`, `rattle/mir2llvm_wide`).
   - Document `snek fmt` in [`docs/proving.md`](/docs/proving.md) and [`docs/development.md`](/docs/development.md), keeping [`just/format.sh`](/just/format.sh) free of legacy shadow-port churn (optionally adding a `just fmt-rattle` helper recipe).
   - **Proven vs tested:** the bundled `rattle_format` binary is compiled `--unproved` (via `make_on_compiler` on x86-64 and `mir2llvm` on ARM64) and is **unproved and tested only** in `snek` (upstream `kixel-ai/rattle` maintains `tools/format/specs/Formatting.antt`, which `snek`'s `--unproved` build does not re-check). `snek fmt` CLI orchestration, `--check` diffing, `antt fmt`, static bundling, and skip rules are **tested only**.

## Related

- [Wire antt/lib/solver into snek stdlib bundle after kixel-ai/rattle#89](/quest/m19/wire-antt-solver-in-stdlib.md) - coordinate `stdlib` tarball rebuilds if landing concurrently

## Hosts

- linux
- macos - builds/uploads native `aarch64-darwin` `stdlib` bundle with `rattle_format` and `antt`
- x86_64 - builds/uploads static x86-64 `stdlib` bundle with `rattle_format` and `antt`
- aarch64 - builds/uploads static ARM64 `stdlib` bundle via musl + `mir2llvm` and runs `just ci`
