# [M] Export strip_prefix from rattle/paths and prove moq-auth prefix sets and all seven authorization theorems

## Goal

Export `strip_prefix` from `rattle/paths`, then port sans-IO `moq-auth` (`claims`, `grant`, `path`, `rate`, `lease` clock/state, `access`, `refusal`, `tier`, `token_id`, and `wire` decisions per [`rattle/AUTH_PORTING.md`](/rattle/AUTH_PORTING.md)) into native Rattle on `rattle/kixel_net`'s `Prefixes` and prove all seven authorization theorems—most centrally that a delegated token never grants more than its parent scope.

## Plan

- First make `strip_prefix` `pub` in [`rattle/paths`](/rattle/paths) while keeping its existing proofs green. `is_segment` and a `Parts` with `Drop`, the rest of issue #30, are already exported.
- Prove theorems 1 to 5 on the `Prefix` and `Prefixes` that [`rattle/kixel_net`](/rattle/kixel_net) already ports and the wire codecs use, not on a second copy.
- Port the sans-IO `moq-auth` slice into native Rattle (`rattle/moq_auth`), keeping `serde`, JWT signatures (`jsonwebtoken`/`pkcs8`), HTTP (`axum`/`reqwest`), and clock/jitter reads in thin Rust per `rattle/AUTH_PORTING.md` §2.
- Prove `#![never_panics]`, `#[total]` where terminating, and all seven authorization theorems from `rattle/AUTH_PORTING.md` §5: `Prefixes` canonical ordering/reduction, `covers`, `rooted`, `rebase`, lease/link contracts, and scope-monotonic delegation (no delegated/rebased claim grants access outside its parent scope).
- Plant widening-bypass and prefix-mismatch bugs to confirm Rattle refuses each; translate via `mir2rs` (64-bit, `wasm32`, `armv7`), verify differential parity against `moq`'s `rs/moq-auth` across the exhaustive path/prefix corpus, and track upstream files in `rattle/moq.tsv`.

## Closes

- https://github.com/kixel-ai/rattle2/issues/30

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
