# [S] Diagnose and fix free-threaded Python FFI watchdog exhaustion

## Goal

`snek-ffi-python` passes reliably under parallel `just ci` load on CPython 3.15t without weakening hang detection or concurrent import coverage, resolving [#437](https://github.com/kixel-ai/rattle2/issues/437).

## Plan

- Instrument per-test elapsed timing in [`snek-ffi/python/test.py`](/snek-ffi/python/test.py) under CPython 3.15t (and check against [PR #427](https://github.com/kixel-ai/rattle2/pull/427) if landed) to separate genuine deadlocks/stalls in `test_imports` or earlier tests from slow thread-creation/contention consuming the single whole-suite 40-second watchdog.
- Fix the root cause: if a lock/race stall exists in extension initialization or handle runtime under free-threaded CPython, fix it directly; if the single shared whole-suite watchdog starved later tests after long earlier suites, scope per-test hang watchdogs (keeping tight dead-man detection on concurrent barrier/import tests) and trim unnecessary serial work without reducing concurrency coverage.
- **Verification:** run `just snek-ffi-python` and `nix develop --command quest gate just ci` on Linux x86-64 (under normal parallel gate execution, never artificial CPU loading) and verify CPython 3.11, 3.15, and 3.15t all finish well within budget with ASan.

## Closes

- [Free-threaded Python FFI suite exhausted its watchdog during thread startup](https://github.com/kixel-ai/rattle2/issues/437)

## Related

- [Write Python's extension in Rattle](https://github.com/kixel-ai/rattle2/pull/427) - migrates the Python extension tested by `snek-ffi/python/test.py`

## Hosts

- linux - reproduces on `x86_64` Linux under parallel gate runs
- x86_64
