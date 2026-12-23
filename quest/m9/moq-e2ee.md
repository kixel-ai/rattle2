# [M] Port and prove moq-e2ee

## Goal

One proven core protects MoQ groups, datagrams and track names, in place of the logic that `rs/moq-e2ee` and `js/e2ee` each have. Rattle proves that one producer never uses a key and nonce twice.

Not in scope: the ciphers themselves, distributing keys, and publishing a package.

## Plan

- Port what decides: `generation`, `group`, `datagram`, `track`, `name`, `window`, `limits`, `credential` and `terminal`, as single-owner native Rattle.
- Keep AES-128-GCM, HMAC and HKDF in Rust or WebCrypto behind a small trait. The trait's contracts are assumptions, and secrecy and authenticity stay assumptions.
- **Prove** `#![never_panics]` and `#[total]` on any bytes, and:
  - **Nonces:** while a producer lives, no two calls to seal get the same key and nonce, across groups, frames and datagrams, and no counter wraps. The nonce is a linear value that sealing uses up.
  - **Key separation:** the inputs to HKDF for names, paths, groups and datagrams never coincide.
  - **Replay:** the window holds the 1,024 greatest timestamps that were opened, and never more. It refuses a timestamp that it holds. An older one is unknown and not a duplicate, so don't claim more.
  - **Roles:** what a consumer holds can't seal, and what a producer holds can't open.
- A process that is restarted or copied and keeps its instance can repeat a nonce. That stays the caller's promise, so write it into the API's contract.
- Plant a frame counter that wraps, a datagram key that covers one timestamp too many, a missing label and a window that forgets the newest entry. See Rattle refuse each.
- Compare with `moq-e2ee` and `js/e2ee` on the draft's vectors and on random scripts, and test the translation in debug, release, ASan, Miri, `wasm32` and `armv7`. Track the files in `rattle/moq.tsv`.

## Waiting

- Maintainer: Should we port `moq-e2ee`, although `moq` plans to delete it? On 2026-12-10 `moq` decided to remove `rs/moq-e2ee`, `js/e2ee` and the draft in 0.23, since nothing uses them ([its quest](https://github.com/moq-dev/moq/blob/main/quest/0.23/delete-e2ee.md)), and [our earlier plan](https://github.com/kixel-ai/rattle2/pull/38) dropped this port for that reason. The roadmap to full MoQ parity asks for it again.
  - Drop this quest (Recommended) - without a user, the port would have no original to compare with once 0.23 deletes it, and its proofs can start again when a product needs encryption
  - Port it, and keep `moq-e2ee` - the proven core replaces both copies, and `moq` cancels its deletion
  - Port it here only - the proofs pin the last commit that has `moq-e2ee`, and nothing ships

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
