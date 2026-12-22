# [M] Generate the kongest crate and test it inside moq

## Goal

The Rust generated from our kongest passes moq's own kongest, kuic and simulation tests in place of the original, with its instruction counts compared, and the maintainer can decide whether moq switches.

## Plan

- moq depends on `rs/kongest` by path, which a cargo patch doesn't replace. Put the generated files in that directory of a throwaway moq checkout instead, never committed, and keep moq's `lab` controllers building against them.
- Run the tests on the checked and the unchecked build. Seeded simulations have to give the same results as the original.
- Compare with `swole sim` on kuic's benches, and explain each difference. Expect about 1%: with every bounds check removed from the whole build, the median case of the kuic and moq-net benches ran 0 to 1.3% fewer instructions.
- Build it for `aarch64` and `wasm32-wasip1` too.
- List each public API change for moq's next breaking release.
- End with a `Maintainer:` decision on moving the crate to moq.

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64

## Required

- [Port kongest to native Rattle](/quest/m1/kongest-port.md) - the source to generate from
- [Drop the bounds checks and enforce the crate boundary](/quest/m1/unchecked.md) - the build that ships
