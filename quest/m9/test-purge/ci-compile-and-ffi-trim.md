# [S] Narrow the recorded calls that snek-ffi/libraries.sh replays, or drop that

## Goal

[`snek-ffi/libraries.sh`](/snek-ffi/libraries.sh) replays no recorded call that another test already makes, and still loses no coverage of `moq_auth` or `moq_mux_core`.

Non-goals: weakening the checks that each exported function is called, or dropping AddressSanitizer.

## Plan

The first plan was a compact smoke replay in place of each crate's full `calls.txt`, keeping `all_called` and `all_called_cpp`. The code contradicts it:

- [`ffi/library.toml`](/ffi/library.toml) exports `moq_wire`, `slab`, `moq_auth` and `moq_mux_core`, but `[tests.snek-ffi-c]` ([`snek-ffi/test.sh`](/snek-ffi/test.sh)) replays only `boundary`, `moq_wire` and `slab`. So `libraries.sh` has the only replay from C, C++ and Go of `moq_auth` and `moq_mux_core`.
- `all_called` and `all_called_cpp` ([`snek-ffi/programs.sh`](/snek-ffi/programs.sh)) fail unless each exported function is called, and the tests written by hand call few of them.

If the maintainer still wants it, filter only the calls of `moq_wire` and `slab` that no symbol check needs. A trial of that took 76 lines and saved 0.5 to 1 s of 30 s.

## Hosts

- linux - AddressSanitizer runs for Go only there
- x86_64

## Waiting

- Maintainer: should `snek-ffi/libraries.sh` keep replaying every recorded call? It is the only replay from C, C++ and Go of `moq_auth` and `moq_mux_core`, and the filter that is possible for the other two crates saves at most 1 s of 30 s for 76 lines.
  - Keep it and delete this quest (Recommended) - no coverage is lost, and there is no filter to maintain
  - Land the filter for `moq_wire` and `slab` - saves up to 1 s for 76 more lines
  - Drop the replays of `moq_wire` and `slab` and narrow the symbol checks to match - saves a little more, but weakens those checks
