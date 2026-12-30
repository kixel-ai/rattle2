# [S] Replace deny-list hashing with an explicit Rattle-input allow-list

## Goal

Replace the brittle `is_other` and `is_of_cargo` deny-lists in [`snek/src/repo.rs`](/snek/src/repo.rs), [`snek/src/external.rs`](/snek/src/external.rs), [`mir2rs/src/config.rs`](/mir2rs/src/config.rs), and proven [`rattle/snek_runner/src/disk.rt`](/rattle/snek_runner/src/disk.rt) with one explicit Rattle-input allow-list so `mir/sources.sha256` and Rattle proof steps hash and stage only real proof/MIR inputs (`src/**/*.rt`, `{specs,lemmas,proofs}/**/*.antt`, `stand-ins.axioms`, and declared non-`mir/` `[oracle].answers`) — never `LICENSE-MIT`, `LICENSE-APACHE`, `fuzz/`, `tests/`, test streams, or Rust-only fixtures nested inside `src/`.

Non-goals: changing root `snek.toml`'s `crates-dir` schema, discovering crates across multiple roots, normalizing hyphenated directory names, or isolating `ForTests.antt` (tracked in [`multi-root-and-hyphenated-crates.md`](/quest/m9/multi-root-and-hyphenated-crates.md) and [`isolate-for-tests-proofs.md`](/quest/m9/isolate-for-tests-proofs.md)).

## Plan

