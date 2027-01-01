# [S] Declare quest.toml task resource budgets and narrow setup cache blast radius

## Goal

Declare measured `cpus` and `memory` budgets on heavy [`quest.toml`](/quest.toml) gate tasks and narrow `setup.ffi-tools` / `setup.snek` cache-invalidation blast radius (plus per-crate `workspace = "cargo"` units where compatible with [`scripts/quest_paths.py`](/scripts/quest_paths.py)) without weakening host-local proof trust (`[tests.prove]` stays `cache = false`) or fail-closed path derivation.

Non-goals: enabling task caching on `[tests.prove]` or any other `cache = false` trust-boundary gate ([`AGENTS.md`](/AGENTS.md) / [`quest.toml:273-274`](/quest.toml#L273-L274): "No host takes another's word for a proof"), hand-maintaining static globs outside [`scripts/quest_paths.py`](/scripts/quest_paths.py), editing [`AGENTS.md`](/AGENTS.md) (any change to [`AGENTS.md#development`](/AGENTS.md#development)'s outer `quest gate just ci` guidance requires separate user agreement), or fixing `quest`'s fleet-wide `cache_savings` telemetry ingestion (tracked upstream in `kixel-ai/quest`).

## Plan

Decided 2026-12-31 (orchestrator, `/quest-import` for [`#882`](https://github.com/kixel-ai/snek/issues/882)):
- ✅ Split `#882` into [`bound-miri-concurrency-and-budget.md`](/quest/m9/bound-miri-concurrency-and-budget.md) and this `[S]` `quest.toml` / `scripts/quest_paths.py` quest so each lands independently around different open PRs (`#860`/`#858` vs `#871`). Clarify that `snek` **already** has `[repo] task_cache = "public"` ([`quest.toml:13`](/quest.toml#L13)), 33/42 cached gate tasks, and 2,159 live `~/.cache/quest/tasks.sqlite` entries — the "zero hits" telemetry premise in `#882` came from `cache_savings` stopping ingestion on 2026-12-25 before the 2026-12-28 `rattle2` → `snek` rename (tracked separately in `kixel-ai/quest`) — while fixing the verified real `quest.toml` resource-budget and setup-invalidation gaps. Keep `[tests.prove]` (`cache = false`) and all other fail-closed gates untouched, and leave [`AGENTS.md`](/AGENTS.md) unmodified (rejected: enabling caching on `[tests.prove]`; bundling `quest.toml` with Miri tester changes into one PR; coarsening or hand-maintaining `quest.toml` globs; editing `AGENTS.md` without user agreement).

Verified baseline on `main`:
- [`quest.toml:13`](/quest.toml#L13): `[repo] task_cache = "public"` is already configured, with 33 of 42 `[tests.*]` gate tasks cached and 9 intentionally `cache = false` (`quest-paths`, `docs`, `uploaded`, `prove`, `docs-status`, `standalone`, `fmt`, `native`, `quest-check`).
- Only `[tests.prove]` ([`quest.toml:256-260`](/quest.toml#L256-L260), `cpus = 16`, `memory = "45G"`) declares explicit resource budgets. All other 41 `[tests.*]` tasks default to `quest gate`'s `4 CPUs / 4 GiB` despite verified `v_host_gate_runs` memory peaks well above 4 GiB:
  - `[tests.crates]` ([`quest.toml:1858`](/quest.toml#L1858)): peak 37 GiB
  - `[tests.mir2llvm-tv-heavy]` ([`quest.toml:1342`](/quest.toml#L1342)): peak 28 GiB
  - `[tests.clippy]` ([`quest.toml:416`](/quest.toml#L416)): peak 17 GiB
  - `[tests.prove-end-to-end]` ([`quest.toml:717`](/quest.toml#L717)): peak 16 GiB
  - `[tests.mir2llvm-tv]` ([`quest.toml:1078`](/quest.toml#L1078)): peak 10 GiB
  - `[tests.ffi-release-consume]` ([`quest.toml:2120`](/quest.toml#L2120)): peak 9 GiB
- [`quest.toml:39-122`](/quest.toml#L39-L122): `[setup.ffi-tools]` bundles `snek` (`--no-default-features --features ffi,llvm`), `snek-ffi` (`--example replay --example bind`), `mir2llvm`, `rattle-ir`, `rattle-lower`, `snek-ts`, `snek-semver`, and 20+ bundled `rattle/*` runtime crates from [`snek/build.rs:14-49`](/snek/build.rs#L14-L49). Because both `[setup.snek]` (`after = ["ffi-tools"]`) and `[setup.mir]` (`after = ["ffi-tools"]`) depend on it, 29 of 42 gate tasks miss cache on unrelated FFI/JS/example edits.
- [`quest.toml:416-548`](/quest.toml#L416-L548) (`[tests.clippy]`) and [`quest.toml:757-810`](/quest.toml#L757-L810) (`[tests.tools]`) run monolithic multi-crate Cargo invocations (`cargo clippy --workspace --all-targets -- -D warnings` and `cargo test -p mir2rs ... -p snek-ts`) after `mir`, so any single-crate edit invalidates the whole task's cache pass.
- Coordinate on claim if still open: [PR #871](https://github.com/kixel-ai/snek/pull/871) overlaps `quest.toml`, `scripts/quest_paths.py`, and `scripts/quest_paths.toml`.
- Out-of-scope note for separate user agreement: [`AGENTS.md#development`](/AGENTS.md#development) (line 28) currently recommends `nix develop --command quest gate just ci` even though `quest test` gates each task individually; do not edit `AGENTS.md` here.

Implementation steps:

1. **Declare measured `cpus` and `memory` budgets on heavy `quest.toml` gate tasks:**
   - Add measured `cpus` and `memory` fields in [`quest.toml`](/quest.toml) (grounded in the `v_host_gate_runs` peaks above plus headroom, verified against local runs) on `[tests.crates]` ([`L1858`](/quest.toml#L1858), peak 37 GiB), `[tests.mir2llvm-tv-heavy]` ([`L1342`](/quest.toml#L1342), peak 28 GiB), `[tests.clippy]` ([`L416`](/quest.toml#L416), peak 17 GiB), `[tests.prove-end-to-end]` ([`L717`](/quest.toml#L717), peak 16 GiB), `[tests.mir2llvm-tv]` ([`L1078`](/quest.toml#L1078), peak 10 GiB), and `[tests.ffi-release-consume]` ([`L2120`](/quest.toml#L2120), peak 9 GiB). Audit whether any other gate task (such as `snek-ffi-fuzz`, `mir2llvm`, or `snek-ffi-python`) materially exceeds the `4 CPUs / 4 GiB` default and add measured budgets if so.
   - Keep `[tests.prove]`'s `cpus = 16`, `memory = "45G"`, and `cache = false` ([`quest.toml:259-274`](/quest.toml#L259-L274)) and all other `cache = false` gates untouched.

2. **Decouple `setup.ffi-tools` and `setup.snek` to narrow cache-invalidation blast radius:**
   - Split `[setup.ffi-tools]` ([`quest.toml:39-112`](/quest.toml#L39-L112)) and `[setup.snek]` ([`quest.toml:114-117`](/quest.toml#L114-L117)) so proof, fetch, and non-replay tasks no longer inherit `snek-ffi` example/replay inputs (`snek-ffi/examples/**`, `snek-ffi/replay/by_language.rs`) or unnecessary `setup.snek` (`mir2rs`/`snek-release`) coupling:
     - Move `snek-ffi --example replay --example bind` (`snek-ffi/examples/**`, `snek-ffi/replay/by_language.rs`) into a dedicated FFI-examples setup step consumed only by tasks that use `SNEK_FFI_REPLAY` or `bind`.
     - Remove `[setup.snek]`'s artificial `after = ["ffi-tools"]` edge (using separate target dirs or Cargo's own lock rather than coupling cache keys), and point tasks that only run `prove`/`status`/`toolchain`/`fmt` without `snek rs` or `snek release` (such as `prove`, `runner-regressions`, `docs-status`, `fmt`) at the `snek --no-default-features --features ffi,llvm` setup step rather than full `[setup.snek]`.
     - Keep the `ffi` feature (and its derived `snek-ffi/src/**` and `snek-ffi/include/**` inputs, embedded via `include_str!` in [`snek-ffi/src/header.rs:19`](/snek-ffi/src/header.rs#L19) and [`snek-ffi/src/cpp.rs:51`](/snek-ffi/src/cpp.rs#L51)) on both the `prove` and `fetch` `snek` binaries: `Host::run` ([`snek/src/main.rs:1168`](/snek/src/main.rs#L1168)) and `fetch` ([`snek/src/main.rs:2069`](/snek/src/main.rs#L2069)) both call `glue::write_all`, which bails without `feature = "ffi"` ([`snek/src/glue.rs:205-208`](/snek/src/glue.rs#L205-L208)).
   - Compare `quest test --tier gate --explain-key <task>` before and after to verify that editing `snek-ffi/examples/**` or `snek-ffi/replay/by_language.rs` no longer invalidates cache keys for tasks that do not compile or lint those examples (such as `prove-end-to-end`, `runner-regressions`, `tools`, `mir2llvm-tv`, and `crates`), and that editing `mir2rs/src/**` or `snek-release/src/**` does not invalidate `runner-regressions` or `mir`-only tasks. (Leave `[tests.clippy]` out of this invariance check because `cargo clippy --workspace --all-targets` legitimately lints `snek-ffi/**/*.rs` and `snek-ts/**/*.rs`.)

3. **Evaluate `workspace = "cargo"` (`QUEST_CARGO_PACKAGES`) for `[tests.clippy]` and `[tests.tools]`:**
   - Evaluate enabling per-crate `workspace = "cargo"` units (honoring `QUEST_CARGO_PACKAGES`) on `[tests.clippy]` ([`quest.toml:416`](/quest.toml#L416)) and `[tests.tools]` ([`quest.toml:757`](/quest.toml#L757)) so editing one crate reuses cached passes for unchanged workspace members.
   - Keep [`scripts/quest_paths.py`](/scripts/quest_paths.py) strictly derived and fail-closed (zero hand-maintained globs): update `scripts/quest_paths.py` and [`scripts/quest_paths_test.py`](/scripts/quest_paths_test.py) to derive and validate any `workspace = "cargo"` task's extra inputs (`**/*clippy.toml`, `[tools]` fixtures in [`scripts/quest_paths.toml`](/scripts/quest_paths.toml)) fail-closed, or document the exact constraint if either task cannot adopt `workspace = "cargo"` without losing fail-closed input coverage.
   - Regenerate `quest.toml` with `just quest-paths` (`scripts/quest_paths.py`) so every derived `inputs` and `paths` list is mechanically generated.

4. **Verification (proven vs SMT-validated vs tested):**
   - **Proven (64-bit Rattle MIR) / SMT-validated (`mir2llvm-tv`):** unchanged (no `.rt`, `.antt`, MIR, or `mir2llvm` edits; `[tests.prove]` remains `cache = false`).
   - **Tested only:** `scripts/quest_paths.py --check`, `python3 scripts/quest_paths_test.py`, `quest test --tier gate --all --json`, `quest test --tier gate --explain-key <task>` before/after diffs on affected tasks, and `nix develop --command just ci`.

## Closes

- [perf: bound miri concurrency and adopt quest task-cache to cut 2,029 CPU-h/7d gate burn](https://github.com/kixel-ai/snek/issues/882)

## Related

- [Bound Miri concurrency to one CPU- and memory-aware budget](/quest/m9/bound-miri-concurrency-and-budget.md) - sibling `#882` quest bounding Miri interpreter parallelism and cache-key invariance
- [PR #871](https://github.com/kixel-ai/snek/pull/871) - overlapping edits in `quest.toml`, `scripts/quest_paths.py`, and `scripts/quest_paths.toml`

## Hosts

- linux - runs `scripts/quest_paths.py --check`, `scripts/quest_paths_test.py`, `quest test --tier gate --all --json`, `--explain-key` diffs, and `nix develop --command just ci`
