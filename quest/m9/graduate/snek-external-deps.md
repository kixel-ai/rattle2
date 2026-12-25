# [M] Support pinned external Git Rattle dependencies in snek.toml

## Goal

A crate's `snek.toml` can depend on a Rattle crate in another repository pinned by Git URL, full 40-character commit SHA, and subpath (such as `rbsp` in `moq-dev/kodecs` or `kixel_net` in `moq-dev/moq`), fetched into `~/.cache/snek/git/`, hashed into `sources.sha256` and `snek`'s proof cache key, and mounted read-only into Rattle's sandbox so shared Rattle libraries live in one owning repository with zero duplicate `.rt` files.

Non-goals: floating branch/tag refs, semver resolution, or a Rattle package registry.

## Plan

- **Manifest schema (Rust [`snek`](/snek/src/manifest.rs)):**
  - Add optional `[external.<name>]` entries to root `snek.toml` with required keys `git` (HTTPS URL), `rev` (exact 40-char hex commit SHA), and `path` (relative crate path in that repo, e.g. `rattle/rbsp`), resolving both local `deps` within that pinned repo checkout and transitive pinned `[external.*]` chains declared by that repo's root `snek.toml` (with cycle detection; `record` is provided directly by `snek` in [standalone `snek`](/quest/m9/graduate/snek-standalone.md) rather than via external Git cycles).
  - TOML parsing and external-dep resolution stay in the untrusted Rust shell (no `snek_manifest` proofs needed once [Trim m12 native Rattle TCB](/quest/m12/snek-kernel-trim.md) retires `snek_manifest`; if this lands first, allow `[external.*]` in `snek_manifest` so `parity/tests/manifest` stays green); the verified 6-crate kernel hashes the mounted external crate files on disk directly.
  - Refuse floating refs (branches, tags, short SHAs), path traversal (`..`), missing external crates, or local-vs-external name collisions loudly.
- **Fetching, caching, and provenance:**
  - Shallow-fetch each pinned `(git, rev)` once into `~/.cache/snek/git/<rev>/` as an immutable read-only tree (atomic move into place, verified via `git rev-parse HEAD == rev`).
  - Hash every file under the external crate's `src/`, `specs/`, `lemmas/`, and `proofs/` (plus its `snek.toml` and transitive deps) into `sources.sha256` and `snek`'s proof step keys, and mount it read-only into Rattle's sandbox identically to local crates.
  - Ensure `snek fetch` / `snek rs emit` on non-x86-64 hosts need only the committed `mir/rpkg.sha256` (never forcing a Git fetch just to translate already-proved MIR).
- **Verification:**
  - Add unit and integration tests using a local bare Git repo as the external dependency, proving a dependent crate on x86-64 Linux, and negative fixture tests verifying refusal of a mutated file inside a cached external checkout, a swapped `rev`, a missing `sources.sha256` entry, and a floating branch ref.

## Related

- [Retire kodecs_h265 and rbsp shadow ports after kodecs graduation](/quest/m9/graduate/retire-kodecs-h265.md) - repoints `kodecs_h264`, `av1_sequence`, `moq_mux_core`, `mux_size`, and `mux_sets` to `moq-dev/kodecs`'s `rbsp`
- [Retire moq_auth shadow port after moq graduation](/quest/m14/retire-moq-auth.md) - repoints remaining `rattle2` crates to `moq-dev/moq`'s `kio`, `paths`, and `kixel_net`

## Hosts

- linux - end-to-end sandboxed proof verification of external deps requires x86-64 Linux
- x86_64
