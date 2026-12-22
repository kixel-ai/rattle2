# [L] Port kongest to native Rattle

## Goal

kongest's BBR3, CUBIC, pacer and delivery-rate code is native Rattle, proven free of panics, overflow, bad indices and unexpected NaNs, and `just drift` fails when moq's copy has changed since.

Non-goals: the `lab` controllers (GCC and SCReAM), which stay in Rust, and proving that BBR3 is a good congestion controller.

## Plan

- A throwaway port took 29 added `derive(Drop)`s over 2,750 lines, plus removing lint and Verus attributes. Rattle then proved all but 49 of about 230 functions by itself. 34 of those are in BBR3.
- Take each unproven goal as a question about the code: add an invariant to the struct, use a saturating operation where moq already accepts one, or use `MaybeNan`. If a goal shows a real bug, report it to moq with the input that triggers it, privately (its `SECURITY.md`) if a remote peer can.
- Native Rattle that isn't proven yet checks nothing: a bad index reads other memory, and the optimizer assumes that no sum overflows and every cast fits. Don't trust its tests until the proofs are done.
- Don't pin the crate with `#![targets]`. moq also builds it for wasm32, and without the pin Rattle proves it for a 32-bit `usize` too.
- The two `Controller` methods behind the `lab` feature become unconditional, since a native file can't use `cfg`.
- Stand-ins: `kio::clock::Instant` (a `u64` of nanoseconds), and `rand_pcg` with the parts of `rand` that BBR3 uses. The random stand-in must give the same sequence as the real one, so seeded simulations still match.
- `just drift` reads a manifest of each ported file, the moq commit it came from and its hash, and lists those that differ on moq's `main`. It needs the network, so it isn't part of `just ci`.

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
