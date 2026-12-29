# [M] Close snek_runner trust-boundary, extern-skip, and stdlib-integrity bypasses

## Goal

Eliminate four fail-open bypasses around the proven [`rattle/snek_runner`](/rattle/snek_runner) trust boundary so no crate can be silently skipped, published without a `Covers`-verified proof, checked against tampered stdlib files on disk, or downgraded via ambient environment variables:

1. **Delete `Host::without_images` silent skipping:** stop whole-repo `snek prove` / `snek prove --check` from dropping foreign-calling crates with exit `0`, and fix comment/identifier false positives in `declares_foreign`/`needs_image`.
2. **Bring `Claim::Answered` and `Claim::Tested` inside proven `Covers` checks:** require [`rattle/snek_standing`](/rattle/snek_standing) / [`rattle/snek_plan`](/rattle/snek_plan) to prove that `Print` consumed a `Covers`-verified `Claim::Proven` verdict before `keep_answers` writes `mir/rpkg.sha256`, and that `Claim::Tested` covers the library + harness.
3. **Verify unpacked `stdlib` contents and harden `toolchain::source()`:** verify a pinned `stdlib.manifest.sha256` inside the stdlib bundle on disk (in `snek_runner` and `snek cache verify`), reject symlinks in `rattle/snek_runner/src/job.rt::copy_out`, and apply the same git hardening (`-c core.hooksPath=/dev/null`, `.git/info/attributes`, `rev-parse HEAD == commit`) to `toolchain::source()` as `external::fetch()`.
4. **Replace ambient `SNEK_RUNNER` env overrides on x86-64 with fail-closed flags and surface ARM64 `[foreign]` status explicitly:** on x86-64 Linux (`is_native()`), replace ambient `SNEK_RUNNER=rust` with an explicit `--unsafe-rust-runner` bootstrap flag (isolated cache root, refuses `--write`/`--upload`, tagged unverified in text/JSON output) and replace ambient `SNEK_RUNNER=<path>` with an explicit `--runner <PATH>` flag (refusing `--write`/`--upload` on x86-64 unless verified against the pinned runner); keep ARM64 Linux's non-native Rust decider as the settled default (preserving `azure-arm` peer `just mir --upload` authority per [`quest/m19/README.md`](/quest/m19/README.md) and [`docs/proving.md`](/docs/proving.md)) while tagging ARM64 partial `[foreign]` checks explicitly in JSON/text output and naming unproved hosted runner outputs `snek_runner-unproved`.

