# [S] Run mir2rs on Rattle programs that others wrote

## Goal

Know how `mir2rs` does on Rattle code that neither we nor Anthropic wrote. A manual recipe translates two pinned third-party programs, compares them with Rattle's interpreter, and counts each as the same, refused by name, skipped or wrong. Nothing ends as wrong.

## Plan

- Pin [`rattle-http1`](https://github.com/mikekelly/rattle-http1) at `4f9274000793f3510a10e2b1c306f7c9340f4b89` and [`rattle-cat`](https://github.com/mikekelly/rattle-cat) at `41515eba242293ef4f282b914906dfc4054cb799`. Both are MIT and use [the Rattle commit that we pin](/rattle/pin.sh). `rattle-cat` also needs the MIT repositories that its `MODULE.bazel` pins. Fetch them all and copy none here.
- They are untrusted code: build, translate, compile and run them only in [the sandbox](/rattle/sandbox.sh). `corpus.py` translates and compiles on the host today.
- Add a manual `just` recipe next to `just mir2rs-corpus`, sharing [`corpus.py`](/rattle/corpus.py) where it fits. `just ci` doesn't run it, so CI still needs neither Rattle nor the network.
- Record the counts of the first run in the [README](/README.md), as for Rattle's own programs, before fixing anything.
- Then fix each translator bug that it finds, with a test and a planted mistake. A construct that `mir2rs` doesn't support stays refused by name.
- Stop early if system calls get nearly everything refused: record the counts and that verdict, and don't add system calls to `mir2rs` for this.
- Decided 2026-12-23: ✅ manual recipe like just mir2rs-corpus (rejected: gating in just ci, skip).

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
