# [M] Extend snek rs bench with permanent suite and deterministic regression gate

## Goal

Extend the existing `snek rs bench` (`swole sim`) harness with a deterministic Callgrind instruction-count regression gate (`--max-regression` against `--base`, reporting `port / base`, `port / original`, and code size) over permanent self-contained `[[rs.benches]]` crates (adding 1–2 tiny permanent scalar/bit-parsing codec-loop fixtures to replace retiring `h264_transform`), and wire it into `.github/workflows/x86-nightly.yml` (measuring ARM64 `valgrind` + `swole sim` cost before enabling diff-scoped merge-queue gating).

Non-goals: building a second parallel `mir2rs/bench/` harness alongside `snek/src/rs/bench.rs`, gating on noisy wall-clock `--wall` timings, gating on `port / original` (kept informational), including retiring shadow ports (`h264_transform` or `kodecs_h264`), or adding a new shadow port of an external codec (`AGENTS.md`).

## Plan

Decided 2026-12-31 (orchestrator, `/quest-import` for [`#876`](https://github.com/kixel-ai/snek/issues/876)):
- ✅ Extend existing [`snek/src/rs/bench.rs`](/snek/src/rs/bench.rs) (`just rs-bench`) rather than building a second parallel `mir2rs/bench/` harness (`AGENTS.md`: no duplicate layers), gate on deterministic `swole sim` Callgrind instruction counts against `--base` (`port / base`, never `--wall`) with a measured threshold and explicit audited override path while keeping `port / original` informational + reporting code size, wire into [`.github/workflows/x86-nightly.yml`](/.github/workflows/x86-nightly.yml) immediately, and measure ARM64 `valgrind` + `swole sim` cost before enabling in diff-scoped `quest.toml` (`queue-build.yml`) (rejected: adding a duplicate `mir2rs/bench/` harness; gating on wall-clock `--wall` timings or `port / original`; keeping retiring `h264_transform`/`kodecs_h264` in the permanent suite).

Verified baseline on `main`:
- Existing harness: [`snek/src/rs/bench.rs:1-487`](/snek/src/rs/bench.rs#L1-L487) (`snek rs bench [--base COMMIT] [--wall] [--json]`, using `swole sim` instruction counts by default with cached base measurements), [`snek/src/rs/inspect.rs:1-356`](/snek/src/rs/inspect.rs#L1-L356), [`just/bench.just:9-16`](/just/bench.just#L9-L16) (`just rs-bench`, `just rs-inspect`), and [`nix/shells/bench.nix:1-25`](/nix/shells/bench.nix#L1-L25) (`swole`, `valgrind`, `wasmtime`).
- Surviving permanent non-`parity/` `[[rs.benches]]` crates (all self-contained without `upstream::prepare` network fetches):
  - [`rattle/wire_simd/snek.toml:32-44`](/rattle/wire_simd/snek.toml#L32-L44) (`generated/wire_simd`, `wire`: `mask_port[*]`, `varints_port[*]`)
  - [`rattle/loudness/snek.toml:16-28`](/rattle/loudness/snek.toml#L16-L28) (`generated/loudness`, `loudness`: `amplitudes_faithful`, `decibels_faithful`)
  - [`rattle/slab/snek.toml:62-74`](/rattle/slab/snek.toml#L62-L74) (`slab`, `slab`: `small_slab[*]`, `stream_slab[*]`)
  - [`rattle/wait/snek.toml:50-84`](/rattle/wait/snek.toml#L50-L84) (`wait`, `wait`: `notify_*`, `queue_engine`, `repoll_channel`, `sparse_engine`; `threads` excluded in `sim` mode)
- Retiring `h264_transform` and `kodecs_h264` ([`retire-kodecs-h264.md`](/quest/m14/retire-kodecs-h264.md)) MUST NOT be included in the permanent suite.

Implementation steps:

1. **Add 1–2 tiny permanent self-contained scalar/bit-parsing inner-loop fixtures:**
   - Once `h264_transform` retires, the surviving permanent suite covers SIMD varints/masking, float SIMD, slab storage, and waiter queues, but misses stateful bit-parsing / slice-heavy codec inner loops (the pattern behind `moq-dev/kodecs#937` and [`#846`](https://github.com/kixel-ai/snek/issues/846)).
   - Add 1–2 minimal, self-contained permanent fixture crates under `rattle/` (explicitly compiler fixtures, never a shadow port of any external codec per `AGENTS.md`) exercising stateful bit-reading / Exp-Golomb-style loops and slice-indexed inner loops, with deterministic fixed inputs, output checksum verification, idiomatic hand-written Rust baselines in `generated/<crate>/benches/`, `calls`/`interpreted` interpreter checks, `[[rs.benches]]`, `README.md` `<!-- proven -->` rows (`just docs`), and uploaded MIR (`just mir --upload`). Future extracted kernels from [`#846`](https://github.com/kixel-ai/snek/issues/846) can join the same `[[rs.benches]]` surface.
2. **Extend [`snek/src/rs/bench.rs`](/snek/src/rs/bench.rs) with regression gating, dual ratios, and code size:**
   - Add `--max-regression <PCT>` (`requires = "base"`, `conflicts_with = "wall"` — making noisy wall-clock gating unrepresentable) that checks each benchmark against its `--base` `swole sim` instruction count and exits non-zero if any exceeds the threshold, printing base/head counts, delta %, and the `just rs-inspect <crate> --base <commit>` command to pinpoint the regressing Rattle lines. Fail closed on any benchmark missing from `--base` (`other: None`, e.g., renamed or moved benchmarks) by naming each unmatched benchmark unless explicitly allowed via `--allow-new <BENCH>`, so renames cannot silently bypass the gate.
   - Add an explicit audited override mechanism (e.g., `--allow-regression <BENCH=PCT>` or reason-tagged waiver file) so intentional codegen trade-offs are explicitly documented rather than loosening the global threshold.
   - When `--base` is supplied, also report `port / original` as informational alongside `port / base` (in both text and `--json`), plus compiled code size (`.text` / object size of the translated benchmark crate) so code-bloat regressions surface even when instruction counts hold steady.
   - Support selecting the permanent non-`parity/` suite cleanly (e.g., `--permanent` or an explicit crate list that refuses any crate requiring `upstream::prepare`) so CI runs offline with zero GitHub fetches.
3. **Wire into nightly CI and evaluate ARM64 merge-queue gating:**
   - Measure run-to-run `swole sim` variance on the permanent suite and ground the default `--max-regression` threshold in those measurements (recording the data in PR `## Validation`).
   - Add a step to [`.github/workflows/x86-nightly.yml`](/.github/workflows/x86-nightly.yml) that resolves the comparison base commit explicitly (the last green `x86-nightly.yml` run SHA on `main` via GitHub API, falling back to `HEAD~1` on first run) and fetches it (`git fetch --depth=1 origin "$BASE_SHA"`, since `actions/checkout` defaults to shallow `fetch-depth: 1`), then runs `snek rs bench --base "$BASE_SHA" --max-regression ...` across the permanent suite (`wire_simd`, `loudness`, `slab`, `wait`, plus the new fixture(s)).
   - Measure ARM64 `valgrind` + `swole sim` support and wall-clock cost on `azure-arm`; if fast and reliable, add a diff-scoped `[tests.rs-bench]` task to [`quest.toml`](/quest.toml) for `queue-build.yml` and let `scripts/quest_paths.py` (`just quest-paths`, plus `scripts/quest_paths.toml` for any non-inferred inputs) derive the full input set — covering `rattle-ir/**`, `rattle-lower/**`, `mir2rs/**`, `mir2rs-rt/**`, `snek/src/rs/bench.rs`, the permanent bench crates' `mir/`, and the `slab`/`wait`/`generated/*` bench packages so no codegen or fixture edit can skip the gate. Otherwise record the measurements and keep gating in `x86-nightly.yml` (filing a follow-up if ARM64 Valgrind is blocked).
4. **Tests and negative control (proven vs tested):**
   - Add unit tests in [`snek/src/rs/bench/test.rs`](/snek/src/rs/bench/test.rs) covering `--max-regression` pass/fail evaluation, fail-closed refusal of missing-in-base (`other: None`) benchmarks unless `--allow-new` is given, `--wall` refusal, audited overrides, dual `port / base` + `port / original` output, and code-size JSON/text formatting.
   - Add a synthetic regression-injection negative control verifying that injecting extra instructions into a translated benchmark causes `snek rs bench --base ... --max-regression ...` to exit non-zero and name the regressing benchmark.
   - Check every new fixture's functions against Rattle's interpreter (`calls`/`interpreted`), run `just docs`, and pass `just ci`.
   - **Verification tiers:** Rattle proves only the 64-bit MIR of any new permanent fixture crate; `mir2rs` translation, `swole sim` instruction counts, code-size measurements, regression-gate exit codes, and negative controls are **tested only**.

## Closes

- [Add a mir2rs hot-path benchmark suite and regression gate against Rust baselines](https://github.com/kixel-ai/snek/issues/876)

## Related

- [kixel-ai/snek#846](https://github.com/kixel-ai/snek/issues/846) - H.264 `mir2rs` decode regressions motivating permanent codec-loop fixtures and future extracted kernels
- [Retire kodecs_h264 shadow port](/quest/m14/retire-kodecs-h264.md) - retires `h264_transform` and `kodecs_h264`, which stay out of the permanent suite

## Hosts

- linux
- x86_64 - proves new fixture crates and runs `swole sim` nightly gate
- aarch64 - measures ARM64 `valgrind` + `swole sim` cost for optional `quest.toml` gating
