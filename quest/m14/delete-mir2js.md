# [M] Delete mir2js

## Goal

`mir2js`, its shared package `js_std`, and its command `snek js` are gone, with their tests, benchmarks and docs, so the gate no longer runs its slowest web tests and only [`mir2wasmgc`](/README.md#straight-to-webassembly-gc) is left for the web.

Not in scope: anything that `mir2wasmgc` still lacks, which [the backend quest](/quest/m14/mir2wasmgc-backend.md) owns, and which brings `snek js` back on `mir2wasmgc`. Until that lands, no command here writes a web package, and `moq_json` and `moq_msf` have no web translation. Nothing ships `mir2js`'s.

## Plan

Decided 2026-12-26 (maintainer, /quest-run): ✅ delete `mir2js` now, before the web quest (rejected: keeping it until `mir2wasmgc` has a `snek` command and passes parity, and paying for its tests until then).

- **First move what `mir2wasmgc` uses:** its tests take `mir2js/tests/run/` (the recorded cases, and the engines and Chromium harness of [PR #371](https://github.com/kixel-ai/rattle2/pull/371)) by path. Check that they still run every case that they do now, in Node, Bun and Chromium.
- **Then delete** `mir2js/`, `rattle/js_std/`, `snek/src/js.rs`, the `js` and `js-bench` recipes, `[tests.mir2js]`, and the profile and the entries in `Cargo.toml` and `snek/src/testing/targets.rs`. Delete a crate or a case that only `mir2js` tested, and keep what `mir2wasmgc` replays too.
- **Keep what `mir2wasmgc` uses:** `rattle-ir/src/typed/`, and `exports` and `calls` in the `[js]` of a `snek.toml` without an `[rs]`: [its tests read](/mir2wasmgc/src/config.rs) the first, and `snek` records `collections`' `mir/calls.txt`, which they replay, by the second. Drop the rest of `[js]` and what `mir2js` alone called.
- **Benchmarks:** `mir2wasmgc/bench/` times itself beside `mir2js`. Compare it with `mir2rs` and `moq/js` instead, and keep the numbers that led to the pick in the README, with the commit that measured them.
- **Docs:** cut the README's "Straight to TypeScript" to what was learned and why it went, and correct each quest that names `mir2js`.
- Grep for `mir2js` and `js_std` at the end. Only that history may be left, and what the backend quest says of `js_std`. `snek js` stays in the quests that wait for it on `mir2wasmgc`.

## Closes

- [mir2js: slices and &str get around the checks for aliasing and UTF-8 at the boundary](https://github.com/kixel-ai/rattle2/issues/370)
- [mir2js: moq_route becomes 14.7 MB of TypeScript, with 1,053 copies of a drop](https://github.com/kixel-ai/rattle2/issues/390)
- [mir2js: a slice may overlap a Vec taken by value, and a &mut slice may overlap anything](https://github.com/kixel-ai/rattle2/issues/395)

## Required

- [Speed up the harness of mir2js and mir2wasmgc](/quest/m9/ci-speedup/mir2js-and-wasmgc-harness.md) - [PR #371](https://github.com/kixel-ai/rattle2/pull/371) rewrites the harness that this moves

## Hosts

- linux - for headless Chromium, and to prove `collections` again, whose comments name `mir2js`
- x86_64
