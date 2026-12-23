# [M] Verify mir2rs against Rattle's ~820 upstream test programs and random generator

## Goal

Run Rattle's own `language`, `library`, and `programs` test corpus (~820 source files) and its random program generator inside `rattle/sandbox.sh` through `mir2rs`, checking every accepted program against Rattle's interpreter so translator bugs are found systematically rather than only on our 26 hand-written fixtures.

## Plan

- Build a repeatable sandboxed harness (e.g. `just mir2rs-corpus` / script under `mir2rs/tests/`) that discovers Rattle's upstream `language`, `library`, and `programs` files inside the pinned Rattle checkout, prints MIR via `mirtext`, translates with `mir2rs`, compiles with `rustc` (`-C debug-assertions`), and compares exit/return outputs bit-for-bit against Rattle's interpreter.
- Categorize every failure cleanly into: (a) genuine `mir2rs` miscompilation/crash bugs — fix them and add permanent regression tests + planted bugs; (b) intentionally unsupported MIR constructs (e.g. syscalls, coroutines, C FFI) — confirm `mir2rs` refuses them cleanly by name rather than emitting suspect code.
- Wire a bounded deterministic batch of Rattle's random program generator through the same `mir2rs` vs interpreter differential check and report exact counts (passed, refused-by-name, fixed bugs) in `README.md`.
- Keep `just ci` fast and Rattle-free while making the corpus sweep one command on any Linux x86-64 host with the pinned toolchain.

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
