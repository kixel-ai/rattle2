# [S] Fail closed on snek test metadata typos, 32-bit target demotion, empty parity cases, and external snek record

## Goal

Close [`#654`](https://github.com/kixel-ai/snek/issues/654) and eliminate silent test/parity skips across `snek test`, `snek prove`, `snek parity`, and `snek record`:

1. **Strict `[package.metadata.snek]` validation:** add `#[serde(deny_unknown_fields)]` to `SnekMetadata` in [`snek/src/testing/workspace.rs`](/snek/src/testing/workspace.rs), type `role` as an enum, validate every `metadata.targets` entry against valid target names at workspace load (catching `targets = ["host"]` or typos loudly instead of silently dropping the crate from whole-workspace `snek test`), and reject `[rs] targets = []`.
2. **Make the 32-bit build-only default explicit/unconditional and fix path-only tool cache keys:** preserve [`docs/testing.md`](/docs/testing.md#which-tests-run-on-32-bits)'s documented default (crates build on `wasm32`/`armv7` and opt into full 32-bit test execution via `test-32bit = true` or explicit crate selection), removing only `Target::only_built`'s surprising 0-vs-1 global flip (where 0 opt-ins runs all tests while adding the first `test-32bit = true` silently flips every other crate to build-only) and reporting `N tested, M build-only` clearly; add `--strict-targets` for CI (failing on silently skipped targets like missing `linux32`), and hash tool `--version` outputs (or binary SHA-256) in [`snek/src/tester/passes.rs`](/snek/src/tester/passes.rs) instead of canonical file paths.
3. **Make interpreter parity and Rattle `#[test]` coverage fail-closed:** reject empty `exports = []` in `[rs]`/`[c]`, require every export to be exercised by `interpreted` or `calls` (unless explicitly exempted with a reason), remove the `answers == Answers::Write` empty-cases bypass so `snek prove --write --upload` cannot upload MIR with 0 executed interpreter cases, and fail `snek prove --tests` when `passed == 0` (all tests `#[ignore]`).
4. **Close `#654` (`snek record` & `snek parity`):** fail closed when `snek parity`/`snek record` matches 0 crates, honor `repo.crates_dir` instead of hardcoding `"rattle/{folder}"`, and fail loud with a clear unsupported-host / out-of-repo message when `snek record` runs outside `kixel-ai/snek` or on an unsupported architecture (until a standalone chooser is bundled).

Non-goals: rewriting `record/choose.py` into a standalone embedded branch-coverage fuzzer inside `snek` (that can be a follow-up once external repos ask for automated case synthesis beyond `#654`'s explicit *"or say that it can't"*), or consolidating Cargo target directories in `quest.toml` (owned by PR `#652`).

## Plan

Decided 2026-12-28 (maintainer, `/quest-plan`, PR `#659`):
- ✅ Preserve [`docs/testing.md`](/docs/testing.md#which-tests-run-on-32-bits)'s documented build-only default on `wasm32`/`armv7` with `test-32bit = true` as the opt-in (adding no new `snek.toml` key and avoiding running full tests of all 40+ crates under wasmtime/`pi`), while removing `Target::only_built`'s 0-vs-1 global flip so build-only is always the consistent default for unopted crates in whole-workspace runs (explicit `snek test CRATE --target wasm32,armv7` still runs that crate's tests) and reporting `N tested, M build-only` explicitly (rejected: flipping all crates without a new key to run full tests on `pi`/wasmtime; adding a competing `wasm32 = ...` key).
- ✅ Satisfy `#654` fail-closed immediately by honoring `repo.crates_dir`, rejecting 0 matched crates in `snek parity`/`snek record`, and failing loud on unsupported hosts or outside a checkout with `record/choose.py` rather than trying to invoke a nonexistent `<checkout>/record/choose.py` via `python3` (rejected: leaving `snek record` failing with raw `python3: can't open file` and silently ignoring unsupported ARM64 hosts).
- ✅ Remove the `answers == Answers::Write` bypass on empty `mir/cases.txt` (adding an explicit `--bootstrap-cases` flag that conflicts with `--upload` for initializing a brand-new crate before cases exist) so `snek prove --write --upload` can never publish MIR with 0 interpreter runs (rejected: keeping `--write` silently accepting 0 cases).

Implementation steps:

1. **Validate `[package.metadata.snek]` and `[rs] targets` ([`snek/src/testing/workspace.rs`](/snek/src/testing/workspace.rs), [`snek/src/tester/deciding.rs`](/snek/src/tester/deciding.rs), [`snek/src/manifest.rs`](/snek/src/manifest.rs)):**
   - Add `#[serde(deny_unknown_fields)]` to `SnekMetadata`, replace `role: Option<String>` with a typed enum, and validate every `metadata.targets` string against valid target names (`debug`, `release`, `asan`, `wasm32`, `armv7`, `avx2`, `no-avx2`, `no-fma`, `neon`, `miri`, `interp`, etc.) at `Workspace::new`, naming `"host"` explicitly if a user copies it from `snek.toml`.
   - Reject `[rs] targets = []` in `Manifest::new`.

2. **Make 32-bit build-only consistent/reported, add `--strict-targets`, and hash tool versions ([`snek/src/testing/targets.rs`](/snek/src/testing/targets.rs), [`snek/src/tester/cli.rs`](/snek/src/tester/cli.rs), [`snek/src/tester/passes.rs`](/snek/src/tester/passes.rs)):**
   - Remove `Target::only_built`'s `if run.is_empty() { return empty; }` cliff so whole-workspace `snek test` on `wasm32`/`armv7` consistently runs tests for crates with `test-32bit = true` and build-checks all others (whether 0 or 9 crates opt in; naming a crate explicitly on the CLI still runs its tests per `docs/testing.md:48`), and print explicit `N tested, M build-only` counts in `snek test` output.
   - Add `--strict-targets` to `snek test` (failing closed when any requested target is skipped due to missing `linux32`/`wasmtime`/arch tools) and pass it in [`quest.toml`](/quest.toml) CI gates where the runner guarantees those tools exist.
   - Update `Passes::new` (`snek/src/tester/passes.rs:58-82`) to hash tool `--version` output (or binary SHA-256) instead of canonicalized file paths so in-place toolchain updates invalidate cached passes.

3. **Fail closed on uncovered exports, empty `cases.txt`, `#[ignore]`d Rattle tests, and external `snek record` ([`snek/src/main.rs`](/snek/src/main.rs), [`snek/src/manifest.rs`](/snek/src/manifest.rs), [`snek/src/sandbox/run.rs`](/snek/src/sandbox/run.rs), [`snek/src/oracle.rs`](/snek/src/oracle.rs)):**
   - Reject empty `exports = []` in `[rs]`/`[c]` manifests.
   - Require every crate with `[rs] exports` (or `[c] exports`) to cover every export via `calls` or `interpreted` (failing in `keep_answers` if an export is uncovered, unless an explicit `no-interp-reason` documents why the interpreter cannot run it, e.g., foreign-only syscalls).
   - Remove the `|| answers == Answers::Write` bypass at `snek/src/main.rs:963-977`; require at least one case (and one `miri` case) per `interpreted` function before `--write`/`--upload`.
   - In `snek/src/sandbox/run.rs:150-154`, fail (`Ok(1)`) when `snek prove --tests` runs `passed == 0` tests (catching all-`#[ignore]` test suites).
   - In [`snek/src/oracle.rs`](/snek/src/oracle.rs): fail closed when `snek parity` or `snek record` matches 0 crates; honor `repo.crates_dir` instead of hardcoding `"rattle/{folder}"`; check host support (`x86_64-linux`) and presence of `record/choose.py` up front in `snek record` and fail loud with a clear explanation (including how to supply cases manually in external repos) instead of shelling out to a missing Python script.

4. **Verification (proven vs tested):**
   - **Proven:** Rattle's 64-bit MIR proofs are unchanged.
   - **Tested only:** Add unit/integration tests covering: (a) unknown key or `targets = ["host"]` in `[package.metadata.snek]` failing `Workspace::new`, (b) whole-workspace `wasm32`/`armv7` keeping build-only consistent regardless of whether 0 or N crates set `test-32bit = true` and printing tested/build-only counts (while explicit `snek test CRATE --target wasm32` still runs tests), (c) `--strict-targets` failing on unavailable targets, (d) `Passes::new` key changing when tool version changes at the same path, (e) `prove --write --upload` refusing empty `mir/cases.txt` and `prove --tests` failing on all-`#[ignore]` tests, and (f) `snek record` failing loud outside `kixel-ai/snek` and on non-x86-64 hosts. Run `just ci`.

## Closes

- [snek record: pick cases for crates outside this repository, or say that it can't](https://github.com/kixel-ai/snek/issues/654) - honors `crates_dir` and fails closed on unsupported hosts or external checkouts without `record/choose.py`

## Related

- [Make mir2rs fail closed on 32-bit targets and eliminate global allow_avx2 feature leakage](/quest/m9/mir2rs-32bit-soundness-and-simd-isolation.md) - sibling 32-bit `mir2rs` safety quest
- [Unify strict snek.toml parsing and seal rattle-ir, rattle-lower, and mir2rs typestates](/quest/m9/shared-strict-manifest-and-typestate-ir.md) - sibling manifest validation

## Hosts

- linux - runs `snek` unit/integration tests, `snek test`, and `just ci`
