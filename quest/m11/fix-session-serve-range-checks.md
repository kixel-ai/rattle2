# [S] Resolve rare session_serve / range_checks model violations

## Goal

All eight reproduced failing scripts from [#406](https://github.com/kixel-ai/rattle2/issues/406) (`time_cases` rules 7, 35, 37, 63, 86; `serve_cases` rules 9, 37, 70) are diagnosed and fixed in `session_serve` or `range_checks`, with permanent regression cases and a 16-million-script random sweep passing cleanly.

## Plan

- Reproduce all eight shrunk scripts from [#406](https://github.com/kixel-ai/rattle2/issues/406) in `generated/moq_session/tests/ranges.rs` on current `main`.
- For each failing rule, trace whether `rattle/session_serve` emits an invalid protocol word/rank to the peer or whether `rattle/range_checks/src/audit.rt`'s model rule is stricter than `moq-lite-07` allows. Never loosen a model rule without proving the `moq-lite-07` protocol permits the sequence.
- Fix each root cause in native Rattle (`rattle/session_serve` and/or `rattle/range_checks`), re-prove affected crates (`just mir --upload`), add all eight shrunk scripts as permanent unit tests in `generated/moq_session/tests/ranges.rs`, and verify `SCRIPTS=8000000` passes on both `serve_cases` and `time_cases` plus `just ci`.
- **Trust base:** Rattle proves the 64-bit MIR of `session_serve` and `range_checks`; the 16M random sweep and translated Rust tests are tested only.

## Closes

- [session_serve: one random script in a million breaks a rule of range_checks](https://github.com/kixel-ai/rattle2/issues/406)

## Related

- [The rest of a moq-lite session](/quest/m11/moq-lite-session/README.md) - sibling `moq-lite-07` session work

## Hosts

- linux - re-proving `session_serve`/`range_checks`/`moq_session` requires `x86_64` Linux
- x86_64
