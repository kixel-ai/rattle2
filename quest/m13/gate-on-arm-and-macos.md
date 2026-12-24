# [S] Pass just ci on macOS

## Goal

`just ci`, which runs before every push, passes on `mini`, as it does on `azure-arm`, and checks there all that a Mac can. Then the quests from `m13` to `m15` don't all have to share the x86-64 hosts.

## Plan

- On 2026-12-23 it failed on an ARM Mac, on `main`'s own code. Two of the reasons are left:
  - **`python` and `ffi`:** [`python/test.sh`](/python/test.sh) and [`ffi/build.sh`](/ffi/build.sh) copy a `.so`, and a Mac makes a `.dylib`.
  - **`planted`:** AddressSanitizer finds no leaks on a Mac, so none of the 20 planted ones is reported. `track-bounds` and `rtmp-bounds` crash with another message than the one that the test wants.
- Take a library's name from Cargo's own output, so that no script guesses it.
- Name the leaks that a Mac can't see as skipped there, and count them in the output. A run on Linux still has to see each one. Accept a second message for the two others only after checking that it is the planted bug that caused it.
- Keep the gate passing on `azure-arm`.

## Related

- [snek.toml and Rattle in CI](/quest/m7/snek-manifest.md) - runs `just ci` on hosts without Rattle, from fetched MIR
- [snek test and bugs](/quest/m7/snek-test-bugs.md) - replaces [`planted.py`](/mir2rs/tests/planted.py), and has to keep what this skips and accepts

## Hosts

- linux - `azure-arm`, with `mini` over SSH for the Mac
- macos - `mini`, with `azure-arm` over SSH for Linux
- aarch64
