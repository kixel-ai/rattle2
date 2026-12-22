# [L] Port kongest to native Rattle

## Goal

`kongest`'s BBR3, CUBIC, pacer, and delivery-rate code is native Rattle, proven free of panics, overflow, bad indices, and unexpected NaNs, and `just drift` fails when `moq`'s copy has changed since.

Non-goals: the `lab` controllers (GCC and SCReAM), which stay in Rust, and proving that BBR3 is a good congestion controller.

## Plan

- A throwaway port took 29 added `derive(Drop)`s over 2,750 lines, plus removing lint and Verus attributes; Rattle then proved all but 49 of about 230 functions automatically (34 in BBR3). Use the `tools/native` migrator from [toolchain](/quest/m1/toolchain.md) if landed.
- Take each unproven goal as a question about the code: add an invariant to the struct, use a saturating operation where `moq` already accepts one, or use `MaybeNan`. If a goal shows a real bug, report it to `moq` with the triggering input (privately via `SECURITY.md` if a remote peer can trigger it).
- Native Rattle that isn't proven yet checks nothing: don't trust its tests until the proofs pass from an empty cache.
- Omit `#![targets("x86_64-linux")]` so `kongest`'s own functions remain proved over both 32-bit and 64-bit `usize` (while `mir2rs` keeps `.strict` arithmetic checked on `wasm32` until 32-bit `core` verdicts exist).
- Make the two `Controller` methods behind `lab` unconditional, since a native file can't use `cfg`.
- Stand-ins: `kio::clock::Instant` (`u64` nanoseconds) and `rand_pcg` + the `rand` slice BBR3 uses; add automated differential/property tests proving the stand-in behavior matches the real Rust crates (exact sequence parity for seeded simulations).
- `just drift` reads a manifest of each ported file, its `moq` commit, and its hash, and lists files changed on `moq`'s `main` (networked, not part of `just ci`).

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64

## Related

- [Non-Bazel driver and pre-checked stdlib bundle](/quest/m1/toolchain.md) - faster proof iteration and `tools/native` migrator
