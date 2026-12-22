# [M] Build contracted sans-IO rattle-std collections and proof helpers

## Goal

A reusable sans-IO `rattle-std` library in `rattle2` provides contracted collections and wire primitives needed by Kixel crates (`BTreeMap`/`BTreeSet` range/entry/retain wrappers, fixed-capacity `RingBuf`, deterministic `Instant`/`Duration`, QUIC varint + `BitReader`/`BitWriter`) plus shared AnTT tactic/lemma helpers so downstream crates don't re-prove boilerplate.

## Plan

- Audit `omnet-systems/rattle-ds` (and the contract-gap lessons in [anthropics/rattle#1695](https://github.com/anthropics/rattle/issues/1695)) alongside Rattle's built-in `std` collections; wrap or extend existing types with complete functional contracts rather than rewriting from scratch.
- Keep `rattle-std` strictly sans-IO (no OS syscalls, pluggable allocator) and omit `#![targets("x86_64-linux")]` where possible so proofs remain parameterized over both 32-bit and 64-bit `usize`.
- Factor recurring proof patterns (monotonic counters, range bounds, slice-split invariants, total termination measures, overflow-free widening arithmetic) into reusable AnTT rulesets and lemma modules per `AGENTS.md`.
- Cross-check all exported helpers against Rattle's interpreter and confirm a deliberately weakened contract or broken implementation fails verification.

## Related

- [mir2rs](/quest/m1/mir2rs.md) - compiles `rattle-std` crates via proven MIR
- [body2rs](/quest/m1/body2rs.md) - compiles `rattle-std` crates to idiomatic target-independent Rust
