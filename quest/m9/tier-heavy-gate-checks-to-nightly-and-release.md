# [M] Activate the ARM64 nightly and require both host architectures before release

## Goal

Move the remaining host-dependent validation sweeps off the ARM64 queue only after a successful manual [ARM64 nightly](/.github/workflows/arm64-nightly.yml) on `public-linux-arm64`. Require both architecture workflows to pass for the exact release commit. Keep every 64-bit MIR proof blocking.

## Plan

[The first stage](https://github.com/kixel-ai/snek/pull/919) puts all-target SMT validation and byte reproducibility on the x86-64 nightly, gates publication on its success and leaves the ARM64 workflow dispatch-only. Do the rest together, so no check loses its host and releases never depend on a workflow without runners.

- Confirm runner admission and run the ARM64 workflow on main. Verify the job ran on ARM64 and the host package replay, live FFI fuzzing and full proof stress cases passed.
- Schedule it daily as well as on dispatch. Keep the main and repository guards. Require both workflows in [the release guard](/scripts/require-nightly.sh) and test either missing, failed, skipped or on a different commit.
- Keep `prove`, driver negatives, FFI fuzz unit tests, deterministic MIR fuzzing, `mir2llvm-tv --check-coverage --fast` and validator tests in the gate. Switch `prove-end-to-end` to `rattle/test.sh --smoke`. Add `prove-end-to-end-stress` with `--stress` (sandbox concurrency, unreliable interpreter, cold cache, lookup and FFI proof matrices). Move it, `ffi-release-consume` and `snek-ffi-fuzz-live` to Quest nightly and release-gate on both workflows. Update both workflows' task selections.
- Regenerate paths, test both selectors, verify gate/nightly/release-gate matrices and run the host suites on both architectures. Update [testing](/docs/testing.md) and [development](/docs/development.md).

## Waiting

- kixel-ai/dotfiles: allowlist `snek/.github/workflows/arm64-nightly.yml@refs/heads/main` on `public-linux-arm64` and apply [the runner change](https://github.com/kixel-ai/dotfiles/issues/2218). Verify the deployed group admits the main workflow.

## Related

- [Add scheduled deep differential fuzzing across MIR, Rattle, ThinLTO, and allocators](/quest/m12/scheduled-deep-differential-fuzzing.md) - separately planned deep nightly fuzzing workflow (currently waiting on `kixel-ai/dotfiles#2035`)
- [Fast rattle-ir package loading, mir2rs build pipeline, and parallel C/FFI builds](/quest/m9/fast-rattle-ir-loading-and-build-pipeline.md) - supersedes unstarted `tier-snek-test-targets` with root-cause speedups and re-promotes `ffi-release-consume`/`reproduce` once fast
- [Scale mir2llvm-tv solvers, memoize goal extraction, and deduplicate package loads](/quest/m9/scale-mir2llvm-tv-solvers-and-dedup-loads.md) - re-promotes `mir2llvm-tv-heavy` back to `tier = "gate"` once fast

## Hosts

- linux
- x86_64
- aarch64
