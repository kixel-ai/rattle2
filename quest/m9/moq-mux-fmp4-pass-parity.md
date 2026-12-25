# [S] Pin and resolve moq_mux_fmp4 pass-target parity divergence on init segments

## Goal

Reproduce deterministically the `pass` target divergence in [`parity/mux`](/parity/mux) where [`rattle/moq_mux_fmp4`](/rattle/moq_mux_fmp4) rewrites an fMP4 init segment that upstream `moq-mux` refuses (ending in `1515ff`), pin that exact input as a permanent regression case so it never depends on a 24-thread PRNG seed, and either align `rattle/moq_mux_fmp4` with `moq-mux`'s refusal (re-proving and refreshing MIR) or, if `moq-mux`'s refusal is a verified upstream bug, file an issue on `moq-dev/moq` and record a linked, targeted exception in the parity harness.

Non-goals: collapsing `parity/mux` into `parity/moq` (owned by [`parity-single-pin`](/quest/m9/parity-single-pin.md)) or porting unrelated `moq` drift (owned by [`moq-drift-and-cleanup`](/quest/m9/moq-drift-and-cleanup.md)).

## Plan

Decided 2026-12-25:
- ✅ Pin the exact failing hex init segment from [#351](https://github.com/kixel-ai/rattle2/issues/351) as a deterministic regression test first, diagnose why `moq-mux` refuses it while `rattle/moq_mux_fmp4` rewrites `ftyp` and `moov`, and match `moq-mux`'s behavior in `rattle/moq_mux_fmp4` unless root-cause analysis proves `moq-mux` itself violates the fMP4 spec (in which case file an upstream `moq-dev/moq` issue and link it from an explicit narrow harness exception) (rejected: silencing the mismatch without root-causing it; rejected: leaving reproduction dependent on running `just parity moq_mux_fmp4` with 24 threads).

Implementation:

- **Pin the deterministic reproducer ([`parity/mux/src/lib.rs`](/parity/mux/src/lib.rs), [`parity/mux/src/inits.rs`](/parity/mux/src/inits.rs), [`rattle/moq_mux_fmp4/mir/cases.txt`](/rattle/moq_mux_fmp4/mir/cases.txt)):**
  - Add the exact failing `pass` hex input from [#351](https://github.com/kixel-ai/rattle2/issues/351) as a deterministic unit/corpus case in [`parity/mux`](/parity/mux) so `just parity moq_mux_fmp4` exercises it on every host regardless of thread count.
- **Root-cause and fix ([`rattle/moq_mux_fmp4/src/heads.rt`](/rattle/moq_mux_fmp4/src/heads.rt), [`rattle/moq_mux_fmp4/src/writer.rt`](/rattle/moq_mux_fmp4/src/writer.rt), [`rattle/moq_mux_fmp4/src/streams.rt`](/rattle/moq_mux_fmp4/src/streams.rt)):**
  - Inspect why `moq-mux` rejects this init segment (note the leading `free` box, `moov` contents, and trailing `ftyp` box in the payload) while `rattle/moq_mux_fmp4` rewrites `ftyp`/`moov`.
  - If `rattle/moq_mux_fmp4` misses a validation or box-ordering check that `moq-mux` enforces, add the check in `rattle/moq_mux_fmp4`, prove it on x86-64 Linux, refresh and upload MIR (`just mir --upload moq_mux_fmp4`), and record the case (the harness prints it with ` keep`, then `just record moq_mux_fmp4` and `just mir moq_mux_fmp4`) so [`generated/moq_mux_fmp4/tests/interpreter.rs`](/generated/moq_mux_fmp4/tests/interpreter.rs) covers the case too.
  - If `moq-mux`'s rejection is instead a verified upstream bug, file an issue on `moq-dev/moq`, document the exact narrow exception in [`parity/mux`](/parity/mux) referencing the upstream issue URL, and still keep the deterministic vector tested.
- **Verification (proven vs tested):**
  - **Proven:** any modified functions in `rattle/moq_mux_fmp4` remain `#![never_panics]` and `#![total]` at 64-bit Rattle MIR (verified by `just prove moq_mux_fmp4` / `just mir --upload moq_mux_fmp4`). **Tested only:** `mir2rs` translation, `parity/mux` differential comparison against `moq-mux`, and [`generated/moq_mux_fmp4/tests/interpreter.rs`](/generated/moq_mux_fmp4/tests/interpreter.rs).
  - Run `just parity moq_mux_fmp4` (confirming the pinned vector passes on any thread count) and `just ci`.

## Closes

- [moq_mux_fmp4: `pass` rewrites an init segment that moq-mux refuses](https://github.com/kixel-ai/rattle2/issues/351)

## Related

- [Catch up with moq](/quest/m9/moq-drift-and-cleanup.md) - upstream `moq` pin updates
- [Unify oracle upstream pins and collapse parity/* into parity/moq and parity/kodecs](/quest/m9/parity-single-pin.md) - later folds `parity/mux` into `parity/moq`

## Hosts

- linux - re-proving `rattle/moq_mux_fmp4` and refreshing MIR requires Rattle on x86-64 Linux
- x86_64
