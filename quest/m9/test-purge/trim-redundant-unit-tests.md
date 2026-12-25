# [M] Trim and consolidate repetitive generated-crate unit tests

## Goal

Cut ~3,500–4,500 LoC of copy-pasted, overlapping, and Rattle-redundant hand-written unit tests across `generated/{qmux,moq_session,moq_ietf_session,comb,h264_transform,moq_origin,moq_reconnect}/tests/` while protecting every bug-catching regression test, `klaw` multi-endpoint liveness model, and `parity/` differential harness.

Non-goals: modifying any `rattle/` proofs, deleting `parity/*` differential suites, weakening `klaw` models (`generated/moq_session/tests/model.rs`, `generated/qmux/tests/endpoints.rs`, `generated/kuic_recovery/tests/keys.rs`), or deleting regression tests that caught real bugs.

## Plan

Decided 2026-12-25: ✅ include hand-written unit-test trimming and consolidation in the test-purge epic alongside CI speed wins (rejected: CI speed wins only, leaving repetitive `generated/*/tests/*.rs` untouched).

- **Consolidate trivial `safe.rs` wrappers while preserving extreme-value boundary rows:**
  - Delete [`generated/comb/tests/safe.rs`](/generated/comb/tests/safe.rs) (65L) and [`generated/h264_transform/tests/safe.rs`](/generated/h264_transform/tests/safe.rs) (67L) after migrating their unique `usize::MAX` boundary checks (`usize::MAX / 3`, `usize::MAX / 2 + 1`, `usize::MAX` overflowing-stride rows in `h264_transform`, which 1-byte strides in `cases.rt` do not reach, plus `usize::MAX` period/offset checks in `comb`) into [`generated/h264_transform/tests/original.rs`](/generated/h264_transform/tests/original.rs) and [`generated/comb/tests/original.rs`](/generated/comb/tests/original.rs) so translated Rust safe-boundary overflow checks stay tested under Miri and ASan without two separate test binaries.
- **Factor and table-drive repetitive protocol unit tests:**
  - [`generated/qmux/tests/kuic.rs`](/generated/qmux/tests/kuic.rs) (1,420L): replace duplicated setup boilerplate and overlapping stream/flow-control/reset test functions with shared scenario helpers and parameterized tables, keeping every distinct protocol edge case while leaving [`generated/qmux/tests/endpoints.rs`](/generated/qmux/tests/endpoints.rs) and `parity/kuic` intact.
  - [`generated/moq_session/tests/announce.rs`](/generated/moq_session/tests/announce.rs) (921L), [`generated/moq_session/tests/datagrams.rs`](/generated/moq_session/tests/datagrams.rs) (917L), [`generated/moq_session/tests/endpoints.rs`](/generated/moq_session/tests/endpoints.rs) (1,391L), [`generated/moq_session/tests/endpoints/frames.rs`](/generated/moq_session/tests/endpoints/frames.rs) (910L), [`generated/moq_session/tests/listing.rs`](/generated/moq_session/tests/listing.rs) (877L), and [`generated/moq_ietf_session/tests/endpoints.rs`](/generated/moq_ietf_session/tests/endpoints.rs) (873L): extract a shared lightweight two-endpoint test harness helper and collapse copy-pasted per-message/per-error/per-version test functions into concise table-driven scenarios, dropping assertions already proved by Rattle's MIR contracts or redundantly checked by [`generated/moq_session/tests/model.rs`](/generated/moq_session/tests/model.rs) (keep `model.rs` and `parity/net` untouched).
  - [`generated/moq_origin/tests/machine.rs`](/generated/moq_origin/tests/machine.rs) (164L) and [`generated/moq_reconnect/tests/machine.rs`](/generated/moq_reconnect/tests/machine.rs) (164L): trim overlapping basic state-transition tests already covered by `interpreter.rs` and `parity/origin`, **explicitly preserving** `a_question_that_came_too_late_has_its_own_number` and all of [`generated/moq_origin/tests/late.rs`](/generated/moq_origin/tests/late.rs) (288L), which catch rare event-ordering regressions from history.
- **Protected "good tests" (must NOT delete or weaken):**
  - All `parity/*` differential harnesses, `mir2rs/tests/{refuse,runs,sets,map,names,library}.rs`, [`generated/moq_origin/tests/late.rs`](/generated/moq_origin/tests/late.rs), [`generated/moq_session/tests/model.rs`](/generated/moq_session/tests/model.rs), [`generated/qmux/tests/endpoints.rs`](/generated/qmux/tests/endpoints.rs), [`generated/kuic_recovery/tests/keys.rs`](/generated/kuic_recovery/tests/keys.rs), `snek-ffi/replay/{handles,messages}.*`, `snek-ffi/python/test.py`, and all ASan/TSan/Miri safety tests.
- **Verification & explicit trust base:**
  - Run `just ci` via `quest gate` (and `cargo test` on every edited generated crate plus `parity/net`, `parity/origin`, `parity/kuic`) and report exact before/after LoC and test counts.
  - Rattle proves all MIR contracts on 64-bit; generated-crate unit tests and `klaw` models remain **tested** only.

## Related

- [Narrow wasm32/armv7 emulator execution, release-only heavy loops, and doctest checks](/quest/m9/test-purge/narrow-target-matrix.md) - complements LoC trimming with release-only heavy-loop gating
- [Opt-in structural Clone, Eq, and Hash snapshots in mir2rs](/quest/m12/protocol-liveness/mir2rs-snapshots.md) - later migrates `moq_session/tests/model.rs` and `qmux/tests/endpoints.rs` onto direct snapshots
