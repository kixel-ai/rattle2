# [S] Let the native runner decide by default

## Goal

On x86-64 Linux, `snek prove`, `check`, `status` and `explain` let [`snek_runner`](/README.md#the-runner-in-rattle) decide without `SNEK_RUNNER` being set, and unchanged runs are no slower than with the Rust.

## Plan

The runner works and is tested, and is off by default for two reasons.

- **Small unchanged runs are about 0.14 s slower,** as [measured](/README.md#the-runner-in-rattle). A full `prove` is as fast. Hashing Rattle's compiler, 112 MB, takes the runner 0.2 s on a thread of its own, and all else waits for it at the end.
  - The pinned Rattle's compiler already has `sha256_rounds` and `sha256_schedule` in MIR, just unexposed in `core`; [`/quest/m19/sha-ni-and-mir-ops-lowering`](/quest/m19/sha-ni-and-mir-ops-lowering.md) lowers them (SHA-NI on x86-64, SHA2 on ARM64), and [`/quest/m19/adopt-wave1-fork-stdlib`](/quest/m19/adopt-wave1-fork-stdlib.md) (after [`kixel-ai/rattle#2`](https://github.com/kixel-ai/rattle/issues/2)) bumps `snek.toml` and migrates `rattle/sha256` onto them.
  - For `status` alone, which proves nothing, the runner may go by the file's size, times and inode, as the Rust does. Never for `prove`.
  - Don't hash in C: a wrong hash there could make a wrong `proven`, and its axiom would say all of SHA-256.
- **A host has no runner to begin with.** The Rust `snek` has to prove `snek_runner` first, and keep the program in `~/.cache/snek` by the hash of all that made it. Make it at setup, and fail loudly without it on x86-64 Linux, rather than letting the Rust decide in silence. Keep a way to ask for the Rust, which proves the runner itself.

Then drop what only the Rust needs to decide on x86-64 Linux, if other hosts don't use it.

## Related

- [The runner in Rattle](/README.md#the-runner-in-rattle) - what it does, trusts and is tested for
- [Adopt Wave 1 `kixel-ai/rattle` stdlib bump](/quest/m19/adopt-wave1-fork-stdlib.md) - bumps `snek.toml` and migrates `rattle/sha256` onto `sha256_rounds`/`sha256_schedule` to remove the 0.2 s hashing bottleneck
- [Lower `sha256_rounds`/`schedule` and unexposed MIR ops](/quest/m19/sha-ni-and-mir-ops-lowering.md) - adds SHA-NI / ARMv8 SHA2 translator lowering
- [Enable native `aarch64-linux` proving in `snek` and Nix](/quest/m19/snek-multi-arch-proving.md) - extends proving and `snek_runner` to `aarch64-linux`

## Hosts

- linux - Rattle currently runs only on x86-64 Linux (until [`/quest/m19/snek-multi-arch-proving`](/quest/m19/snek-multi-arch-proving.md) lands `aarch64-linux` support)
- x86_64
