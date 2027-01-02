# [S] Declare, stage, and hash static include_bytes! asset inputs into proof sandboxes and sources.sha256

## Goal

Let crate `snek.toml` manifests explicitly declare static `include_bytes!` asset inputs (such as embedded text/binary assets and JS templates like `shared.mjs`), stage declared assets read-only into proof sandboxes alongside `PARTS` (`src`, `specs`, `lemmas`, `proofs`), and hash their exact contents into `mir/sources.sha256` — failing closed on undeclared reads, missing files, symlinks/path escapes outside the crate root, and keeping static source assets strictly separate from built sibling binary artifacts so cross-host `sources.sha256` hashes remain reproducible.

Non-goals: interposition `cdylib`s (`LD_PRELOAD`/`DYLD_INSERT_LIBRARIES` no-libc-malloc mode, Part 1 of [`#941`](https://github.com/kixel-ai/snek/issues/941), tracked separately in `m23`), `[[bin]]`/`[foreign]` pure-Rattle `crates.io` release materialization (Part 3 of [`#941`](https://github.com/kixel-ai/snek/issues/941), tracked separately in `m20` alongside `#945`), hashing non-reproducible host-built binary artifacts (`.so`/`.dylib`) directly into cross-host `sources.sha256`, or allowing arbitrary unhashed filesystem reads during Rattle compilation/proving.

## Plan

Verified baseline on `main`:
- [`snek-manifest/src/discovery.rs#L11`](/snek-manifest/src/discovery.rs#L11) defines `PARTS = ["src", "specs", "lemmas", "proofs"]`.
- [`snek/src/repo.rs#L521-L558`](/snek/src/repo.rs#L521-L558) and [`#L721`](/snek/src/repo.rs#L721) stage and hash only `.rt`/`.antt` files under `PARTS` into proof sandboxes and `mir/sources.sha256` (`SOURCES_FILE` at [`snek/src/repo.rs#L78`](/snek/src/repo.rs#L78)).
- Upstream [`kixel-ai/rattle#210`](https://github.com/kixel-ai/rattle/issues/210) (`include_bytes!`) is open.

Implementation steps once `Waiting` clears (bumping `[rattle].commit` and per-arch `stdlib` bundles if not already past the merged commit):

1. **Extend crate `snek.toml` manifest schema in [`snek-manifest`](/snek-manifest) and [`snek/src/manifest.rs`](/snek/src/manifest.rs):**
   - Add an explicit static-asset declaration list (e.g., `assets = [...]` with crate-relative POSIX paths; strict fail-closed unknown-key refusal).
   - Validate every declared asset path fail-closed before staging: reject absolute paths, `..` traversal, symlinks escaping the crate directory, directory paths, duplicate entries, or missing files.
   - Document explicitly that `assets` is strictly for deterministic checked-in static source inputs (never host-built `.so`/`.dylib`/`.dll` outputs, which would break cross-host `sources.sha256` reproducibility).

2. **Stage declared assets read-only and hash them into `mir/sources.sha256` ([`snek/src/repo.rs`](/snek/src/repo.rs) and sandbox staging):**
   - Stage declared asset files read-only at their exact crate-relative paths inside both local proof sandboxes and `[external.*]` verified Git trees (`snek/src/external.rs` blob-hash verification must cover declared assets too so external crates using `include_bytes!` prove offline with zero unverified reads).
   - Include declared asset relative paths and SHA-256 digests deterministically in `mir/sources.sha256` (sorted canonically alongside `PARTS` entries) so any byte edit to an embedded asset invalidates cached MIR and triggers re-proving via `nothing_is_stale` / `nothing_else_is_read`.
   - Ensure undeclared `include_bytes!` reads inside the sandbox fail closed because undeclared files are never staged into the sandbox.

3. **Verification (proven vs tested):**
   - **Proven (64-bit Rattle MIR):** a fixture crate using `include_bytes!` proves cleanly inside the staged sandbox with `snek prove` and matches Rattle's MIR interpreter on embedded byte contents.
   - **Tested only:**
     - Positive test: fixture crate declaring a static asset in `snek.toml` proves, hashes the asset into `mir/sources.sha256`, and rebuilds/invalidates automatically when one byte of the asset changes (including when consumed as a pinned `[external.*]` crate).
     - Negative controls: undeclared `include_bytes!` file fails closed in sandbox; `../` path escape, absolute path, symlink escape, and missing declared asset are all refused fail-closed before staging.
     - Pass `just fix` and `nix develop --command quest gate just ci`.

## Waiting

- kixel-ai/rattle: [`#210`](https://github.com/kixel-ai/rattle/issues/210) (`include_bytes!` compile-time static asset embedding) lands on `kixel-ai/rattle` `main`. Check `gh issue view 210 --repo kixel-ai/rattle --json state`.

## Related

- [Support interposition cdylibs (LD_PRELOAD/DYLD), include_bytes! asset staging, and binary/foreign crates.io publishing](https://github.com/kixel-ai/snek/issues/941) - kept in `Related` (not `Closes`) until Part 1 (opt-in `no-libc-malloc` interposition `cdylib`s in `m23`) and Part 3 (`[[bin]]`/`[foreign]` pure-Rattle release materialization in `m20` alongside `#945`) are tracked and landed
- [snek release: publish pure-Rattle (snek.toml-only) crates to crates.io via mir2rs without a checked-in Cargo workspace](https://github.com/kixel-ai/snek/issues/945) - tracks `#941` Part 3 (`[[bin]]`/`[foreign]` pure-Rattle release materialization in `m20`)
- [Port snek-semver and snek-ts to native Rattle](/quest/m24/rattle-snek-semver-and-ts.md) - consumer benefiting from embedding `shared.mjs` via `include_bytes!`

## Hosts

- linux
- x86_64
- aarch64
