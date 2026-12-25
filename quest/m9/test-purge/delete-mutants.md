# [M] Delete all mutant/planted runners, fault hooks, and planted CI gates

## Goal

Remove every mutant/planted runner, `plant!`/`Mistake` fault hook, and planted CI gate across `rattle2` and drop the mutant-runner clause from [`AGENTS.md`](/AGENTS.md), reclaiming ~75+ task-wall hours (~27% of CI wall) and ~129+ CPU-hours (~28% of CI CPU) per 4 days across the fleet plus ~5,200 LoC across 60+ files without weakening Rattle's proofs or real differential/sanitizer/refusal tests.

Non-goals: removing real differential parity (`just parity`, `interpreter.rs`, `snek-ffi/test.sh` normal replays, `mir2llvm` `check` non-planted runs, `mir2js` `cargo test`), refusal tests (`refuse.rs`), ASan/TSan/Miri checks, `klaw` protocol liveness negative controls, or `wasm2lean/` (owned by [`delete-wasm2lean`](/quest/m12/delete-wasm2lean.md)).

## Plan

Decided 2026-12-25: ✅ delete all mutant/planted runners, `plant!`/`Mistake` fault hooks, and planted CI gates across the repo and drop the "see that check fail on a deliberately broken translator" clause from [`AGENTS.md`](/AGENTS.md), superseding open PR [`#294`](https://github.com/kixel-ai/rattle2/pull/294)'s `quest/m13/unified-fault-scope.md` (rejected: keeping 1 fast smoke mutant per backend; unifying fault hooks under `unified-fault-scope.md`).

- **Remove planted CI gates and recipes ([`quest.toml`](/quest.toml), [`justfile`](/justfile)):**
  - Delete `[tests.planted]`, `[tests.snek-ffi-planted]`, `[tests.snek-ffi-python-planted]`, and `[tests.cpython-bugs]` from [`quest.toml`](/quest.toml).
  - Remove `mir2js/tests/planted.py` from `[tests.mir2js]` (keeping `cargo test -p mir2js`).
  - Update `[tests.mir2llvm]` comments and remove planted jobs from `mir2llvm/tests/check.rs` (keeping normal `mir2llvm` replay, ABI, packaging, line-info, and sanitizer checks).
  - Remove obsolete planted recipes from [`justfile`](/justfile) (`snek/planted.py`, `cpython-bugs`, `mir2wasm` bugs, `ffi/planted.sh`, `snek-ffi/planted.sh`, `snek-ffi/python/planted.sh`).
- **Delete mutant/planted runners and scripts:**
  - Delete [`mir2rs/tests/planted.py`](/mir2rs/tests/planted.py), [`mir2rs/tests/planted.txt`](/mir2rs/tests/planted.txt), [`mir2js/tests/planted.py`](/mir2js/tests/planted.py), [`snek/planted.py`](/snek/planted.py), [`snek/replay.py`](/snek/replay.py), [`snek/tests/planted.rs`](/snek/tests/planted.rs), [`snek/src/tester/mistakes.rs`](/snek/src/tester/mistakes.rs), [`ffi/planted.sh`](/ffi/planted.sh), [`snek-ffi/planted.sh`](/snek-ffi/planted.sh), [`snek-ffi/python/planted.sh`](/snek-ffi/python/planted.sh), [`rattle/cpython_bytes/bugs.py`](/rattle/cpython_bytes/bugs.py), and [`rattle/mir2wasm/bugs.py`](/rattle/mir2wasm/bugs.py).
  - Remove the `PLANTED` mutation loop from [`rattle/mir2wasm/tests/run.py`](/rattle/mir2wasm/tests/run.py) (keeping normal multi-engine differential comparison) and the `for mistake in leak double double-moved` planted-failure loop from [`snek-ffi/test.sh`](/snek-ffi/test.sh) (keeping real ASan/LSan execution of `handles.*`, `messages.*`, C/C++/Go replays, and symbol-coverage checks; drop `GO_MISTAKE` / `MIR2RS_PLANTED` wiring in `snek-ffi/test.sh` and `snek-ffi/go/`).
- **Strip production fault hooks and `planted` Cargo features:**
  - Delete [`rattle-ir/src/planted.rs`](/rattle-ir/src/planted.rs), [`mir2rs/src/planted.rs`](/mir2rs/src/planted.rs), [`mir2js/src/planted.rs`](/mir2js/src/planted.rs), and `enum Mistake` / `plant!` from [`mir2llvm/src/lib.rs`](/mir2llvm/src/lib.rs) and [`mir2llvm/src/emit.rs`](/mir2llvm/src/emit.rs).
  - Remove the `planted` Cargo feature and all `plant!` / `#[cfg(feature = "planted")]` / `MIR2RS_PLANTED` / `MIR2JS_PLANTED` hooks from `rattle-ir`, `mir2rs`, `mir2js`, `mir2llvm`, `snek-ffi`, and `snek-ffi/replay/build.rs`.
  - Remove `--mistakes` from `snek` ([`snek/src/tester.rs`](/snek/src/tester.rs), `snek/src/tester/mistakes.rs`) and `MISTAKES` / `mir2rs/tests/planted.txt` from [`snek/src/testing/workspace.rs`](/snek/src/testing/workspace.rs) and its tests.
  - Remove planted checks from [`mir2llvm/tests/check.rs`](/mir2llvm/tests/check.rs), [`mir2llvm/tests/kit/lines.rs`](/mir2llvm/tests/kit/lines.rs), [`mir2llvm/tests/kit/platforms.rs`](/mir2llvm/tests/kit/platforms.rs), and [`mir2llvm/examples/emit.rs`](/mir2llvm/examples/emit.rs) (updating [`mir2llvm/bench/bench.py`](/mir2llvm/bench/bench.py) to drop the unproved `--mistake no-alias` row or replace it with a plain benchmark flag without `Mistake`).
- **Update rules, skills, and documentation ([`AGENTS.md`](/AGENTS.md), [`.agents/skills/rattle/SKILL.md`](/.agents/skills/rattle/SKILL.md), [`README.md`](/README.md)):**
  - Remove `, and see that check fail on a deliberately broken translator` from [`AGENTS.md`](/AGENTS.md) so agent rules match the repo's actual verification policy (relying on Rattle's MIR proofs, differential parity, refusal tests, sanitizers, and `mir2llvm` translation validation rather than mutant runners).
  - Update [`.agents/skills/rattle/SKILL.md`](/.agents/skills/rattle/SKILL.md) (line 26) to drop the `(keep translator negative tests such as mir2rs/tests/planted.py)` clause so the required Rattle skill no longer contradicts [`AGENTS.md`](/AGENTS.md).
  - Remove stale planted-runner references from [`README.md`](/README.md) while keeping the explicit proven (Rattle 64-bit MIR) vs. tested (`mir2rs`, `mir2js`, `mir2llvm`, `snek-ffi`) boundary clear.
