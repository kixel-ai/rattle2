# [M] Prove library crates without main and generate FFI precondition guards

## Goal

A Rattle library crate can be verified as a standalone verdict rooted at its `pub` exports (without a dummy `main()`), and `rattle2` auto-generates the safe Rust wrapper precondition checks for scalar `requires` clauses instead of hand-writing `assert!` shims like `python/src/lib.rs`.

## Plan

- Build on Rattle's existing modular `contracts -> theorem -> typing` pipeline so dependencies are not re-proved; add a library-verdict driver that links all reachable `pub` exports, verifies cross-crate link consistency and absence of `unproved` modules or unresolved `extern "Rattle"` hypotheses, and dumps the verified MIR / typed body.
- Generate the safe Rust boundary wrapper from exported signatures and executable scalar `requires` predicates, retiring the hand-written `assert!` in `python/src/lib.rs` and refusing contracts whose preconditions cannot be checked safely at the FFI boundary.
- Verify the generated wrapper links cleanly with `mir2rs`/`body2rs`, rejects out-of-contract inputs from Python via `rust2-ffi`, and catches deliberately weakened guards in tests.

## Related

- [mir2rs](/quest/m1/mir2rs.md) - consumes verified library MIR
- [body2rs](/quest/m1/body2rs.md) - consumes verified library typed bodies
- [Rattle fork](/quest/m1/fork.md) - hosts any diagnostic/driver fix if needed
