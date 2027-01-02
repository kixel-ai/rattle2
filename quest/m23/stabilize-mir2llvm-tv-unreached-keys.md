# [S] Stabilize mir2llvm-tv coverage.toml unreached keys against function renumbering

## Goal

Stop unrelated MIR edits from churning ~620 positional `fNNN.` function and `sNNN.` static `unreached` entries in [`mir2llvm-tv/coverage.toml`](/mir2llvm-tv/coverage.toml) (as seen in [PR #912](https://github.com/kixel-ai/snek/pull/912), [PR #981](https://github.com/kixel-ai/snek/pull/981), and [PR #990](https://github.com/kixel-ai/snek/pull/990)) by keying `unreached` entries on a deterministic, monomorphization-unique function/static key rather than positional `fNNN.`/`sNNN.` prefixes, while preserving fail-closed per-instantiation checking.

Non-goals: changing `scripts/quest_paths.py`'s `before(name)` task-path subtraction unless verification on `flake.lock`'s pinned `quest` (`736bef80`) contradicts the local-Quest (`784ab69`) probe showing Quest traverses `after` through `[setup.ffi-tools].inputs`, or weakening `mir2llvm-tv --check-coverage` allowlist strictness.

## Plan

Decided 2027-01-02 (Orchestrator, `/quest-plan` PR audit + `--role advice`):
- ✅ Plan the stable-key half of [#965](https://github.com/kixel-ai/snek/issues/965) in `m23`, requiring keys to stay unique per monomorphized instance so distinct instantiations of one generic MIR path can never merge and hide a newly unreached function; re-verify `#965`'s scoping half against `flake.lock`-pinned `quest` (`736bef80`) before closing `#965` (verified on locally installed `quest 784ab69` that Quest traverses `after` through `[setup.ffi-tools].inputs`) (rejected: keying by bare MIR path without monomorphization disambiguation; blindly removing `quest_paths.py`'s `before(name)` subtraction without checking `736bef80`).

Verified baseline on `main`:
- [`docs/mir2llvm.md`](/docs/mir2llvm.md) (line 159): *"Coverage `unreached` entries use the complete LLVM symbol from report column four. Generic instantiations can share one MIR path, so each symbol has its own allowlist entry."*
- `mir2llvm-tv/coverage.toml` currently holds ~620 positional `fNNN.<name>` function entries and `sNNN.<name>` static entries (such as `s17.LEDGER` at line 87 and `s1230.LEDGER` at line 825); adding or removing one helper or static in a dependency (`rattle/sha256`) shifts downstream `fNNN.`/`sNNN.` indices across `snek_ledger`, `snek_plan`, `snek_schedule`, and `snek_standing`, forcing manual renumbering commits on unrelated PRs.

Implementation steps:

1. **Verify `#965`'s scoping half on `flake.lock`-pinned `quest` (`736bef80`):**
   - Run `quest test --tier gate --json` using the `flake.lock`-pinned `quest` revision (`736bef8031167209aaa8b0f4807d954d840f5067`) against a one-line edit to `rattle/sha256` and `rattle/snek_ledger` to confirm both `mir2llvm-tv` and `mir2llvm-tv-heavy` are selected (matching the locally installed `quest 784ab69` probe). If `736bef80` does not follow `after` into `[setup.ffi-tools].inputs`, fix or track the scoping half before closing `#965`.
2. **Design and implement a stable monomorphization-unique key in `mir2llvm-tv`:**
   - Replace positional `fNNN.` function and `sNNN.` static counters with deterministic keys derived from the MIR path plus a canonical signature/type-argument (or normalized monomorphized instance) discriminator so reordering unrelated functions or statics never changes the key, while two distinct generic instantiations of the same MIR path always produce distinct keys.
   - Fail closed in `mir2llvm-tv --check-coverage` if any two functions in a crate collide on the same key (never merging instantiations).
3. **Migrate `mir2llvm-tv/coverage.toml` and update `docs/mir2llvm.md`:**
   - Rewrite existing `unreached` entries to the stable key format and update `--report` / `docs/mir2llvm.md` (line 159) to document the new column/key.
4. **Negative controls & verification (proven vs SMT-validated vs tested):**
   - **Proven (64-bit Rattle MIR) / SMT-validated (`mir2llvm-tv`):** unchanged coverage set; every covered function validates identically.
   - **Tested only:** add unit tests in `mir2llvm-tv` proving (a) inserting an unrelated helper does not change existing keys, (b) two generic instantiations of one MIR path produce distinct keys and a newly unreached second instantiation is caught fail-closed, and (c) run `mir2llvm-tv --check-coverage`, `just fix`, and `nix develop --command just ci`.

## Closes

- [mir2llvm-tv gate tasks skip MIR changes to the snek_* programs](https://github.com/kixel-ai/snek/issues/965) - eliminates `fNNN.` `unreached` renumbering churn and confirms scoping on `flake.lock`-pinned `quest 736bef80` before closing

## Related

- [PR #912](https://github.com/kixel-ai/snek/pull/912) - triggered `f273` -> `f279` `coverage.toml` churn across `snek_*` programs
- [PR #981](https://github.com/kixel-ai/snek/pull/981) - edits `mir2llvm-tv/coverage.toml`
- [PR #990](https://github.com/kixel-ai/snek/pull/990) - edits `mir2llvm-tv/coverage.toml`

## Hosts

- linux - runs `cargo test -p mir2llvm-tv`, `mir2llvm-tv --check-coverage`, and `just ci`
- x86_64
- aarch64
