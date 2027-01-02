# [S] Port snek-manifest and build proven snek_cli parser in native Rattle

## Goal

Port [`snek-manifest`](/snek-manifest/src/lib.rs) (1,296 prod LOC) into a proven, zero-syscall native-Rattle crate `rattle/snek_manifest` (sharing one source of truth for `snek.toml` parsing, validation, and settings digests across all `m24` compiler/CLI crates), and implement a compact, proven native-Rattle CLI argument parser crate `rattle/snek_cli` replacing `clap` (supporting subcommands, typed flags, `--json`, env fallbacks, conflict/requires groups, and deterministic `--help` output).

Non-goals: modifying or deleting Rust `snek-manifest` yet (kept until Wave 5 cutover), or changing any `snek.toml` schema key or CLI flag semantics.

## Plan

Verified baseline on `main`:
- [`snek-manifest`](/snek-manifest/src) is 3 prod files (1,296 LOC) + 2 test files (330 LOC), depending only on `serde`, `toml`, and `sha2`.
- [`rattle/sha256`](/rattle/sha256) already exists and proves in Rattle, and [`rattle/snek_toml`](/quest/m24/rattle-json-and-toml-crates.md) provides strict TOML 1.0 parsing with unknown-key refusal.

Implementation steps:

1. **Port `snek-manifest` → `rattle/snek_manifest`:**
   - Port every root and per-crate `snek.toml` schema type (`[rattle]`, `[rattle.hosts.*]`, `[tools.hosts.*]`, `[external.*]`, `[upstream.*]`, `[rs]`, `[c]`, `[js]`, `[foreign]`, `[foreign.hosted]`, `[release]`, kebab-case validation, unknown-key refusal, manifest-closure & settings-digest helpers including any consolidations landed by [`/quest/m12/consolidate-snek-core-plumbing.md`](/quest/m12/consolidate-snek-core-plumbing.md)).
   - Add `specs/Allows.antt` banning all syscalls and panics.
2. **Build `rattle/snek_cli`:**
   - Implement declarative flag/subcommand/positional parsing (`--flag`, `-f`, `--opt=val`, `--opt val`, repeatable flags, comma-delimited lists, `--` pass-through, `env` fallback, mutually exclusive groups, `requires` constraints, and formatted usage/help text) with zero panics and zero syscalls.
   - Add `specs/Allows.antt` banning all syscalls and panics.
3. **Differential verification (proven vs tested):**
   - **Proven (64-bit Rattle MIR):** `rattle/snek_manifest` and `rattle/snek_cli` prove panic-free, memory-safe, and syscall-free via `just mir --upload snek_manifest snek_cli`.
   - **Tested only:**
     - Differential test parsing root [`snek.toml`](/snek.toml) and all 266 in-repo `rattle/*/snek.toml` files plus every negative-control invalid-manifest fixture in `snek-manifest` and `snek/src/manifest/test.rs`, asserting identical parsed structures, settings digests, and error refusals against Rust `snek-manifest`.
     - Unit tests for `rattle/snek_cli` covering every flag/group/conflict/error pattern used by [`snek/src/main.rs`](/snek/src/main.rs).
     - Run `just fix`, `just docs`, and `nix develop --command quest gate just ci`.

## Required

- [Implement proven native-Rattle snek_json and snek_toml crates](/quest/m24/rattle-json-and-toml-crates.md) - provides strict TOML 1.0 parsing for `rattle/snek_manifest`

## Related

- [Consolidate duplicated core snek/src and mir2rs plumbing](/quest/m12/consolidate-snek-core-plumbing.md) - folds shared manifest-closure helpers into `snek-manifest`
- [Port rattle-lower to proven native Rattle](/quest/m24/rattle-lower.md) - consumes `rattle/snek_manifest`
- [Build native-Rattle snek CLI core (proving, store, toolchain, sandbox)](/quest/m24/rattle-snek-cli-proving-and-store.md) - consumes `rattle/snek_manifest` and `rattle/snek_cli`

## Hosts

- linux - proves `rattle/snek_manifest` and `rattle/snek_cli`, runs differential checks, and runs `just ci`
- x86_64
- aarch64
