# [M] snek test, bugs and mutate

## Goal

One command tests a crate on any target, one shows that the checks see planted bugs, and one lists changes that no contract notices. They replace `mir2rs/tests/*.sh` and most of the 21 `bugs.py` files.

## Plan

**`snek test [--target host,asan,tsan,wasm32,armv7,miri,interp]`**

- Replaces [`gate.py`](/mir2rs/tests/gate.py) and the scripts in [`mir2rs/tests`](/mir2rs/tests), apart from `simd_bench.sh`, which goes to [`snek rs bench`](/quest/m7/snek-bench-parity.md). `host` also covers the vector registers.
- Keep what they check besides passing, such as that `spike` is refused on 32 bits.
- Keep `gate.py`'s cache of passes: the key of a crate has its generated Rust, its tests and what they read, the tools and the flags, and rustc's own lists show that nothing is missing.
- An unsupported target, or one that ran no test, is an error. Without `--target`, name each one that the host can't run, and why, as [on a Mac](/README.md#on-a-mac).
- Set `ASAN_OPTIONS=detect_leaks=1`. Without it a Mac finds no leaks, and says nothing.

**`snek bugs`**

- Move the bugs of Rattle crates to `[[bug]]` in each `snek.toml`, with one runner that knows all that [`rattle/bugs.py`](/rattle/bugs.py) does: refused for its own goal, refused alone with a text, or seen by the recorded inputs while no contract speaks of it.
- Keep a program where an edit in a manifest doesn't fit, such as the races of `fanout` and `hls`, and run it from `snek bugs` too.
- `kuic_base` and `kuic_wire` then use the shared runner. Read their format of `moq.txt`, and add bugs that no contract sees in `read_other` and `read_path` of `kuic_frame`, as [issue 67](https://github.com/kixel-ai/rattle2/issues/67) asks.
- Move the rows of [`planted.py`](/mir2rs/tests/planted.py) here. One `mir2rs` already has all of the mistakes behind a feature, picks one at run time, skips crates whose Rust it doesn't change, and tells a build that couldn't run from a mistake that was seen.
- Every bug listed today still has a result with the same name and reason, or the PR says why not.

**`snek mutate`**

- Flip operators and bounds in a crate's Rattle, one at a time, and check each with `--only`. List those that survive, by file, line and function, as contracts that may be too weak. Changing `count > 64` to `>= 64` in `decode_counted` still proves today.
- It is report-only and never fails CI: some mutants change nothing that matters, and a trial with `--no-callees` doesn't ask the callers.

**Decisions**

- Decided 2026-12-23: ✅ include report-only snek mutate under --only (rejected: gating CI on mutants, skip).

## Closes

- [Run kuic's planted bugs with the shared rattle/bugs.py](https://github.com/kixel-ai/rattle2/issues/67)

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
