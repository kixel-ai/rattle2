# [S] Fail closed on incomplete MIR attestations and archive links in snek ffi publish

## Goal

Fail closed in `snek ffi publish` against empty or incomplete `metadata.mir` and `snek-ffi.json` MIR maps and against symlink/hard-link entries in packed archives (and git baseline crate subtrees), with negative controls verifying zero publish side effects.

Non-goals: breaking `snek ffi pack` (all languages) followed by single-language `snek ffi publish --lang python`, or rejecting unrelated tracked repository symlinks outside crate/library subtrees (such as `.claude/skills/{antt,rattle}`) when archiving git baselines.

## Plan

Decided 2026-12-30 (`/quest-import` triage for [`#784`](https://github.com/kixel-ai/snek/issues/784)):
- ✅ Close both attestation bypasses in `snek/src/ffi_publish.rs` via shared `pack::mir_inputs` expectations and fail-closed link refusal scoped safely in `archive_at` (rejected: requiring strict equality `metadata.mir == requested_languages`, which breaks pack-all then `publish --lang python`; global symlink refusal in `archive_at`, which breaks `snek` itself due to tracked `.claude/skills/{antt,rattle}` symlinks).

Verified baseline on `main`:
- **Gap 1 (empty/partial MIR maps pass):**
  - `verify_mir` ([`snek/src/ffi_publish.rs:321-343`](/snek/src/ffi_publish.rs#L321-L343)) only iterates over entries present in `metadata.mir`, so an empty or partial map passes without checking the program's API or language glue `mir/rpkg.sha256` files.
  - `verify_artifact` ([`snek/src/ffi_publish.rs:548-569`](/snek/src/ffi_publish.rs#L548-L569)) only loops over entries present in `(None, Value::Object(values))` and also accepts `(Some(glue), Value::String(hash))` (never emitted by `Pack::attest` at [`snek/src/ffi/pack.rs:800-854`](/snek/src/ffi/pack.rs#L800-L854), which always writes a `Value::Object` map containing all API crates plus the artifact language's glue crates; `"crate"` is only written into intermediate build directories at [`snek/src/ffi/pack.rs:609-610`](/snek/src/ffi/pack.rs#L609-L610) and in the synthetic wheel fixture at [`snek/src/ffi_publish.rs:2966`](/snek/src/ffi_publish.rs#L2966)). The integration test in [`snek/tests/ffi_publish.rs:80,112,162,209`](/snek/tests/ffi_publish.rs#L80) also builds its web, C, Go, and Python fixtures and `metadata.json` with `"mir": {}`.
  - `mir_inputs` ([`snek/src/ffi/pack.rs:362-390`](/snek/src/ffi/pack.rs#L362-L390)) already computes the authoritative `BTreeMap<String, String>` of expected MIR digests for a `snek_ffi::Library` and language list.
- **Gap 2 (archive links silently skipped):**
  - `verify_artifact` ([`snek/src/ffi_publish.rs:433-439`](/snek/src/ffi_publish.rs#L433-L439)) `continue`s on `entry_type.is_symlink()` and `entry_type.is_hard_link()` before path validation and the unattested-file check, silently accepting unattested links in `.tgz`/`.tar.gz` archives. (In the Zip branch at [`snek/src/ffi_publish.rs:461-485`](/snek/src/ffi_publish.rs#L461-L485) and `unpack_zip_safe` at [`snek/src/ffi_publish.rs:2668-2691`](/snek/src/ffi_publish.rs#L2668-L2691), `entry.is_file()` under locked `zip` `9.10.1` already excludes symlinks.)
  - `archive_at` ([`snek/src/ffi_publish.rs:1253-1293`](/snek/src/ffi_publish.rs#L1253-L1293), called from `check_baseline` at [`snek/src/ffi_publish.rs:1105`](/snek/src/ffi_publish.rs#L1105)) similarly skips symlinks and hard-links across the whole git archive; `kixel-ai/snek` itself tracks symlinks at `.claude/skills/antt` and `.claude/skills/rattle`.

Implementation steps:

1. **Share `mir_inputs` and per-language expected MIR maps ([`snek/src/ffi/pack.rs:362-390,800-808`](/snek/src/ffi/pack.rs#L362-L390)):**
   - Expose `mir_inputs` (and per-language filtering matching `Pack::metadata`) as `pub(crate)` so `snek ffi pack` and `snek ffi publish` compute expected MIR inputs from one shared function.
   - Load the target `snek_ffi::Library` once in `ffi_publish::run` ([`snek/src/ffi_publish.rs:100-154`](/snek/src/ffi_publish.rs#L100-L154)) and pass the computed expected MIR maps into `verify_mir` and `verify_artifacts`.

2. **Fail closed on incomplete or mismatched MIR attestations ([`snek/src/ffi_publish.rs:321-417,548-569`](/snek/src/ffi_publish.rs#L321-L417)):**
   - In `verify_mir`: require `!metadata.mir.is_empty()`, verify every `(crate, digest)` entry in `metadata.mir` matches committed `mir/rpkg.sha256`, and require `metadata.mir` to contain every `(crate, digest)` computed by `mir_inputs` for the requested `languages` (preserving pack-all followed by `snek ffi publish --lang python`).
   - In `verify_artifact`: pass `expected_mir` for that artifact's `language` (`mir_inputs(..., &[language])`), require `attestation.glue.is_none()` and `attestation.mir` to be a `Value::Object` whose string entries equal `expected_mir` **exactly** (rejecting empty, missing, extra, non-string, or single-crate `glue` string attestations on packaged archives). Update both the synthetic wheel fixture at [`snek/src/ffi_publish.rs:2966`](/snek/src/ffi_publish.rs#L2966) and the integration test fixtures in [`snek/tests/ffi_publish.rs:80,112,162,209`](/snek/tests/ffi_publish.rs#L80) to compute and embed the real `snek_moq` MIR maps per language.

3. **Fail closed on symlinks and hard-links in tar archives and git baselines ([`snek/src/ffi_publish.rs:433-439,1253-1293`](/snek/src/ffi_publish.rs#L433-L439)):**
   - In `verify_artifact` ([`snek/src/ffi_publish.rs:433-439`](/snek/src/ffi_publish.rs#L433-L439)): remove `entry_type.is_symlink()` and `entry_type.is_hard_link()` from the `continue` guard (keeping only PAX global/local extension headers skipped) so both tar symlinks and hard-links fail loudly by name.
   - In `archive_at` ([`snek/src/ffi_publish.rs:1253-1293`](/snek/src/ffi_publish.rs#L1253-L1293)): refuse `entry_type.is_hard_link()` globally and refuse `entry_type.is_symlink()` for any path inside the baseline's `crates_dir` or library `folder` (or narrow `git archive` to root `snek.toml`, `crates_dir`, and `folder` and refuse all links there), ensuring symlinks inside crate/library trees always fail closed while unrelated tracked symlinks like `.claude/skills/{antt,rattle}` do not break publishing on `snek` itself.

4. **Add negative controls and side-effect assertions ([`snek/src/ffi_publish.rs`](/snek/src/ffi_publish.rs), [`snek/tests/ffi_publish.rs`](/snek/tests/ffi_publish.rs)):**
   - Test: empty `metadata.mir`, partial `metadata.mir` (missing an API crate or a requested language's glue crate), empty/partial/extra/non-string/single-crate-`glue` `attestation.mir`, positive control for pack-all + single-language `--lang python` publish, tar symlink (relative, absolute, `../`), tar hard-link, zip symlink (locking the existing `zip 9.10.1` `entry.is_file()` refusal), and `archive_at` rejecting a symlink inside `rattle/` while tolerating `.claude/skills/*`.
   - Keep `web_publish_dry_run_uses_offline_cli_stubs` in [`snek/tests/ffi_publish.rs`](/snek/tests/ffi_publish.rs) green with real `snek_moq` MIR maps, and assert that every rejected publish performs zero upload, tag, reservation, or registry side effects.

5. **Verification (proven vs tested):**
   - **Proven:** Rattle's 64-bit MIR proofs are unchanged.
   - **Tested only:** Unit and integration tests in [`snek/src/ffi_publish.rs`](/snek/src/ffi_publish.rs) and [`snek/src/ffi/pack`](/snek/src/ffi/pack.rs), plus `just ci`.

## Closes

- [snek ffi publish accepts an empty MIR map and unattested tar links](https://github.com/kixel-ai/snek/issues/784)

## Related

- [Fail closed on snek release bump policy ceilings, archive attestation, and Rattle/FFI semver coverage](/quest/m20/fail-closed-release-policy-and-semver-coverage.md) - open PR `#781` hardens `snek-release`, `snek-semver`, and `snek ffi pack`

## Hosts

- linux - runs `snek` publish unit/integration tests and `just ci`
