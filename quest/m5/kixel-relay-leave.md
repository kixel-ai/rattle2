# [S] Port leaving a session into rattle/kixel_relay

## Goal

Update `rattle/kixel_relay` to match `moq`'s session-leave support (`moq` commit `2527aa1`: `Router::leave`, `Stream::leave`, `Handle::leave`, `GoingAway::{sent, poll_sent}`, and peer `leaving` flag), preserving all existing route proofs and restoring `just drift` parity.

## Plan

- Bump the tracked `moq` pin for `kixel-net` / `moq-net` route and goaway files and port `Router::leave`, `Stream::leave`, `Handle::leave` (with peer `leaving` state), and `GoingAway`'s `sent` and `poll_sent` in native Rattle.
- Preserve `#![never_panics]`, `#[total]`, loop-freedom, and specification-twin router proofs across the new leave transitions.
- Add a session-leave step to the `mesh` and `drain` differential scripts so `just route` compares it against `moq`, and add a planted bug that forgets to mark a leaving peer and confirm Rattle / `just route` catches it.
- Verify `just ci` and `just drift` pass cleanly.

## Closes

- https://github.com/kixel-ai/rattle2/issues/36

## Related

- [Prove the route layer's other prefix lookups, and each step of its router](/quest/m3/kixel-net-route.md)

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
