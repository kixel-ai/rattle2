# Ranges

<!-- proven -->
| Claim | How we know |
|---|---|
| [`rangemap`](.), sets and maps of ranges, holds the keys that its operations say, in as few ranges as can be | **Proven** by Rattle, about its MIR, [in detail](#ranges) |
| `rangemap` answers as Rust's [`rangemap`](https://github.com/jeffparsons/rangemap) does | **Tested**, [in detail](#ranges) |
<!-- /proven -->

[`rattle/rangemap`](.) has the `RangeSet`, `RangeMap`, `RangeInclusiveSet` and `RangeInclusiveMap` that moq uses from Rust's [`rangemap`](https://github.com/jeffparsons/rangemap), written in Rattle over one `BTreeMap`. Its keys are `u64`, as moq's are, and its values are anything with `Eq`.

| | How we know |
|---|---|
| **Each key has the value it should** after `insert`, `remove` and `clear`, up to `Eq`, and `get`, `contains` and `overlaps` tell which | **Proven** ([`map.rt`](src/map.rt), [`set.rt`](src/set.rt)) |
| **Ranges are sorted and disjoint, and two that touch have different values** ([`Sorted`, `Disjoint`, `NonAdjacent`](specs/Ranges.antt)) | **Proven**, as an invariant of the type |
| **`gaps` gives the keys with no value,** in order, and no two gaps touch. `iter` and `overlapping` give the ranges in order, from either end | **Proven** ([`Queries.antt`](specs/Queries.antt)) |
| No operation panics or overflows, also at `u64::MAX`, and each ends. `==`, `extend` and `from_iter` are only proven not to panic of themselves | **Proven** |
| What `extend` and `from_iter` leave in the map | **Tested** |
| The Rust that we translate it to does what Rattle's interpreter does | **Tested** on 203 inputs in debug, release and AddressSanitizer ([only built](../../docs/testing.md#which-tests-run-on-32-bits) for wasm32 and armv7), and on those of up to 24 bytes in Miri |
| It answers as Rust's `rangemap` 1.10 does | **Tested** on the same inputs and on [3,000 random ones](../../generated/rangemap/tests/cases.rs) of up to 200 operations each, 200 of them in debug |

The goals hold for a 32-bit and a 64-bit `usize`, but `core`'s proof is only about 64 bits.

It differs from Rust's `rangemap` in what it does with an empty range, which has no keys: Rust's panics. It gives ranges by value, and has no `union`, `intersection` or `into_iter`, which moq doesn't use. Rattle crates use it directly. `mir2rs` exports no type parameters, so [`generated/rangemap`](../../generated/rangemap) has only the test cases for Rust to call, and a Rust user would need a concrete wrapper first.

**For any `BTreeMap`:** [`one_sided.rt`](src/one_sided.rt) finds the entry at a key, or next to it, with a contract that says which, and for `before_mut` also what writing to it does to the map. [Its lemmas](specs/Lemmas/OneSided.antt) also say that `range(k..)`, `range(..=k)` and `range_mut(..k)` never panic, though `auto` proved that by itself wherever we tried.
