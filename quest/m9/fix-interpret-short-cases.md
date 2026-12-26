# [S] Fix interpret.sh split failure on cases under 32 bytes

## Goal

[`rattle/interpret.sh`](/rattle/interpret.sh) handles empty and short (`< 32`-byte) `cases.txt` inputs without coreutils `split` failing with `output file suffixes exhausted`, covered by unit tests in [`snek/src/cores/test.rs`](/snek/src/cores/test.rs), with all affected Rattle program MIR hashes refreshed and uploaded — resolving [#396](https://github.com/kixel-ai/rattle2/issues/396).

Non-goals: changing Rattle's interpreter wire format or `snek`'s step-key schema.

## Plan

Decided 2026-12-26: ✅ fix `rattle/interpret.sh` directly now and pay the one-time interpreter re-run and MIR hash upload across all 71 Rattle programs rather than deferring behind a `Waiting` gate (rejected: deferring to an indefinite future interpreter cache invalidation; closing and keeping `keep`-case padding workarounds).

- **Fix [`rattle/interpret.sh`](/rattle/interpret.sh):**
  - Replace `split -n l/32 "$3" "$work/part."` (line 20), which fails under GNU coreutils 9.12 with `split: output file suffixes exhausted` when the non-empty input has fewer than 32 bytes.
  - Guard empty files up front (`[ -s "$3" ] || exit 0` — avoiding 32 empty interpreter invocations as well), count lines safely (accounting for inputs with or without a trailing newline), compute `per=$(( (lines + 31) / 32 ))`, and split with `split -l "$per" "$3" "$work/part."` so at most 32 non-empty chunks are created (always within 2-letter `part.??` suffixes and preserving exact `cat "$work"/part.??.answers` ordering). Keep `shellcheck` clean (`just lint`).
- **Regression tests ([`snek/src/cores/test.rs`](/snek/src/cores/test.rs)):**
  - Add unit tests exercising `rattle/interpret.sh` on: (a) the `#396` 16-byte / 3-line repro (`1f\n7e\n00121c0e10\n`), (b) a single short line (`00\n`), (c) a 0-byte empty file, and (d) `> 32` lines (existing 64-line coverage), verifying exact output ordering and complete core-token return on descriptor 5.
- **Check `aac_dsp_spike` workaround:**
  - Inspect whether any `keep` cases in `rattle/aac_dsp_spike` were added solely for `#396` (PR `#362`); leave recorded cases intact unless clearly redundant and safe to trim during the same MIR upload.
- **Refresh MIR and verify:**
  - Because `rattle/interpret.sh` is hashed into `mir/sources.sha256` across 71 Rattle programs ([`snek/src/plan.rs`](/snek/src/plan.rs), [`rattle/snek_builds/src/programs.rt`](/rattle/snek_builds/src/programs.rt)) and bundled into `snek` ([`snek/build.rs`](/snek/build.rs), [`snek/package.nix`](/snek/package.nix)), run `cargo test -p snek`, refresh and upload all affected MIR hashes with `just mir --upload` on `x86_64` Linux, and run `just ci`.
  - **Trust base:** Rattle proves 64-bit MIR; `rattle/interpret.sh` and `snek`'s interpreter replay are tested only (changing `interpret.sh` re-runs only `Answers` steps, leaving proven verdicts intact).

## Closes

- [interpret.sh: a function whose cases take under 32 bytes fails, as split runs out of suffixes](https://github.com/kixel-ai/rattle2/issues/396)

## Hosts

- linux - refreshing and uploading the 71 affected program MIR hashes requires `x86_64` Linux
- x86_64
