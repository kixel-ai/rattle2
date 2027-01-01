# [S] Add stale-only MIR refresh and conflict-tolerant mir/ regeneration

## Goal

Add fail-closed stale-only MIR discovery and regeneration (`snek prove --write --stale [--upload]`, zero-arg `just mir` / `snek prove --write --affected`, and read-only `snek list --stale`), so rebasing multi-crate workspaces regenerates and uploads only stale, missing, or merge-conflicted translated programs from cached leaf proofs without weakening `mir/sources.sha256` or `mir/rpkg.sha256` soundness.

Non-goals: switching `mir/sources.sha256` to per-crate or `.rpkg` interface digests, adding a git merge driver for `mir/` files, auto-overwriting merge conflicts in human-authored `mir/cases.txt`, or retiring committed `mir/` for internal harnesses today (the longer-term [`VISION.md`](/VISION.md) path is speeding up proving so CI proves directly instead of committing `mir/`).

## Plan

Decided 2026-12-31 (orchestrator, `/quest-import` for [`#875`](https://github.com/kixel-ai/snek/issues/875)):
- ✅ Narrow to sound stale-only refresh (`snek prove --write --stale [--upload]` and zero-arg `snek prove --write --affected` / `just mir`), read-only stale listing (`snek list --stale`), and conflict-tolerant `mir/sources.sha256` + `mir/rpkg.sha256` regeneration from warm `~/.cache/snek` leaf proofs (rejected: per-crate/interface digests in `mir/sources.sha256` — cannot prevent `mir/rpkg.sha256` merge conflicts because [`rattle/mirtext/src/main.rt:66-79`](/rattle/mirtext/src/main.rt#L66-L79) embeds transitive MIR bodies in `rpkg.json` and [`rattle-ir/src/proof.rs:41-104`](/rattle-ir/src/proof.rs#L41-L104) hashes both `rpkg.json` and `sources.sha256`, and omitting transitive leaf bodies/sources breaks fail-closed stale-MIR soundness and downstream readers in `mir2rs/src/config.rs`, `rattle-ir/src/proof.rs`, `snek/src/affected.rs`, and `snek/src/lines.rs`; rejected: a git merge driver — cannot synthesize a valid `rpkg.json` hash or R2 upload without proving and creates an offline trust-boundary hazard).

Verified baseline on `main`:
- [`snek/src/cmd/prove.rs:150-160`](/snek/src/cmd/prove.rs#L150-L160): `if chosen.crates.is_empty()` runs before `else if affected`, so bare `just mir` ([`just/core.just:67`](/just/core.just#L67) runs `snek prove --write --affected {{ arguments }}`, documented in [`docs/development.md`](/docs/development.md) (`L36`) as `just mir [CRATE]`) currently falls into `host.all()` and proves every crate instead of only stale translated programs.
- [`snek/src/affected.rs:18-136`](/snek/src/affected.rs#L18-L136): `is_stale` and `folders` already compute staleness against `manifest.kept()`, `mir/sources.sha256`, `mir::committed`, and two-pass `generated` crates, but only for downstream consumers of explicitly named changed crates.
- [`snek/src/repo.rs:719-725`](/snek/src/repo.rs#L719-L725), [`snek/src/elsewhere.rs:54-66`](/snek/src/elsewhere.rs#L54-L66), and [`snek/src/main.rs:2065-2070`](/snek/src/main.rs#L2065-L2070): `Repo::sources()` only sees generated FFI glue sources that this process already wrote into `repo.written`, so checking a `generated` FFI crate with `is_stale` requires staging its glue via `glue::try_write` first (when its upstream MIR is fresh and present locally).
- [`snek/src/main.rs:1157-1197,1872-1906`](/snek/src/main.rs#L1157-L1197): `Host::run` splits `generated` FFI crates into a second pass after upstream MIR writes, and writes `mir/sources.sha256` and `mir/rpkg.sha256` via `repo::write` after checking `mir/cases.txt` ([`snek/src/cases.rs`](/snek/src/cases.rs)).

CLI shape:
- **`snek prove --write --stale [--upload]`** (conflicts with positional `CRATE`, `--affected`, and `--bootstrap-cases`): explicit workspace-wide stale-only refresh across `manifest.kept()`.
- **`snek prove --write --affected [CRATE...]`** (and bare `just mir [--upload]` via [`just/core.just:67`](/just/core.just#L67)): with `CRATE...`, proves named crates + stale downstream consumers as today; with zero crates, runs workspace-wide stale-only refresh (`stale_programs`) instead of falling into `host.all()` — preserving bare `just mir` for Rattle pin bumps (where every program is stale) while skipping already-fresh crates on partial rebases. Bare `snek prove --write` (without `--affected` or `--stale`) continues to prove `host.all()`.
- **`snek list --stale`** (conflicts with positional `CRATE` in [`snek/src/main.rs:334-338`](/snek/src/main.rs#L334-L338) and [`snek/src/cmd/host.rs:6-16`](/snek/src/cmd/host.rs#L6-L16)): read-only list of stale translated program names (one per line) for scripts, CI, and agents.

Implementation steps:

1. **Add workspace-wide stale detection in [`snek/src/affected.rs`](/snek/src/affected.rs) (handling generated FFI crates accurately):**
   - Add `stale_programs(repo: &Repo, manifest: &Manifest) -> Result<Vec<(String, String)>>` over `manifest.kept()` in two stages:
     - **Stage 1 (non-generated translated programs):** construct `repo.sources()` and mark a program stale if `is_stale(repo, manifest, &mut sources, folder)?` is `true` (covering missing, outdated, corrupt, or merge-conflicted `<<<<<<<` `mir/sources.sha256`) OR `mir::committed(&repo.folder(folder)).is_err()` (covering missing, sibling-mismatched, extra/deleted sibling files, or merge-conflicted `<<<<<<<` `mir/rpkg.sha256`).
     - **Stage 2 (`generated` FFI crates, `manifest.generated(folder)`):** if any upstream crate in `glue::given(repo, manifest, generated)?` is already in Stage 1's stale set, immediately mark the generated crate stale (its upstream MIR is about to change, so pass 2 will regenerate its glue). For remaining generated crates whose upstream MIR is fresh, stage their glue via `glue::try_write(repo, manifest, ...)` (matching [`snek/src/elsewhere.rs:54-56`](/snek/src/elsewhere.rs#L54-L56)) before building a fresh `repo.sources()` and checking `is_stale` + `mir::committed`. If `glue::try_write` fails for a crate because this host lacks its fresh upstream MIR in `~/.cache/snek/mir`, fail closed in `snek list --stale` with an actionable error naming the crate and `snek fetch` (never silently claiming clean or falsely marking every generated crate stale); in `snek prove --write --stale`, either fetch/require upstream MIR or treat the unstageable generated crate as stale (explicitly documenting and testing the behavior).
   - Keep `is_stale` and `mir::committed` strictly fail-closed: any malformed or conflict-marked `sources.sha256` / `rpkg.sha256` is classified as stale rather than silently accepted.
2. **Wire `--stale` and zero-arg `--affected` into `snek prove` and `snek list`:**
   - In [`snek/src/main.rs:212-235`](/snek/src/main.rs#L212-L235) and [`snek/src/cmd/prove.rs:150-165`](/snek/src/cmd/prove.rs#L150-L165):
     - Add `--stale` (`requires = "write"`, `conflicts_with_all = ["crates", "affected", "bootstrap_cases"]`).
     - Handle `stale || (affected && chosen.crates.is_empty())` BEFORE the `if chosen.crates.is_empty()` `host.all()` branch. When `stale_programs` is empty, print that all translated programs are up to date locally — and if `--upload` was passed, explicitly remind the caller to run `snek upload` (or `snek upload --check`) to finish any interrupted upload — then exit `0` without proving. Otherwise build `chains` only for those stale programs (keeping `Host::run`'s two-pass `generated` ordering intact) and pass only those programs to `release` when `--upload` is set.
   - Update [`just/core.just:64-67`](/just/core.just#L64-L67) comment and [`docs/development.md`](/docs/development.md) (`L36`) so bare `just mir [--upload]` accurately describes stale-only refresh across translated programs.
   - In [`snek/src/main.rs:334-338`](/snek/src/main.rs#L334-L338) and [`snek/src/cmd/host.rs:6-16`](/snek/src/cmd/host.rs#L6-L16), add `snek list --stale` calling `stale_programs` and printing each stale program name (one per line).
3. **Ensure conflict-tolerant `mir/` overwrite without weakening `mir/cases.txt`:**
   - Verify that merge conflict markers (`<<<<<<<`, `=======`, `>>>>>>>`) in `mir/sources.sha256` or `mir/rpkg.sha256` do not abort `snek prove --write --stale` before proving: `snek` proves from warm `~/.cache/snek` leaf proofs and atomically overwrites `mir/sources.sha256` and `mir/rpkg.sha256` via `repo::write` ([`snek/src/main.rs:1872-1906`](/snek/src/main.rs#L1872-L1906)).
   - Verify that merge conflict markers in human-authored `mir/cases.txt` continue to fail closed in `cases::read` / `cases::answer` ([`snek/src/cases.rs`](/snek/src/cases.rs)) with a clear error naming `mir/cases.txt`, never silently clobbering recorded oracle/test cases.
4. **Docs and verification (proven vs tested):**
   - Document `snek prove --write --stale [--upload]`, zero-arg `just mir` / `--affected`, and `snek list --stale` in [`docs/proving.md`](/docs/proving.md) for post-rebase MIR refresh, noting [`VISION.md`](/VISION.md)'s longer-term direction to stop committing `mir/` for internal harnesses once CI proves directly.
   - Add unit tests in `snek/src/affected/test.rs` (`cargo test -p snek affected`) and CLI tests covering: stale-only selection, zero-stale no-op (including the `--upload` interrupted-upload reminder), clean generated FFI crates NOT reported as stale after `glue::try_write`, generated FFI crate missing local upstream MIR behavior, conflicted `mir/sources.sha256` and `mir/rpkg.sha256` detection and overwrite, fail-closed refusal on conflicted `mir/cases.txt`, two-pass `generated` crate propagation, zero-arg `--affected` invoking `stale_programs`, and `snek list --stale` output.
   - Verify end-to-end with `rattle/test.sh`, `snek/tests/standalone.sh`, and `just ci`.
   - **Verification tiers:** CLI stale selection, conflict detection, and `mir/` overwrites are **tested only**; proof validity of every regenerated crate remains **proven** by Rattle/AnTT on 64-bit MIR and authenticated by `mir/rpkg.sha256` + `mir/sources.sha256`.

## Closes

- [Reduce transitive mir/sources.sha256 merge-conflict churn across multi-crate workspaces](https://github.com/kixel-ai/snek/issues/875)

## Hosts

- linux - runs `cargo test -p snek affected`, `rattle/test.sh`, `snek/tests/standalone.sh`, and `just ci`
