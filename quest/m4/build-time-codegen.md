# [M] Generate mir2rs Rust output at build time instead of committing mir.rs

## Goal

Stop committing generated `mir.rs`, `api.rs`, and `rt.rs` under `generated/*` (where a single crate like `kixel-net-route` already reaches 25 MB / 845k lines) by committing only proven MIR and its `sources.sha256`, and invoking `mir2rs` at Cargo build time, so parallel `mir2rs` and port PRs no longer conflict on generated output.

## Plan

- Replace the committed `generated/*/src/{mir,api,rt}.rs` files with a thin `build.rs` (using `mir2rs` as a build dependency or shared workspace helper) that translates the committed `rattle/*/mir/program.mir` + `interface.txt` into `OUT_DIR` and `include!`s them, which only the MIR in the tree decides. Delete `hashes.txt`: its `translator` and `output` lines change in every crate with each `mir2rs` edit, so they would conflict just as `mir.rs` does. `just ci` keeps comparing each crate's sources with `sources.sha256`, so stale MIR still fails.
- Keep `just mir` (for re-proving Rattle and refreshing committed `program.mir`, `interface.txt`, and `sources.sha256`) and `just ci` (`cargo test`, `clippy`, ASan, `wasm32`, `armv7`, `planted.sh`, `refuse.rs`) working without needing Rattle installed during `just ci`.
- Ensure Cargo `rerun-if-changed` tracks only the crate's MIR inputs, `mir2rs.toml`, and `mir2rs/src/` so incremental builds stay fast and deterministic across `x86_64`, `aarch64`, `armv7`, and `wasm32-wasip1`.
- Preserve planted-bug checks (`mir2rs/tests/planted.sh`, whose copy of the repository has to build with its broken translator) and verify zero regression in `just ci` build time and test coverage across all existing generated crates.
- In `quest.toml`, add `mir2rs/**` to the `paths` of `asan`, `wasm32`, `armv7` and `python`. They list only `generated/**` today, so without the committed Rust a translator change would reuse their cached passes. See each rerun after an edit to `mir2rs/src`.
- Have the scripts that read `generated/*/src` run `mir2rs` to write the files they need: `generated/kongest/moq/patch.py`, `generated/comb/kodecs.sh` and `wait/bench.sh`. `just ci` runs none of them, so run `just moq lockstep debug`, `just comb debug` and `wait/bench.sh order` once.

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
