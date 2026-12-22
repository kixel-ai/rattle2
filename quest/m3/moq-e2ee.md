# [M] Prove moq-e2ee framing and ghost-state nonce uniqueness in Rattle

## Goal

A self-contained Rattle port of `moq-e2ee`'s group/frame/datagram header framing and nonce schedule proves `#[total]` wire round-trip bijections (`decode(encode(x)) == Ok(x)`) and uses erased ghost state + linear nonce tokens to prove `(key_epoch, group_id, frame_id)` never reuses a `(key, nonce)` pair, compiled to Rust and exported via `rust2`.

## Plan

- Model the monotonic `(key_epoch, group_id, frame_id)` nonce ledger in erased ghost state (zero runtime overhead) and make minted per-frame nonces linear types (no `Drop`) consumed exactly once by the seal boundary.
- Prove `#[total]` parsing and encoding for hostile wire bytes with canonical round-trip equivalence, and confirm a deliberately injected nonce-reuse or duplicate-frame bug fails verification.
- Keep AEAD encryption primitives in `rind`/Rust at the boundary; compile the verified framing and nonce-schedule core via `mir2rs`/`body2rs`, differentially test against `moq-e2ee`'s wire vectors, and export through `rust2-ffi`.

## Required

- [body2rs](/quest/m1/body2rs.md) - compiles the verified core to Rust and `rust2-ffi`
- [collections](/quest/m2/collections.md) - varint and wire helpers

## Related

- [library-verdict](/quest/m1/library-verdict.md) - standalone library verdict and FFI guards
