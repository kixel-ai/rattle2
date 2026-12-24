# [M] Port and prove moq-json's streams and windows

## Goal

A reader of a JSON stream or window that applies what the writer sent ends with the writer's entries, in order, and never more than the window. [`moq_json`](/README.md#json-tracks) already has the rest of `moq-json`: values, merge patches and snapshots. Rust and JavaScript can then share one core.

## Plan

- Advisor: `split`. Values, merge patches and snapshots came first, in [this PR](https://github.com/kixel-ai/rattle2/pull/145), as streams and windows share only the check of a document with them.
- Port `stream` and `window` of `moq-json` to a crate `moq_json_window` beside `moq_json`, on the documents of `moq_json_doc`. A header is `{"offset":N,"start":N,"records":[..]}`, and an operation pushes or pops. Text and `serde` types stay in `rattle-json`.
- **Prove:**
  - A window's reader has the writer's entries, in order, and never more than the window, whichever group it starts at or loses.
  - A stream's reader has each entry of a group once and in order.
  - Counts, indexes and sizes have a bound, nothing panics, and every call ends.
- Compare with `moq-json` and `js/json` on random scripts, by [`parity/json`](/parity/json) with `just parity` and `just json-js`, and test the translation in debug, release, ASan, Miri and `wasm32`.
- By reading, not yet tested: Rust takes `"start":null` and ignores unknown members of a header, and TypeScript refuses that `start`. TypeScript takes `1.0` and `-0` as an index, and Rust refuses them. List what the comparison finds, as the README does for snapshots.

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
