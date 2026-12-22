# [M] Prove moq-auth grants, leases, prefix algebra, and Tally in Rattle

## Goal

A self-contained Rattle port of `moq-auth`'s pure authorization core (`strip_prefix`, `Scope::allows`, `Claims::authorize`, half-open `[nbf, exp)` + wire rounding, and `moq-net::auth::Tally`) proves universal non-escalation, escape-parity bijection, time-window monotonicity, and exact prefix revocation for arbitrary path lengths (`#[total]`), compiled to Rust via `rattle2` and differentially tested against `moq-auth`.

## Plan

- Replace `moq-auth`'s current bounded checks (Kani `unwind(7)` limited to 2-char ASCII segments and an 8-entry constant tree in `claims/algebra.rs`) with universal AnTT proofs over arbitrary byte slices and prefix sets, without modifying `moq`.
- Prove: (1) escape-aware `strip_prefix` and `unescape(escape(s)) == s`; (2) `Scope::allows` and `Claims::authorize` non-escalation independent of `root`/`prefix` splitting and per pub/sub role; (3) half-open `[nbf, exp)` and wire-rounding (`exp` floor, `nbf` ceil, `revalidate >= 1s`) never widen validity; (4) `Tally` `members` equals the exact maximal reduction of `{p | counts[p] > 0}` and `Delta` matches full recomputation.
- Keep cryptographic JWK signature verification and async HTTP I/O outside Rattle; compile via `body2rs`/`mir2rs` and run differential tests against `moq-auth`'s test vectors plus randomized paths and grant sequences.

## Required

- [body2rs](/quest/m1/body2rs.md) - compiles the verified core to Rust
- [collections](/quest/m2/collections.md) - `BTreeMap`/`BTreeSet` contracts and proof helpers

## Related

- [library-verdict](/quest/m1/library-verdict.md) - standalone library verdict and FFI guard generation
