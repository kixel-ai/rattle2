# [S] Replace prose repo-hygiene and quest.toml rules with mechanical CI guards

## Goal

Convert prose-only repository rules ("no new shadow ports", "no new `#![dialect(Rust)]`", "keep host-stateful `quest.toml` gates `cache = false`", "keep `quest.toml` compatible with `flake.lock`'s pinned `quest`", "keep `llms.txt` and `index.html` SMT crate counts accurate", and "remember `git add` before `just docs`") into fast, fail-closed CI guards so those rules are enforced mechanically instead of carried as always-loaded prose in [`/AGENTS.md`](/AGENTS.md).

Non-goals: fixing the four `docs/catalog.py` `**Proven**` tier-bypass bugs or the three `scripts/quest_paths.py` Cargo/Nix/Rust-module path-derivation bugs planned in open PR [`#842`](https://github.com/kixel-ai/snek/pull/842) (`quest/m12/harden-catalog-and-quest-paths-gates.md`; if PR `#842` does not land those fixes, file or reopen them before weakening any catalog prose), editing [`/AGENTS.md`](/AGENTS.md) or `.agents/skills/*` (handled in [`/quest/m9/tighten-agents-md-and-rattle-skills.md`](/quest/m9/tighten-agents-md-and-rattle-skills.md) once these guards land), or trimming [`/rattle/GUIDE.md`](/rattle/GUIDE.md) and other non-rule guides.

## Plan

Decided 2026-12-31 (orchestrator, `/quest-plan` context audit + user direction to prefer mechanical guards over prose):
- ✅ Build fast fail-closed checks inside the existing [`/scripts/quest_paths.py`](/scripts/quest_paths.py) (`[tests.quest-paths]`), [`/docs/catalog.py`](/docs/catalog.py) (`[tests.docs]`), and [`/quest.toml`](/quest.toml) gates rather than keeping or adding prose rules in `AGENTS.md` (rejected: adding prose guardrails to `AGENTS.md` for shadow ports, `#![dialect(Rust)]`, `quest.toml` caching/schema, or untracked docs; inventing a separate linter binary outside existing fast-phase gates).

1. **Enforce "no new shadow ports" and "no new `#![dialect(Rust)]`" in [`/scripts/quest_paths.py`](/scripts/quest_paths.py) + [`/scripts/quest_paths.toml`](/scripts/quest_paths.toml):**
   - Add shrinking allowlists in `scripts/quest_paths.toml` (matching `mir2llvm-tv/coverage.toml`'s `shadow-exempt` pattern, failing both on unlisted additions and on stale entries whose files/folders were deleted):
     - **Shadow ports:** cover every existing shadow-port signal — (a) `[upstream.*]` pins in root [`/snek.toml`](/snek.toml) (no new upstream pins), (b) existing `rattle/**/snek.toml` crates declaring `[oracle]` (~112 crates), (c) existing `parity/*` folders (~34 folders), and (d) existing `rattle/` folders across all downstream port families (`moq_*`, `kuic_*`, `kodecs_*`, `webrtc_*`, `hls*`, `session_*`, `track_*`, `mux_*`, `qmux*`, `origin_*`, `ietf_*`, `jitter_*`, `av1_*`, `archive_*`, `relay_*`, `route_*`, `auth_*`, `h264*`, `h265*`, `aac*`, `opus*`, plus any entry in `mir2llvm-tv/coverage.toml`'s `shadow-exempt` such as `rangemap` and `doorbell`) — refusing any new shadow port while allowing existing ones to be deleted cleanly as they graduate.
     - **Rust dialect:** the existing 16 `.rt` files containing `#![dialect(Rust)]` (`rattle/mirtext/src/main.rt`, `rattle/hosted/src/main.rt`, `rattle/interpret/src/main.rt`, `rattle/lines/src/main.rt`, `rattle/snek_runner/src/main.rt`, `rattle/corpus/{join,bench}/src/main.rt`, `rattle/boundary/src/{loose,lanes,numbers}.rt`, `rattle/flate/{src/cases.rt,flate_bench/src/main.rt}`, `rattle/moq_priority/src/{slab,track,priority}.rt`) — refusing `#![dialect(Rust)]` in any other `.rt` file.
2. **Enforce `quest.toml` cache soundness, actionable `just fix` hints, and `flake.lock` schema compatibility:**
   - In [`/scripts/quest_paths.py`](/scripts/quest_paths.py) (`--check`):
     - Fail closed if any `[tests.*]` task in [`/quest.toml`](/quest.toml) whose `run` (or referenced script) invokes host-stateful proof/cache commands (`snek prove`, `rattle/snek.sh`, `rattle/test_runner.sh`, `runner:: --ignored`, `~/.cache/snek`) omits `cache = false`, unless explicitly justified in a small opt-out list in `scripts/quest_paths.toml` (preventing PR `#813`-class host-cache leaks mechanically).
     - Update the drift failure message (`scripts/quest_paths.py:714`) to instruct `"Run \`just fix\` (or \`just quest-paths\`) to regenerate quest.toml"` so agents never guess nonexistent flags like `just quest-paths --check`.
   - Add a path-scoped fast gate in [`/quest.toml`](/quest.toml) (`paths = ["quest.toml", "flake.lock", "flake.nix"]`, `phase = "fast"`) that runs `nix build --no-link ".#checks.$(nix eval --raw --impure --expr builtins.currentSystem).quest"` so any `quest.toml` key unsupported by `flake.lock`'s pinned `quest` fails immediately without slowing unrelated PRs (preventing PR `#836`-class `nix flake check` breaks).
3. **Enforce public SMT crate counts and catch untracked docs in [`/docs/catalog.py`](/docs/catalog.py):**
   - Extend `COUNTS` (`docs/catalog.py:56-75`) to check [`/site/public/llms.txt`](/site/public/llms.txt) (`line 5`) and [`/site/public/index.html`](/site/public/index.html) (`line 319`), replacing their stale `"sixteen crates"` claims with the mechanically enforced covered crate counts (without adding unreleased `snek-v0.4.0` install commands, which belong to `m22`).
   - Drop the unchecked raw SMT item counts (`132,509` / `79,775`, already drifted after PR `#709`) from [`/docs/development.md`](/docs/development.md) (`line 55`) while keeping the mechanically checked crate/fixture counts (`54` crates, `four` MIR fixtures, `33` on wasm32), and update `docs/catalog.py:72`'s regex to match.
   - Update `docs/catalog.py --check` to detect untracked (non-gitignored) `docs/*.md`, `rattle/**/README.md`, and `quest/**/*.md` files via `git ls-files --others --exclude-standard` and fail with an actionable `"git add ... then run just docs"` error instead of silently ignoring them.
4. **Add falsifiable negative tests & verify (tested only):**
   - Add negative regression tests in [`/scripts/quest_paths_test.py`](/scripts/quest_paths_test.py) and [`/docs/catalog_test.py`](/docs/catalog_test.py) proving every new guard fails closed on a violating fixture (new shadow crate, new `#![dialect(Rust)]`, host-stateful task without `cache = false`, stale shrinking-allowlist entry, drifted `llms.txt`/`index.html` count, untracked doc file).
   - Run `just fix`, `just docs`, and `just ci`.

## Related

- [Tighten AGENTS.md and clean up Rattle/AnTT skills](/quest/m9/tighten-agents-md-and-rattle-skills.md) - deletes the prose rules that this quest replaces with mechanical guards
- [Publish website download links, install tabs, and getting-started docs](/quest/m22/website-downloads-and-getting-started.md) - later `snek-v0.4.0` rewrite of `site/public/index.html` and `site/public/llms.txt`
