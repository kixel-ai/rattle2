# [L] Port and prove that moq-json converges

## Goal

A reader of a JSON track that applies what the writer sent ends with the writer's value, proven for merge patches, snapshots, streams and windows. Rust and JavaScript can then share one core.

## Plan

- Port `diff`, `merge`, `state`, `strict`, `snapshot`, `stream` and `window` of `moq-json` to several crates of under 1,000 lines, on one JSON value type in Rattle. Text and `serde` types stay in Rust, where the diff walks a `Serializer` today. Compare the cost of building a value first.
- **Prove:**
  - `merge(old, diff(old, new))` is `new`, for each `new` that a merge patch can express. RFC 7396 can't set a member to null, so the encoder sends a snapshot there.
  - A reader that starts at any group, or loses one, converges at the next snapshot.
  - A window's reader has the writer's entries, in order, and never more than the window.
  - Depth and size have a bound, nothing panics, and every call ends.
- Compare with `moq-json`, the `json-patch` crate and `js/json` on random values and edits. Numbers have to survive as `moq-json`'s do, so record what it promises for large integers and floats. Test the translation in debug, release, ASan, Miri and `wasm32`.
- Plant a deleted key that stays, a window that is off by one and a reader that goes on after a gap.

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
