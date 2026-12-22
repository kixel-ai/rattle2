# Rattle-native sans-IO primitives and kio benchmark

## Goal

Build reusable sans-IO primitives that exploit Rattle's own model (ghost state, linear types, `impl Owns` / `Lender` disjoint borrows, `#[total]`, and `promise.rt`), and benchmark Rattle head-to-head against Verus, Aeneas, and `rust2-lean` on `kio`.
