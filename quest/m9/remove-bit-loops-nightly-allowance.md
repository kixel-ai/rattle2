# [XS] Remove temporary bit_loops --allow-new shim from x86-nightly.yml

## Goal

Delete the temporary `rattle/bit_loops` `--allow-new prefixes_port --allow-new residuals_port` bootstrap shim from [`.github/workflows/x86-nightly.yml:54-59`](/.github/workflows/x86-nightly.yml#L54-L59) once a green `main` x86-64 nightly run includes `rattle/bit_loops` in its `BASE_SHA`, and verify both `just rs-bench --permanent --base "$BASE_SHA" --max-regression 0` and `snek/tests/rs-bench.sh` pass without those flags.

Non-goals: modifying `rattle/bit_loops` proofs or benchmarks, relaxing `--max-regression 0`, or weakening `snek/tests/rs-bench.sh`'s injected-regression check.

## Plan

Decided 2027-01-02 (Orchestrator, `/quest-import` for [`#984`](https://github.com/kixel-ai/snek/issues/984)):
- ✅ Track as a `[XS]` `Waiting` quest in `m9` gated on the next green `main` `x86-nightly.yml` run whose `BASE_SHA` includes `rattle/bit_loops` (PR [`#909`](https://github.com/kixel-ai/snek/pull/909) has since merged at `19449d21b`) rather than deleting the shim immediately, because the latest green nightly at triage (`53122873616` at `46876cfac3b9e5f88b812eb0514743e609da7b7c`) predated `rattle/bit_loops` and deleting the shim early would break the next nightly (rejected: immediate fix PR breaking nightly CI; closing `#984` and leaving a dead bootstrap shim permanently in `.github/workflows/x86-nightly.yml`).

Verified baseline on `main`:
- [`.github/workflows/x86-nightly.yml:37-63`](/.github/workflows/x86-nightly.yml#L37-L63) resolves `BASE_SHA` from the latest green `x86-nightly.yml` run on `main`, checks `git ls-tree "$BASE_SHA" -- rattle/bit_loops`, appends `--allow-new prefixes_port --allow-new residuals_port` when empty (`L54-59`), runs `just rs-bench --permanent --base "$BASE_SHA" --max-regression 0 "${args[@]}"` (`L61`), and verifies regression rejection via `snek/tests/rs-bench.sh` (`L62-63`).
- `.github/workflows/x86-nightly.yml` is a protected workflow path (human merge pick); PR [`#909`](https://github.com/kixel-ai/snek/pull/909) merged at `19449d21b`.

Implementation steps:

1. **Verify preconditions:**
   - Confirm `BASE_SHA=$(gh api 'repos/kixel-ai/snek/actions/workflows/x86-nightly.yml/runs?branch=main&status=success&per_page=1' --jq '.workflow_runs[0].head_sha')` has non-empty `git ls-tree "$BASE_SHA" -- rattle/bit_loops`.
2. **Delete the temporary shim ([`.github/workflows/x86-nightly.yml:54-61`](/.github/workflows/x86-nightly.yml#L54-L61)):**
   - Remove lines 54–59 (`args=()` and the `rattle/bit_loops` `git ls-tree` conditional) and simplify line 61 to `exec nix develop --command just rs-bench --permanent --base "$BASE_SHA" --max-regression 0`.
3. **Verification (proven vs tested):**
   - **Proven (64-bit Rattle MIR):** unchanged.
   - **Tested only:** run `just rs-bench --permanent --base "$BASE_SHA" --max-regression 0` and `nix develop .#bench --command quest gate snek/tests/rs-bench.sh "${CARGO_TARGET_DIR:-target}/release/snek"` on x86-64 Linux (confirming an injected instruction regression still fails the gate), plus `just fix` and `nix develop --command quest gate just ci`.

## Closes

- [Remove the bit_loops benchmark allowance after a green x86-64 nightly includes it](https://github.com/kixel-ai/snek/issues/984)

## Waiting

- GitHub Actions `x86-nightly.yml`: next green `main` run of [`.github/workflows/x86-nightly.yml`](/.github/workflows/x86-nightly.yml) whose `BASE_SHA` includes `rattle/bit_loops`. Check `BASE_SHA=$(gh api 'repos/kixel-ai/snek/actions/workflows/x86-nightly.yml/runs?branch=main&status=success&per_page=1' --jq '.workflow_runs[0].head_sha') && git fetch --depth=1 origin "$BASE_SHA" && test -n "$(git ls-tree "$BASE_SHA" -- rattle/bit_loops)"`.

## Related

- [Restore x86-64 nightly coverage and separate repository hygiene from gate paths](https://github.com/kixel-ai/snek/pull/909) - merged at `19449d21b` (previously edited `.github/workflows/x86-nightly.yml`)

## Hosts

- linux - runs `just rs-bench --permanent` and `snek/tests/rs-bench.sh`
- x86_64
