# [M] snek test, bugs and mutate

## Goal

One command tests a crate on any target, one shows that the checks see planted bugs, and one lists changes that no contract notices. They replace `mir2rs/tests/*.sh` and most of the 21 `bugs.py` files, and stop filling the tmpfs that agents share.

## Plan

**`snek test [--target host,asan,tsan,wasm32,armv7,miri,interp]`**

- Replaces the scripts in [`mir2rs/tests`](/mir2rs/tests), apart from `simd_bench.sh`, which goes to [`snek rs bench`](/quest/m7/snek-bench-parity.md). `host` also covers the vector registers of `simd.sh`.
- Keep what they check besides passing, such as that `spike` is refused on 32 bits.
- Cache passes on `wasm32` and `armv7`, which `swole` doesn't. The key has the test binary, the runner, its options and the files that it reads.
- An unsupported target, or one that ran no test, is an error.

**`snek bugs`**

- Move the bugs of Rattle crates to `[[bug]]` in each `snek.toml`, with one runner that knows all that [`rattle/bugs.py`](/rattle/bugs.py) does: refused for its own goal, refused alone with a text, or seen by the recorded inputs while no contract speaks of it.
- Keep a program where an edit in a manifest doesn't fit, such as the races of `fanout` and `hls`, and run it from `snek bugs` too.
- `kuic_base` and `kuic_wire` then use the shared runner. Read their format of `moq.txt`, and add bugs that no contract sees in `read_other` and `read_path` of `kuic_frame`, as [issue 67](https://github.com/kixel-ai/rattle2/issues/67) asks.
- Build the `mir2rs` library behind `snek rs` once with all of `planted.sh`'s mistakes, and pick one at run time, also where `build.rs` or the library's own tests call it. `planted.sh` has 122 rows but only 60 different edits. The build that ships can't pick any, which a test checks. A mistake in `rt.rs` or `simd.rs` edits the runtime that is written out.
- Skip a crate whose generated Rust a mistake doesn't change. A row whose crates are all skipped fails, since it tests nothing.
- Keep scratch in the checkout's `.tmp/`, delete it after each job, and share no target folder unless its cache is proven to keep mistakes apart. A full disk or a build that couldn't run is an error of its own, never a bug that was seen or missed, as [issue 66](https://github.com/kixel-ai/rattle2/issues/66) asks.
- Every bug listed today still has a result with the same name and reason, or the PR says why not.

**`snek mutate`**

- Flip operators and bounds in a crate's Rattle, one at a time, and check each with `--only`. List those that survive, by file, line and function, as contracts that may be too weak. Changing `count > 64` to `>= 64` in `decode_counted` still proves today.
- It is report-only and never fails CI: some mutants change nothing that matters, and a trial with `--no-callees` doesn't ask the callers.

**Decisions**

- Decided 2026-12-23: ✅ single-binary runtime-selected translator mutations in snek bugs (rejected: per-mutation repo copies).
- Decided 2026-12-23: ✅ include report-only snek mutate under --only (rejected: gating CI on mutants, skip).

## Required

- [snek.toml](/quest/m7/snek-manifest.md) - holds the bugs, exports and targets

## Closes

- [Keep planted.sh's builds out of the agents' shared tmpfs](https://github.com/kixel-ai/rattle2/issues/66)
- [Run kuic's planted bugs with the shared rattle/bugs.py](https://github.com/kixel-ai/rattle2/issues/67)

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