Decided 2026-12-30 (maintainer, `/quest-import` for [`#761`](https://github.com/kixel-ai/snek/issues/761)):
- ✅ Use explicit Rattle-input allow-list hashing in `mir/sources.sha256` alongside matching updates to proven `rattle/snek_runner`, retiring `moq-dev/kodecs`'s `just/rattle.py` staging filter (rejected: keeping the brittle deny-list or `just/rattle.py`).

Verified baseline on `main`:
- `Sources::lines` ([`snek/src/repo.rs:840-868`](/snek/src/repo.rs#L840-L868)) already uses an allow-list for dependency crates (`own != folder`), but uses an `is_other` deny-list for the target program crate (`own == folder`). That deny-list misses `LICENSE-MIT` (already leaked into `rattle/av1_sequence/mir/sources.sha256` and `rattle/kodecs_h264/mir/sources.sha256`), `LICENSE-APACHE`, `fuzz/`, `tests/data/*`, and Rust test streams.
- `Repo::read` ([`snek/src/repo.rs:383-436`](/snek/src/repo.rs#L383-L436)), `external::Tree::files` ([`snek/src/external.rs:97-120`](/snek/src/external.rs#L97-L120)), and `rattle/snek_runner/src/disk.rt` ([`L42-L98`](/rattle/snek_runner/src/disk.rt#L42-L98)) currently take every file under `PARTS = ["src", "specs", "lemmas", "proofs"]` except `is_of_cargo`. Real downstream Cargo+Rattle crates in `moq-dev/kodecs` (e.g. `kodecs-rtmp/src/fuzz/captures/*.bin`, `kodecs-srt/src/fuzz/captures/*.bin`, `kodecs-opus/src/safe/test/comb.txt`) store Rust-only fixtures inside `src/`, which Rattle never reads.
- Across all ~300 crates in `rattle/`, 100% of files under `src/` are `.rt` and 100% of files under `specs/`, `lemmas/`, and `proofs/` are `.antt`. Across all 86 committed `rattle/**/mir/sources.sha256` files, the only non-`PARTS` entries are `stand-ins.axioms` (`boundary`, `kuic_connection`, `kuic_endpoint`, `moq_quic_checks`), declared non-`mir/` `[oracle].answers` (`rattle/flate/frames.txt`, `rattle/moq_json/moq.txt`), and the two leaked `LICENSE-MIT` entries (`av1_sequence`, `kodecs_h264`). `imports.axioms` and `[c].sources` are verified live by `snek c`/`snek prove` rather than hashed into `mir/sources.sha256`, and `[foreign]` crates (`snek_runner`, `native_ffi`) have no `mir/sources.sha256`.

Implementation steps:

1. **Define one canonical Rattle-part allow-list predicate (`is_rattle_part`):**
   - Add a pure helper `is_rattle_part(part: &str) -> bool` (in [`snek-manifest/src/lib.rs`](/snek-manifest/src/lib.rs) so `snek` and `mir2rs` share the exact rule):
     - `part.starts_with("src/") && part.ends_with(".rt")`, OR
     - `(part.starts_with("specs/") || part.starts_with("lemmas/") || part.starts_with("proofs/")) && part.ends_with(".antt")`.
   - Delete `is_of_cargo` ([`snek/src/repo.rs:937`](/snek/src/repo.rs#L937)) and its duplicate in [`rattle/snek_runner/src/disk.rt:94`](/rattle/snek_runner/src/disk.rt#L94); `*.rs`, `Cargo.toml`, `Cargo.lock`, `src/generated/{snek.toml,manifest.sha256}`, `src/fuzz/captures/*.bin`, and `src/safe/test/*.txt` are excluded automatically without a deny-list.

2. **Switch crate readers and `Sources::lines` to the explicit allow-list:**
   - In [`snek/src/repo.rs`](/snek/src/repo.rs):
     - Update `Repo::read` ([`L383-L436`](/snek/src/repo.rs#L383-L436)) so both disk walks and `written`/`brought` paths include only `is_rattle_part(path)` (reading `src/**/*.rt` into `sources`).
     - Update `Sources::of_program` ([`L895-L904`](/snek/src/repo.rs#L895-L904)) to read only `src/**/*.rt` files so large non-`.rt` fixtures inside `src/` are never read into memory.
     - Replace `is_other` in `Sources::lines` ([`L840-L868`](/snek/src/repo.rs#L840-L868)) with an explicit allow-list:
       - For dependency crates (`own != folder`): `is_rattle_part(part) && !of_program.is_some_and(|it| it.contains(part))`.
       - For the target program crate (`own == folder`): `is_rattle_part(part)` OR `part == rattle_lower::stand_ins::AXIOMS` (`"stand-ins.axioms"`) OR `manifest.oracle(own).and_then(|it| it.answers.as_deref()) == Some(part) && !is_below(part, "mir")`.
   - In [`snek/src/external.rs:97-120`](/snek/src/external.rs#L97-L120): update `Tree::files` to filter with `is_rattle_part(inside)` instead of `PARTS` + `is_of_cargo`.
   - In [`mir2rs/src/config.rs:277-297`](/mir2rs/src/config.rs#L277-L297): tighten `check_new_sources` to match `is_rattle_part` (checking `.rt` under `src/` and `.antt` under `specs/`/`lemmas/`/`proofs/`) so non-Rattle files under `PARTS` never trigger spurious unlisted-source failures.

3. **Mirror `is_rattle_part` in proven [`rattle/snek_runner/src/disk.rt`](/rattle/snek_runner/src/disk.rt) and re-prove:**
   - Replace `is_of_cargo` ([`L52,L94-L98`](/rattle/snek_runner/src/disk.rt#L52)) with `is_rattle_part(path)` (`src/` -> `.rt`; `specs/`/`lemmas/`/`proofs/` -> `.antt`) so `snek_runner` reads the exact same `Crate.files` set as `Repo::read`.
   - Update [`snek/src/runner/test.rs:14-28,172-186`](/snek/src/runner/test.rs#L14-L28): replace dummy `low/src/spare.txt` and `top/src/spare.txt` with valid empty/comment-only `low/lemmas/Spare.antt` and `top/lemmas/Spare.antt` so the lying-planner tests still exercise omitted library/program files and misclassified `of_program` files while Rattle succeeds.
   - Re-prove `snek_runner` (`just toolchain` / `just prove snek_runner`) and run `rattle/test_runner.sh`.

4. **Refresh the two affected committed `mir/sources.sha256` records and update tests:**
   - Run `just mir --upload av1_sequence kodecs_h264` to drop the leaked `LICENSE-MIT` lines from their committed `mir/sources.sha256` (no other crate in `rattle/` changes).
   - Update `a_source_that_is_gone_is_never_skipped` in [`snek/src/repo/test.rs:572-590`](/snek/src/repo/test.rs#L572-L590) to use an allow-listed target-crate input (e.g. `rattle/p/stand-ins.axioms` or a declared `[oracle].answers` file) instead of undeclared `rattle/p/gone.txt`.
   - Add regression tests in [`snek/src/repo/test.rs`](/snek/src/repo/test.rs) and [`mir2rs/src/config/test.rs`](/mir2rs/src/config/test.rs) proving that adding or editing `LICENSE-MIT`, `LICENSE-APACHE`, `fuzz/Cargo.toml`, `tests/data/sample.h265`, `src/fuzz/captures/capture.bin`, `src/safe/test/comb.txt`, `README.md`, `imports.axioms`, or `foo.c` leaves `mir/sources.sha256` and `Crate.files` byte-identical, while editing `src/*.rt`, `{specs,lemmas,proofs}/*.antt`, `stand-ins.axioms`, or a declared non-`mir/` `[oracle].answers` file changes `mir/sources.sha256`.

5. **Verification (proven vs tested):**
   - **Proven (64-bit Rattle MIR):** re-proved `rattle/snek_runner` (UB-freedom conditional on the six C axioms in [`rattle/snek_runner/snek_runner.verdict.axioms`](/rattle/snek_runner/snek_runner.verdict.axioms)) and re-proved `rattle/av1_sequence` and `rattle/kodecs_h264` via `just mir --upload av1_sequence kodecs_h264`.
   - **Tested only:** allow-list positive/negative unit tests in `snek` and `mir2rs`, `rattle/test_runner.sh`, `snek/tests/standalone.sh`, and `just ci`.

## Related

- [#761](https://github.com/kixel-ai/snek/issues/761) - parent issue (owned by [`multi-root-and-hyphenated-crates.md`](/quest/m9/multi-root-and-hyphenated-crates.md))
- [Support multi-root crates patterns and hyphenated directories](/quest/m9/multi-root-and-hyphenated-crates.md) - builds on this allow-list to support multi-root mixed Cargo+Rattle layouts
- [Isolate ForTests.antt from production proofs and mir/sources.sha256](/quest/m9/isolate-for-tests-proofs.md) - both touch `Sources::lines` and `snek/src/repo.rs`

## Hosts

- linux
- x86_64 - proves `snek_runner`, `av1_sequence`, and `kodecs_h264`, runs `rattle/test_runner.sh`, and runs `just ci`
- aarch64 - verifies ARM64 parity and `just ci`
