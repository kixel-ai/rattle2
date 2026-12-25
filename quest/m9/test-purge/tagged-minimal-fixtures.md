# [L] Replace Cartesian recorded fixtures with single target-tagged minimal files

## Goal

Eliminate the ~280k-line (~22.8 MB, 60% of test LoC) recorded-fixture duplication across `rattle/*/mir/cases.txt`, Cartesian `rattle/*/mir/*_cases.txt`, verbatim `moq.txt`/`kodecs.txt` copies, and duplicate `generated/*/tests/{moq,kodecs}.rs` replays by moving to one compact target-tagged fixture file per crate (`<fn> <hex> [<oracle_answer>]`) trimmed to coverage-minimal `record/chosen` vectors plus explicit edge cases (~30–80 cases/fn), verified against Rattle's interpreter during `just mir`.

Non-goals: deleting any `parity/*` harness or `just parity` / `just drift` oracle check (required by `moq-dev/kodecs` and `moq-dev/moq` until graduation), weakening branch coverage on translated crates, or changing `rattle/` proofs.

## Plan

Decided 2026-12-25: ✅ store one target-tagged fixture file per crate (`<fn> <hex> [<oracle_answer>]`) trimmed to coverage-minimal `record/chosen` vectors plus explicit edge cases (~30–80/fn), dropping `mir/cases.txt`, Cartesian `mir/*_cases.txt`, and duplicate `generated/*/tests/{moq,kodecs}.rs` while checking `Rattle interpreter == oracle answer` during `just mir` (rejected: keeping all existing `moq.txt`/`kodecs.txt` lines; leaving fixtures untouched).

- **Target-tagged interpreter recording ([`snek/src/plan.rs`](/snek/src/plan.rs), [`rattle/interpret.sh`](/rattle/interpret.sh), [`record/`](/record)):**
  - Change `snek/src/plan.rs` (where `/proofs/cases.txt` is fed identically to every interpreted function in a crate, producing 188,641 Cartesian calls/target across 200 `mir/*_cases.txt` files) and `rattle/interpret.sh` so each interpreted function only evaluates lines tagged for that function (or shared lines for single-function crates).
  - For crates with `[oracle]` (`moq.txt` / `kodecs.txt`), have `just record` emit one target-tagged minimal fixture (`<fn> <hex> <answer>`), and have `just mir` / `snek prove --check` verify that Rattle's interpreter returns `<answer>` for every oracle-tagged line (failing loudly on any mismatch) instead of maintaining separate `mir/cases.txt` and `mir/*_cases.txt` duplicates. For non-oracle crates and interpreter-only functions inside oracle crates (such as `moq_wire::message_cases`), persist the Rattle interpreter's expected `<answer>` on those tagged rows in the same file so hosts without Rattle replay every interpreted function cleanly.
  - For non-oracle crates sharing identical generic corpora (currently 14 byte-identical 203-line copies and 7 byte-identical 462-line copies of `mir/cases.txt`), reference one canonical shared [`rattle/record/cases.txt`](/rattle/record) instead of duplicating per-crate copies.
- **Trim fixtures to coverage-minimal sets (~30–80 cases/fn):**
  - Minimize every crate's tagged fixture using `record/chosen` branch/line coverage selection plus explicit boundary/fuzz-regression edge cases (~30–80 vectors per function, reducing ~188.6k Cartesian calls/target to ~2–5k real calls/target and cutting ~250k fixture LoC), checking that MIR/Rust branch coverage does not drop relative to the pre-trim corpus.
- **Delete duplicate `generated/*/tests/{moq,kodecs}.rs` replays while preserving unique tests:**
  - Delete the 19 `generated/*/tests/{moq,kodecs}.rs` replay loops (`real_crates_agree`) that re-execute the exact same hex inputs already verified by `generated/*/tests/interpreter.rs` against the same answers.
  - Explicitly audit each file before deleting and **preserve every unique non-replay test** by moving it into `interpreter.rs` or a focused test module (for example `moq_wire::values_cross`, `moq_wire::a_datagram_is_whole`, `moq_wire::messages_come_back`, and any crate-specific round-trip/API checks).
  - Update fixture readers in `generated/*/tests/interpreter.rs`, `generated/*/tests/miri/` (dropping index lists that are now redundant once each minimal fixture runs directly in Miri), [`snek/src/measure.rs`](/snek/src/measure.rs) (`just bench` loader/driver), [`rattle/mir2wasm/tests/programs.py`](/rattle/mir2wasm/tests/programs.py) & [`rattle/mir2wasm/tests/run.py`](/rattle/mir2wasm/tests/run.py), `mir2js`, `mir2llvm`, `snek-ffi`, `ffi/test.sh`, and [`quest.toml`](/quest.toml) path globs.
- **Verification & explicit trust base:**
  - Re-run `just mir` on affected crates, verify `just ci` and `just parity` pass on every oracle crate (`parity/net`, `parity/kodecs`, `parity/mux`, `parity/auth`, etc.), and report before/after fixture file count, LoC, MB, and `just miri` / `crates` timing.
  - Rattle proves all MIR functions on 64-bit; `just mir`'s `interpreter == oracle` check, generated replay tests, and `just parity` are **tested** only.

## Related

- [Streamline just mir, drop committed stdlib32 program list, tighten CI, and finish Miri case lists](/quest/m9/velocity/mir-ci-and-stdlib32.md) - owns `#223` Miri index lists; minimal fixtures shrink the same recorded files so Miri runs fast without scanning 268 KB files
- [Retire kodecs_h265 and rbsp shadow ports after kodecs graduation](/quest/m9/graduate/retire-kodecs-h265.md) - relies on `parity/kodecs` and unique `kodecs_h265`/`rbsp` regression vectors staying intact until graduation
- [Materialize plain generated Rust into crates.io tarballs](/quest/m9/graduate/crates-io-materialize.md) - excludes test-only fixtures from published `.crate` tarballs

## Hosts

- linux - `just mir` interpreter verification and fixture re-recording require x86-64 Linux
- x86_64
