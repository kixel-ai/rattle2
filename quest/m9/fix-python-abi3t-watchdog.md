# [S] Find the stall of the free-threaded Python FFI suite

## Goal

The cause of the timeout in [#437](https://github.com/kixel-ai/rattle2/issues/437) is known from a stalled run and fixed, without weaker hang detection or fewer concurrent imports.

## Plan

- Each test of [`snek-ffi/python/test.py`](/snek-ffi/python/test.py) has the 40 seconds to itself since [PR #468](https://github.com/kixel-ai/rattle2/pull/468), so a dump names the test that stalled. Slow tests alone are an unlikely cause: no run took over 5.4 s, on one CPU or beside other builds.
- Start from the dump of the new stall. Take the native stacks of its threads too, as `faulthandler` has only Python's.
- The extension in Rust and GCC's AddressSanitizer of that report are gone since [PR #427](https://github.com/kixel-ai/rattle2/pull/427). If the stall never returns, one of those is the likely cause, and the issue can close.
- CPython 3.15.3 fixes a [deadlock between threads that make classes](https://github.com/python/cpython/issues/158195), which the pinned 3.15.2 has. The trace in #437 doesn't fit it: three threads were still at the barrier before the import, and the main thread was starting another. Rule it out first if a dump shows threads in `exec_module`.
- Never load the CPU to reproduce it.

## Waiting

- kixel-ai/rattle2: a gate log in which `snek-ffi-python` prints `Timeout (0:00:40)!`, which reports go to [#437](https://github.com/kixel-ai/rattle2/issues/437) for

## Closes

- [Free-threaded Python FFI suite exhausted its watchdog during thread startup](https://github.com/kixel-ai/rattle2/issues/437)

## Hosts

- linux - reproduces on `x86_64` Linux under parallel gate runs
- x86_64
