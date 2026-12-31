# [M] Fix snek-release tag resume/peeling/MSRV/curl integrity and snek-semver ABI/reachability soundness

## Goal

Close verified Critical/High/Medium release-integrity and semver-soundness bugs in [`snek-release`](/snek-release), [`snek-semver`](/snek-semver), and [`snek/src/ffi_publish.rs`](/snek/src/ffi_publish.rs) (pure bug and soundness fixes permitted under `m20`'s consumer pull gate):

1. **Fix `snek-release` publish recovery, tag peeling, MSRV, curl/archive integrity, and nested-crate detection:**
   - **Broken `resume_indexed_tags` retry ([`snek-release/src/publish.rs`](/snek-release/src/publish.rs#L58-L73,L300-L345)):** `publish()` passes `allow_missing_tags = options.dry_run` (`false` on real runs) to `plan::with_options()`, so retrying after a failed tag push immediately aborts on the missing tag that `resume_indexed_tags()` just detected. Moreover, `resume_indexed_tags()` hashes raw gzipped `.crate` bytes (sensitive to generated-file `mtime`) instead of unpacking and verifying file contents/modes like `verified_archive()`.
   - **Unpeeled annotated tags ([`snek-release/src/publish.rs`](/snek-release/src/publish.rs#L497-L509)):** `remote_tag()` takes the first line of `git ls-remote`, which sorts `refs/tags/<tag>` (tag object SHA) ahead of `refs/tags/<tag>^{}` (peeled commit SHA), falsely rejecting valid annotated tags on `origin`.
   - **Dropped `rust-version` & `curl`/archive integrity ([`snek-release/src/publish.rs`](/snek-release/src/publish.rs#L627-L647,L730-L751,L1175-L1210), [`rattle.rs`](/snek-release/src/rattle.rs#L647-L671), [`snek/src/ffi_publish.rs`](/snek/src/ffi_publish.rs#L419-L443,L783-L795)):** include `"rust_version"` (`package["rust-version"]`) in `upload_archive()`'s crates.io metadata; in `publish.rs` (which currently passes `--proto =https,http` alongside `Authorization` headers), restrict production calls to `--proto =https` (using `--proto =http,https` only for explicit local loopback tests) and reject `\r`/`\n` in tokens/headers; in `rattle.rs`, add `--disable` and cap zstd decompression size in `unpack()`; reject duplicate archive paths in `ffi_publish::verify_artifact()` (`files.insert` currently allows two entries at one path); and add `--disable`/timeouts to `ffi_publish::registry_has_prior()`.
   - **Archive & detection bugs ([`snek-release/src/archive.rs`](/snek-release/src/archive.rs#L174-L184), [`detect.rs`](/snek-release/src/detect.rs#L762-L783)):** use `checked_add` on `UNPACKED_LIMIT`, bound `read_to_end` with `.take()`, reject bare-prefix `Regular` tar entries (`inner == ""`), and stop `has_rattle_source()` at nested `Cargo.toml` workspace members.
2. **Fix five `snek-semver` soundness & classification bugs ([`snek-semver/src/lib.rs`](/snek-semver/src/lib.rs#L197-L201,L266-L272,L514-L526,L621-L741,L853-L898,L958-L990)):**
   - Detect ABI breaks when a `#[repr(transparent)]` type's private non-ZST field changes type (`fields()` currently checks private fields only for `repr(C)`).
   - Traverse private fields of `#[repr(C)]` structs inside `reached()` (`lib.rs:266-L272`) so layout changes in a nested private `#[repr(C)]` type are not silently demoted to informational notes under export filters.
   - Fix the inverted `old` reachability flag (`false` -> `true` at `lib.rs:648, 735`) for added fields on all-public structs and added enum variants so newly introduced unreachable-in-`old` types do not trigger false-positive breaking errors.
   - Do not flag upgrading `#[derive(Drop)]` -> `#[derive(Copy)]` as breaking `"lost Drop"` (`lib.rs:514-526`); stop counting Python-only `[ffi].refused-by-python` changes as breaking Rust releases by removing `refused_by_python` from `snek_semver::diff_releases` (`lib.rs:958-990`) and removing the now-unused `Surface.refused_by_python` field and plumbing in `snek-release/src/rattle.rs:152-170` (since `snek ffi publish` compares each language separately), updating `snek-release/tests/plan/rattle.rs:357-383` and `snek-semver/src/test.rs:1032`, while classifying `refused` un-refusals as `Additive`; and fix v1 baseline bounded `From`/`TryFrom` false-positive breaking errors while reporting bound relaxation (`is_bounded: true -> false`) as `Additive` (`lib.rs:197-201, 853-898`).

Non-goals: new `snek-release` features such as per-crate exclusions / feature sets (tracked in [`/quest/m20/release-crate-exclusions-and-feature-sets.md`](/quest/m20/release-crate-exclusions-and-feature-sets.md)) or `#[non_exhaustive]` (tracked in [`/quest/m9/mir2rs-preserve-non-exhaustive.md`](/quest/m9/mir2rs-preserve-non-exhaustive.md)).

## Plan

Decided 2026-12-31 (orchestrator, `/quest-plan` read-only bug hunt):
- ✅ Fix every verified `snek-release`, `ffi_publish`, and `snek-semver` bug with focused unit/integration tests while respecting `m20`'s feature freeze (rejected: deferring broken tag-resume recovery, unpeeled annotated tags, dropped MSRV, or missed `#[repr(transparent)]`/nested `#[repr(C)]` ABI breaks).

1. **Fix [`snek-release`](/snek-release/src) & [`snek/src/ffi_publish.rs`](/snek/src/ffi_publish.rs):**
   - Pass the set of `resume`-verified `(crate, version)` pairs into `plan::with_options` / `detect::Repo` / `rattle::check` so missing tags are tolerated *only* for crates whose checkout contents matched the published index archive (verified via unpacked entry bytes/modes matching `verified_archive`, not raw gzip SHA-256).
   - Fix `remote_tag()` to prefer the `refs/tags/{tag}^{}` line over `refs/tags/{tag}` when present.
   - Emit `"rust_version"` in `upload_archive()`, harden all `curl` calls in `publish.rs`, `rattle.rs`, `ffi_publish.rs`, and `index.rs` (`--disable`, `--proto-redir =https` or explicit `http` test-only opt-in, timeouts, token newline validation, bounded zstd decompression), reject duplicate tar/zip paths in `ffi_publish::verify_artifact()`, and fix `archive.rs` + `detect.rs::has_rattle_source()`.
   - Add tests for tag-push retry resume, annotated remote tag peeling, `upload_archive` MSRV, duplicate archive entry rejection in `verify_artifact`, `archive::unpack` size overflow / bare-prefix regular entry, and nested Cargo member in `has_rattle_source()`.

2. **Fix [`snek-semver/src/lib.rs`](/snek-semver/src/lib.rs) & [`snek-semver/src/test.rs`](/snek-semver/src/test.rs):**
   - Implement all five semver fixes above — removing `refused_by_python` from `diff_releases` and the now-unused `Surface.refused_by_python` field (updating `snek-release/src/rattle.rs:152-170`, `snek-release/tests/plan/rattle.rs:357-383`, and `snek-semver/src/test.rs:1032`) so `snek release` deliberately stops treating Python-only refusals as breaking the Rust crate — and add regression tests for `#[repr(transparent)]` private field change, nested private `#[repr(C)]` layout change under export filter, newly-introduced enum variant false positive, `Drop -> Copy` upgrade, `refused` un-refusal as `Additive`, and v1 bounded `From`/`TryFrom` baseline + bound relaxation.

## Related

- [`/quest/m20/release-crate-exclusions-and-feature-sets.md`](/quest/m20/release-crate-exclusions-and-feature-sets.md) - sibling `m20` quest
- [`/quest/m9/mir2rs-preserve-non-exhaustive.md`](/quest/m9/mir2rs-preserve-non-exhaustive.md) - coordinate `snek-semver` edits with PR #799
