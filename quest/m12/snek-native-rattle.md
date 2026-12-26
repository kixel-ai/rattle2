# [S] Let the native runner decide by default

## Goal

On x86-64 Linux, `snek prove`, `check`, `status` and `explain` let `snek_runner` decide without `SNEK_RUNNER` being set, and unchanged runs are no slower than with the Rust.

## Plan

The runner works and is tested, and is off by default for two reasons.

- **Small unchanged runs are about 0.14 s slower,** as measured. A full `prove` is as fast. Hashing Rattle's compiler, 112 MB, takes the runner 0.2 s on a thread of its own, and all else waits for it at the end.
  - The pinned Rattle's compiler has `sha256_rounds` and `sha256_schedule`, but `core` doesn't offer them, and its `asm fn` has no SHA instructions. `sha256sum` takes as long. So look again after each bump of Rattle.
  - For `status` alone, which proves nothing, the runner may go by the file's size, times and inode, as the Rust does. Never for `prove`.
  - Don't hash in C: a wrong hash there could make a wrong `proven`, and its axiom would say all of SHA-256.
- **A host has no runner to begin with.** The Rust `snek` has to prove `snek_runner` first, and keep the program in `~/.cache/snek` by the hash of all that made it. Make it at setup, and fail loudly without it on x86-64 Linux, rather than letting the Rust decide in silence. Keep a way to ask for the Rust, which proves the runner itself.

Then drop what only the Rust needs to decide on x86-64 Linux, if other hosts don't use it.

## Related

- [Foreign calls](/rattle/native_ffi/README.md#foreign-calls) - how a verdict with foreign code is built and audited
- The runner in Rattle - what it does, trusts and is tested for

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
