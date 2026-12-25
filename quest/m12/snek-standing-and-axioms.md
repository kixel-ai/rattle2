# [M] Harden snek_standing (extern "Rattle", comment lexing) and snek_builds axiom check

## Goal

Ensure `snek_standing` and Rust `snek` never report standalone libraries with unlinked `extern "Rattle"` declarations as unconditionally `Proven`, replace naive `//` comment stripping with string/comment-aware lexing so string literals cannot hide `mod` declarations, and eliminate the bash process-substitution exit-code swallow in `rattle/snek_builds/src/foreign.rt`'s axiom diff check.

Non-goals: replacing `snek` with native `snek-runner` (owned by [`snek-native-rattle.md`](/quest/m12/snek-native-rattle.md)) or introducing a third standing variant separate from conditional/foreign standing.

## Plan

Culprit PRs: [PR #315](https://github.com/kixel-ai/rattle2/pull/315) (`rattle/snek_standing`) and [PR #274](https://github.com/kixel-ai/rattle2/pull/274) (`rattle/snek_builds`).

Decided 2026-12-25: ✅ mark standalone libraries with `extern "Rattle"` as non-`Proven` (`is_foreign` / conditional) until a final program verdict links proved `#[unsafe(defines(...))]` bodies — and keep them conditional when `[c] imports` substitutes C implementations (rejected: adding a separate `Unlinked` standing variant; doc-only change).

- **Treat `extern "Rattle"` as conditional on standalone libraries:**
  - Upstream `THREAT_MODEL_DETAILS.md:266` notes that a library's proof assumes unlinked `extern "Rattle"` contracts, which may be unsatisfiable.
  - Update [`rattle/snek_standing/src/foreign.rt`](/rattle/snek_standing/src/foreign.rt) (and its AnTT specs/proofs) plus [`snek/src/modules.rs`](/snek/src/modules.rs) so `extern "Rattle"` no longer bypasses `declares_foreign` for standalone libraries (e.g., `c_abi_raw`, `cpython_raw`).
  - Ensure final program verdicts that link proved Rattle `#[unsafe(defines(...))]` bodies (with no remaining foreign/C axioms) still settle cleanly as `Proven`, while programs using `[c] imports` or external ABIs remain `Conditional` with checked `.axioms`.
- **Lex strings and comments before scanning for `mod` / file mentions:**
  - Replace the naive line-splitting on `//` in [`rattle/snek_standing/src/modules.rt`](/rattle/snek_standing/src/modules.rt) (with AnTT specs/proofs) and [`snek/src/modules.rs`](/snek/src/modules.rs) with a scanner that tracks normal string literals (`"..."` with `\"` escapes), raw string literals (`r#"..."#`), char literals, `//` line comments, and nested `/* ... */` block comments so `"https://..."` never hides a subsequent `mod foo;` on the same line.
  - Keep linear-time `O(N)` scanning (preserving `snek_standing` scaling for 500+ crates) and parity between Rattle `snek_standing` and Rust `snek`.
- **Eliminate process-substitution exit-code swallow in `snek_builds` `COMPARE`:**
  - In [`rattle/snek_builds/src/foreign.rt`](/rattle/snek_builds/src/foreign.rt) (and its AnTT specs/proofs), ensure `COMPARE` verifies `test -f "$1" || exit 1;` and does not discard `grep`'s exit status via bash `<(...)` (which `set -euo pipefail` ignores — causing missing `$1` + empty `$2` to exit `0`).
- **Proven vs tested & verification:**
  - **Proven** by Rattle (64-bit MIR): updated `snek_standing` and `snek_builds` specs/proofs; run `just mir --upload snek_standing` and `just mir --upload snek_builds` (plus any dependent programs with stale MIR).
  - **Tested only:** Rust `snek` parity (`snek/src/modules.rs`), shell execution of `COMPARE`, and regression tests covering `c_abi_raw`/`cpython_raw` standing, `"https://..."; mod hidden;`, nested block comments, and missing `$1` with empty `$2` failing `COMPARE`.
  - Run `just ci` on x86-64 Linux.

## Related

- [Move snek's proof kernel to a native Rattle runner](/quest/m12/snek-native-rattle.md) - consumes `snek_standing` and `snek_builds` in `snek-runner`

## Hosts

- linux - Rattle proofs only run on x86-64 Linux
- x86_64