Non-goals: deleting the Rust bootstrap path needed when editing the 6 `snek_runner` crates themselves, replacing `snek/src/plan.rs` with a single-planner `snek_runner` (concluded No-Go in PR [#650](https://github.com/kixel-ai/snek/pull/650)), or changing `checked/` per-marker caching (landed in PR [#651](https://github.com/kixel-ai/snek/pull/651)).

## Plan

Decided 2026-12-28 (maintainer, `/quest-plan`, PR `#659`):
- ✅ Delete `Host::without_images` silent skipping completely rather than logging louder warnings, and strip comments/strings plus check leading word boundaries in `snek/src/modules.rs` (keeping `rattle/snek_standing/src/foreign.rt`'s conservative over-approximation intact, fixing only its missing leading word-boundary check in `words.rt`) (rejected: leaving `without_images` as a warning; teaching `snek_standing` a full Rust lexer).
- ✅ Limit `--unsafe-rust-runner` cache isolation and `--write`/`--upload` refusal strictly to x86-64 Linux (`is_native()`, where the proven native runner is authoritative), keeping ARM64 Linux's settled non-native Rust decider trusted for peer `just mir --upload` (per [`quest/m19/README.md`](/quest/m19/README.md) and [`docs/proving.md`](/docs/proving.md)) and replacing ambient `SNEK_RUNNER=<path>` with an explicit `--runner <PATH>` CLI flag across all scripts/gates (rejected: blocking ARM64 `just mir --upload`; removing runner-path selection needed by the ARM64 runner gate; leaving ambient `SNEK_RUNNER=rust` able to silently bypass the proven runner on x86-64).
- ✅ Verify `stdlib` contents on disk via a `stdlib.manifest.sha256` embedded in the pinned `.tar.zst` bundle (hash-verified against `snek.toml`'s stdlib digest) instead of trusting unpacked files by directory suffix `/stdlib-<hash>`.

Implementation steps:

1. **Fail closed on undeclared foreign programs and fix `extern` scanning ([`snek/src/modules.rs`](/snek/src/modules.rs), [`snek/src/main.rs`](/snek/src/main.rs), [`snek/src/cmd/prove.rs`](/snek/src/cmd/prove.rs), [`rattle/snek_standing/src/words.rt`](/rattle/snek_standing/src/words.rt)):**
   - Remove the silent drop in `Host::without_images` (`snek/src/main.rs:680-690`): when whole-repo `snek prove` / `snek prove --check` finds a non-skipped program whose sources require a foreign image (`needs_image`) and whose `snek.toml` lacks `[foreign]`, fail closed (exit `1`) naming the offending crate and source file.
   - Update `snek/src/modules.rs` (`externs`/`needs_image`/`declares_foreign`) to strip `//` and `/* ... */` comments and string literals before scanning and require a non-identifier preceding byte (`!is_letter(prev)`) so `// no extern` or `is_extern` never triggers false positives.
   - Update `rattle/snek_standing/src/foreign.rt` / `words.rt` to check the preceding byte (`i == 0 || !is_letter(text[i - 1])`) while keeping its simple byte scan (proven conservative over-approximation for library standing).

2. **Extend proven `Covers` checks to `Claim::Answered` and `Claim::Tested` ([`rattle/snek_plan/src/covers.rt`](/rattle/snek_plan/src/covers.rt), [`rattle/snek_standing/src/standing.rt`](/rattle/snek_standing/src/standing.rt), [`rattle/snek_ledger/src/settle.rt`](/rattle/snek_ledger/src/settle.rt)):**
   - Require `Claim::Answered` to witness a `Covers`-verified `Claim::Proven` (or `Assumes`-verified `Claim::Conditional`) verdict whose `--mir` output digest equals the input of the `Print` step producing the package, returning `Standing::Wrong` if the planner wires `Print` to unproved MIR.
   - Require `Claim::Tested` to witness `Covers` on the library chain plus the test harness step so an unrelated or unproved binary cannot settle `Standing::Tested`.
   - Update `snek/src/ledger.rs` and `snek/src/runner.rs` to match, and add a tampered-planner test in [`snek/src/runner/test.rs`](/snek/src/runner/test.rs) confirming `snek_runner` rejects `Claim::Answered` wired to unproved MIR.

3. **Verify unpacked `stdlib` files, harden `toolchain::source()`, and guard `job::copy_out` ([`snek/src/toolchain.rs`](/snek/src/toolchain.rs), [`snek/src/store/verify.rs`](/snek/src/store/verify.rs), [`rattle/snek_runner/src/seal.rt`](/rattle/snek_runner/src/seal.rt), [`rattle/snek_runner/src/job.rt`](/rattle/snek_runner/src/job.rt)):**
   - Write a deterministic `stdlib.manifest.sha256` covering `rattle`, `checked_logic`, `crates/*.{theorem,contracts,rtb}`, and `logic/**` when building/unpacking the stdlib bundle (verified against the archive's SHA-256 at unpack time).
   - Verify `stdlib.manifest.sha256` in `snek_runner` (not just the directory suffix `/stdlib-<hash>` and `rattle` binary) and in `snek cache verify`.
   - Harden `toolchain::source()` (`snek/src/toolchain.rs:140-157`) to clone with `-c core.hooksPath=/dev/null`, install `.git/info/attributes` (`* -text`), and assert `git rev-parse HEAD == pins.commit` before removing `.git`.
   - Reject symlinks (`symlink_metadata().is_file()`) in [`rattle/snek_runner/src/job.rt`](/rattle/snek_runner/src/job.rt) `copy_out` (matching [`snek/src/sandbox.rs`](/snek/src/sandbox.rs)).

4. **Isolate the x86-64 Rust bootstrap override, replace `SNEK_RUNNER=<path>` with `--runner <PATH>`, and surface ARM64 `[foreign]` partial checks ([`snek/src/runner/setup.rs`](/snek/src/runner/setup.rs), [`snek/src/runner/status.rs`](/snek/src/runner/status.rs), [`snek/src/main.rs`](/snek/src/main.rs), [`snek/src/plan.rs`](/snek/src/plan.rs)):**
   - Remove silent ambient `SNEK_RUNNER=rust` and `SNEK_RUNNER=<path>` env-var dispatch in `snek/src/runner/setup.rs`:
     - On x86-64 Linux (`is_native()`), require an explicit `--unsafe-rust-runner` CLI flag to opt out of the proven native runner; that opt-out routes steps to an isolated `~/.cache/snek/unsafe-rust-runner/` cache root, refuses `--write` and `--upload`, and marks text/JSON output as `unverified (x86-64 rust override)`.
     - On ARM64 Linux (`!is_native()`), preserve the settled non-native Rust decider as the default (retaining full peer `just mir --upload` authority per `quest/m19/README.md`).
     - Replace `SNEK_RUNNER=<path>` with an explicit `--runner <PATH>` CLI flag (keeping ELF machine validation, and on x86-64 refusing `--write`/`--upload` when `--runner` differs from the pinned runner's digest), updating **every `SNEK_RUNNER` use that `rg SNEK_RUNNER` finds** across the repository (including [`quest.toml`](/quest.toml), [`just/core.just`](/just/core.just), [`snek/scale.py`](/snek/scale.py) + [`snek/src/main.rs`](/snek/src/main.rs), [`snek/tests/artifacts.py`](/snek/tests/artifacts.py), [`rattle/test_runner.sh`](/rattle/test_runner.sh), [`snek/src/runner/setup.rs`](/snek/src/runner/setup.rs)'s internal bootstrap, [`rattle/test.sh`](/rattle/test.sh), [`rattle/test_external.sh`](/rattle/test_external.sh), [`snek/tests/standalone.sh`](/snek/tests/standalone.sh), and [`rattle/snek_runner/README.md`](/rattle/snek_runner/README.md)). For the `#[ignore]`d `cargo test` runner tests invoked in `quest.toml:201` (which cannot take a `snek` CLI `--runner` flag), read the runner path from a test-only env var (e.g., `SNEK_TEST_RUNNER`) compiled only under `#[cfg(test)]`.
   - On ARM64 Linux (`!is_native()`), keep [`docs/proving.md`](/docs/proving.md#the-arm64-bundle)'s documented partial `[foreign]` check passing `snek prove --check` (without breaking ARM64 CI), while adding an explicit `foreign_image_unchecked: true` field in JSON output and an explicit summary warning so callers cannot mistake a partial ARM64 check for a verified x86-64 image verdict.
   - Emit unproved `snek prove --executable snek_runner` outputs as `.tmp/proofs/snek_runner-unproved` so an unproved runner binary is never indistinguishable from a proved one.
   - Remove the unsealed Rust-only `runner/status.rs` cache bypass (or bind `status` replay strictly to verified `snek_runner` verdicts on x86-64).

5. **Verification (proven vs tested):**
   - **Proven:** Re-prove `rattle/snek_plan`, `rattle/snek_standing`, `rattle/snek_ledger`, and `rattle/snek_runner` with pinned Rattle (`just mir snek_runner` / `just prove`), preserving `nothing_is_stale`, `nothing_else_is_read`, and the new `Covers` postconditions for `Answered`/`Tested`.
   - **Tested only:** Add regression tests in [`snek/src/runner/test.rs`](/snek/src/runner/test.rs), [`snek/src/modules/test.rs`](/snek/src/modules/test.rs), and [`rattle/test_runner.sh`](/rattle/test_runner.sh) covering: (a) comment/identifier containing `extern` vs real undeclared `extern "C"` failing closed, (b) tampered `Claim::Answered` wired to unproved MIR rejected by `snek_runner`, (c) tampered `stdlib/checked_logic` or `*.theorem` rejected by `snek_runner` and `snek cache verify`, (d) x86-64 `--unsafe-rust-runner` and custom `--runner <PATH>` refusing `--write`/`--upload` and isolating cache while ARM64 default proving + `quest.toml` `--runner` gate keep passing, and (e) ARM64 `[foreign]` `prove --check` reporting `foreign_image_unchecked: true` in JSON output. Run `just ci`.

## Related

- [Lock confinement and panic-freedom with Allows.antt and Guarantee.antt on permanent crates](/quest/m12/allows-and-guarantee-permanent-crates.md) - adds `Allows.antt` to the 6 kernel crates and `Guarantee.antt` to four of their binaries (`snek_ledger`, `snek_plan`, `snek_schedule`, `snek_standing`)

## Hosts

- linux - proves `snek_plan`, `snek_standing`, `snek_ledger`, and `snek_runner`, and runs `rattle/test_runner.sh`
- x86_64
- aarch64
