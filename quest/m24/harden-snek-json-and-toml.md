# [S] Prove termination (#![total]), add TOML limits/spans, and tighten JSON escapes in snek_json and snek_toml

## Goal

Harden the first two native-Rattle `m24` foundation crates landed in [PR #980](https://github.com/kixel-ai/snek/pull/980) before Wave 2 (`rattle_ir`, `rattle_lower`) and Wave 3 build on them:

1. **Prove termination (`#![total]`)** across [`rattle/snek_json`](/rattle/snek_json) and [`rattle/snek_toml`](/rattle/snek_toml) so Rattle's MIR proof rules out infinite loops on malformed input, and strengthen `proofs/Guarantee.antt` to lock `total = true` alongside panic-freedom and `allocations`.
2. **Add explicit byte & nesting-depth `Limits` and accurate array/table spans to `rattle/snek_toml`:**
   - Bound `Document::parse` ([`rattle/snek_toml/src/document.rt:86`](/rattle/snek_toml/src/document.rt#L86), [`parse.rt:11`](/rattle/snek_toml/src/parse.rt#L11)) with explicit `Limits { bytes, depth }` (matching `snek_json`) so adversarial `[[[[...` / `{{{{...` inputs fail closed instead of exhausting memory.
   - Replace the 1-byte placeholder span `start..start+1` for `Array` and `Table` values ([`rattle/snek_toml/src/parse.rt:192`](/rattle/snek_toml/src/parse.rt#L192)) with real end offsets so `DocumentMut` is safe as editing expands.
   - Keep UTF-8 BOM skipping (`parse.rt:13-15`, matching `toml_parser`) and overflowing-float rejection (`scalar.rt:191-194`, matching `toml_edit`) intact for parity; add `float()`/`datetime()` accessors only if an active consumer (`rattle/snek_manifest`) needs them.
3. **Emit compact RFC 8259 control escapes in `rattle/snek_json`** ([`rattle/snek_json/src/write.rt:113-118`](/rattle/snek_json/src/write.rt#L113-L118)): emit 2-byte `\n`, `\r`, `\t`, `\b`, `\f` instead of 6-byte `\u000a`..`\u000c` for clean byte parity with `serde_json` and smaller JSON output.
4. **Measure native `mir2llvm` throughput of `rattle/snek_json`** on 167 MB `rattle.hosted.json` (the recorded 527.3 ms vs 262.4 ms `serde_json` figure in [`rattle/snek_json/README.md`](/rattle/snek_json/README.md) measured `mir2rs`-generated Rust) and record the native `mir2llvm` baseline before setting optimization targets.

Non-goals: retiring `generated/snek_json` and `generated/snek_toml` yet (batched cleanly across all Wave 1 crates in [`retire-m24-generated-differential-harnesses.md`](/quest/m24/retire-m24-generated-differential-harnesses.md)), or changing `snek_toml`'s intentional `toml_parser`/`toml_edit` parity behavior for BOMs and overflowing floats.

## Plan

Decided 2027-01-02 (Orchestrator, `/quest-plan` PR audit + `--role advice`):
- ✅ Fix `#![total]`, `snek_toml` `Limits` + real array/table spans, `snek_json` compact escapes, and native `mir2llvm` throughput measurement now as an `[S]` `m24` quest, keeping intentional `toml_parser`/`toml_edit` BOM and float-overflow parity and batching `generated/` harness retirement separately once Wave 0 + Wave 1 finish (rejected: breaking `toml_parser`/`toml_edit` parity on BOM/overflowing floats; retiring `generated/snek_{json,toml}` before `snek build`/`run`/`test --native` and `#981`/`#990` exist).

Implementation steps:

1. **Add `#![total]` to `rattle/snek_json` and `rattle/snek_toml`** (proving loop progress / termination measures where needed) and tighten both `proofs/Guarantee.antt` files to lock `total = true` alongside `may_panic = false` and `allowances ≡ [("", allocations)]`.
2. **Harden `rattle/snek_toml`:** add `Limits { bytes, depth }` (with a default constructor and explicit `parse_with_limits`), record accurate start..end spans for `Array` and `Table` nodes, and add depth/byte-limit and span-accuracy tests in `src/test.rt` and `generated/snek_toml/tests/differential.rs`.
3. **Tighten `rattle/snek_json`:** emit `\n`, `\r`, `\t`, `\b`, `\f` in `Writer::quoted()` (`write.rt:113-118`), verify byte-for-byte parity against `serde_json::to_string`, and benchmark the native `mir2llvm` build on `rattle.hosted.json` (recording numbers in `rattle/snek_json/README.md`).
4. **Refresh MIR & verify (proven vs SMT-validated vs tested):**
   - **Proven (64-bit Rattle MIR):** re-prove `rattle/snek_json` and `rattle/snek_toml` (`just mir --upload snek_json snek_toml`) with `#![total]` and updated `Guarantee.antt`.
   - **SMT-validated (`mir2llvm-tv`):** validate both crates (`mir2llvm-tv` native + `wasm32`).
   - **Tested only:** differential tests against `serde_json`/`toml`/`toml_edit`, native `mir2llvm` benchmark, `just docs`, `just fix`, and `nix develop --command just ci`.

## Related

- [PR #980](https://github.com/kixel-ai/snek/pull/980) - landed `rattle/snek_json` and `rattle/snek_toml`
- [Retire Wave 1 m24 generated/ differential harnesses onto native Rattle runners](/quest/m24/retire-m24-generated-differential-harnesses.md) - retires `generated/snek_{json,toml}` together with the rest of Wave 1
- [Port rattle-ir and fixtures to proven native Rattle](/quest/m24/rattle-ir-and-fixtures.md) - primary performance-sensitive consumer of `rattle/snek_json`

## Hosts

- linux - proves `#![total]` + `Guarantee.antt`, runs `mir2llvm-tv`, measures native `mir2llvm` throughput, and runs `just ci`
- x86_64
- aarch64