- **Verification (tested, not proven):**
  - Confirm `rg --hidden --glob '!.git' "plant!|planted\.py|planted\.sh|planted\.txt|enum Mistake|MIR2RS_PLANTED|MIR2JS_PLANTED"` has zero hits outside `wasm2lean/` (retired separately) and historical quest commentary.
  - Run `just ci` via `quest gate` and verify every remaining gate passes cleanly (`prove`, `clippy`, `tools`, `mir2llvm`, `mir2js`, `snek-ffi`, `snek-ffi-c`, `snek-ffi-libraries`, `snek-ffi-python`, `crates`, `emit`, `native`, `ffi`, `quest-check`).

## Closes

- [snek-ffi's planted mistakes are tested as one step](https://github.com/kixel-ai/rattle2/issues/280)

## Related

- [Retire kodecs_h265 and rbsp shadow ports after kodecs graduation](/quest/m9/graduate/retire-kodecs-h265.md) - no longer needs `mir2rs/tests/planted.txt` migration
- [Delete wasm2lean and fix README provenance](/quest/m12/delete-wasm2lean.md) - retires `wasm2lean/leaves.sh` separately

## Hosts

- linux - full `just ci` verification (`prove`, `mir2llvm`, `snek-ffi`, `mir2js`, `crates`) runs on x86-64 Linux
- x86_64
