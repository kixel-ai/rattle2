# [M] Prove library crates without main and generate FFI precondition guards

## Goal

A Rattle library crate can be verified as a standalone verdict rooted at its `pub` exports (without a dummy `main()`), and `rattle2` auto-generates safe Rust wrapper precondition checks from executable scalar `requires` clauses, replacing the hand-derived `assert!` in `python/src/lib.rs` via a proved Rattle wrapper.

## Plan

- Build on Rattle's existing modular `contracts -> theorem -> typing` pipeline so dependencies are not re-proved; add a library-verdict driver that links all reachable `pub` exports, verifies cross-crate link consistency and absence of `unproved` modules or unresolved `extern "Rattle"` hypotheses, and dumps the verified MIR / typed body.
- Generate safe Rust boundary wrappers only from exported signatures with executable scalar `requires` predicates, refusing non-scalar AnTT specs (such as `specs.total bytes.now < 2 ^ 64` on `sum`) that cannot be checked directly at the FFI boundary.
- Add a Rattle `pub` wrapper for `sum` with the scalar precondition `bytes.len() <= u64::MAX / 255`, proved in Rattle to imply `specs.total bytes.now < 2 ^ 64`, so the generator produces the Rust FFI guard directly and retires the hand-derived `assert!` in `python/src/lib.rs`.
- Verify the generated wrapper links cleanly with `mir2rs`/`body2rs`, refuses non-scalar exports, rejects out-of-contract inputs from Python via `rust2-ffi`, and catches deliberately weakened guards in tests.

## Related

- [mir2rs](/quest/m1/mir2rs.md) - consumes verified library MIR
- [body2rs](/quest/m1/body2rs.md) - consumes verified library typed bodies
- [Rattle fork](/quest/m1/fork.md) - hosts any diagnostic/driver fix if needed
