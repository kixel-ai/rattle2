# [S] Fix mir2js UTF-8 singleton leak and enable moq_json and moq_msf

## Goal

Eliminate the per-call `TextEncoder`/`TextDecoder` allocation leak in [`mir2js/runtime/rs/values.ts`](/mir2js/runtime/rs/values.ts) and enable `[js]` compilation and interpreter parity testing for [`rattle/moq_json`](/rattle/moq_json) and [`rattle/moq_msf`](/rattle/moq_msf), so browser and edge callers get leak-free UTF-8 crossings and proven JSON/MSF cores in TypeScript immediately without blocking on `mir2wasmgc-spike.md`.

Non-goals: rewriting `mir2js`'s enum/map/API representation (tracked in `m14` behind `mir2wasmgc-spike.md`), or replacing the Cloudflare Workers `mir2rs`-WASM edge target ([`/quest/m16/workers-edge-wasm.md`](/quest/m16/workers-edge-wasm.md)).

## Plan

Decided 2026-12-25 (following the `edge-v8-bench` `workerd` spike): ✅ keep `mir2js` healthy for browser/`moq#13782` use by fixing the `values.ts` UTF-8 churn bug and enabling `[js]` on `moq_json` and `moq_msf` now, while using `mir2rs`-WASM for multi-crate Cloudflare Workers edge bundles (rejected: staying `mir2js`-only for Workers despite 2.8–4.8× larger bundles and 3.5–15.7× slower CPU; dropping `mir2js` fixes).

- **Hoist UTF-8 codec singletons in [`mir2js/runtime/rs/values.ts`](/mir2js/runtime/rs/values.ts):**
  - Replace the per-call `new TextEncoder()` in `fromString` (`values.ts:153`) and `new TextDecoder("utf-8", { fatal: true, ignoreBOM: true })` in `toString` (`values.ts:158`) with module-level singleton instances.
  - Spike measurement (`workerd` 2026-11-23, 200,000 `Scope::authorize` calls): hoisting cut `VmRSS` growth from +87.4 MB (blowing past Cloudflare's 128 MB isolate cap to 229.1 MB) down to +11.7 MB (matching `/health` HTTP baseline) and shaved ~2.5 µs/call.
  - Add a regression test (in Node/Bun) exercising repeated `RattleString_from_js` / `RattleString_to_js` calls (including invalid UTF-8 fatal-decode errors to confirm `TextDecoder` state resets cleanly between errors when `stream` is false) and checking bounded heap/RSS growth.
- **Enable `[js]` for `moq_json` and `moq_msf`:**
  - Add `[js]` to [`rattle/moq_json/snek.toml`](/rattle/moq_json/snek.toml) and wire it into `mir2js` crate parity tests (`39 / 39` exports already translate cleanly and passed `2,362 / 2,362` interpreter cases across `frames_cases` and `window_cases` in the spike; `37.7 KB` raw / `12.2 KB` gzip edge slice).
  - Add `[js]` to [`rattle/moq_msf/snek.toml`](/rattle/moq_msf/snek.toml) and wire it into `mir2js` crate parity tests: all `19` production exports (`tracks::list`, `inits::read`, `inits::write`, `fits`, `place`, `renditions_fit`, `numbers::*`, `names::*`, `run_inits`, `inits_cases`) already translate cleanly and pass `1,481 / 1,481` `inits_cases`. Either list the `4` text-harness functions (`run_tracks`, `run_values`, `tracks_cases`, `values_cases`) under `[js] refused` (which hit `f64::from_bits` in [`rattle/moq_msf/src/api.rt`](/rattle/moq_msf/src/api.rt)) or avoid `f64::from_bits` in the harness if that stays proof-clean so `tracks_cases` runs in `mir2js` parity too.
- **Verification:** run `just js` tests (Node, Bun, headless Chromium, `tsc --strict`) and `just ci`.

## Related

- [Cloudflare Workers edge control-plane WASM package](/quest/m16/workers-edge-wasm.md) - sibling hybrid V8 target for multi-crate `workerd` deployments
- [Compile MoQ's proven cores to TypeScript](/quest/m14/mir2js-collections-and-moq.md) - downstream JS wrapper packaging once the `mir2wasmgc` pick settles
