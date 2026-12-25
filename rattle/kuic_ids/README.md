# QUIC IDs and settings

<!-- proven -->
| Claim | How we know |
|---|---|
| [QUIC's connection IDs, tokens and settings](#quic-ids-and-settings): the peer's IDs always have one in use, an ID of ours that was retired never comes back, a token reads back, and a rate holds | **Proven** by Rattle, about their MIR, given what a crypto provider promises |
| They answer as moq's own `kuic` does | **Tested**, [in detail](#quic-ids-and-settings) |
<!-- /proven -->

Three crates hold the small parts that `kuic`'s recovery, connection and endpoint stand on, at [`813cb4c`](https://github.com/moq-dev/moq/tree/813cb4ca85355acf32abde8b81502b746869fc1c/rs/kuic): [`kuic_cids`](../kuic_cids) ports `cid_queue.rs` and `cid_state.rs`, [`kuic_tokens`](../kuic_tokens) `cid_generator.rs` and `token.rs`, and [`kuic_settings`](../kuic_settings) `limits.rs`, `rate.rs` and the plain settings of `config/transport`. [`kuic_ids`](.) is the program that runs them.

| | |
|---|---|
| **No panic, overflow or read out of bounds** (`#![never_panics]`), and every method ends (`#[total]`), for a 32-bit and a 64-bit `usize` | **Proven** |
| **One of the peer's IDs is always in use** ([`CidQueue`](../kuic_cids/src/queue.rt)), for any frame that `kuic_frame` lets through. The queue holds [exactly the IDs that came and weren't retired](../kuic_cids/specs/Queue.antt), at most 5 | **Proven**, as an invariant of its type |
| **An ID of ours that was retired is never active again** ([`StaysRetired`](../kuic_cids/specs/State.antt)). Those that the peer may still use and those on their way are at most as many as it allowed, plus one while that one's frame retires expired ones ([`Fits`](../kuic_cids/specs/State.antt)), as RFC 9000 lets it | **Proven** |
| **A token reads back as it was written, and nothing else reads as one** ([`Token`](../kuic_tokens/src/token.rt)). Any other bytes give none. [`IncomingToken::check`](../kuic_tokens/src/incoming.rt) takes one only from its address and in its lifetime | **Proven**, given what a key promises |
| **A rate holds:** over any run of sends that [`Bucket::delay`](../kuic_settings/src/rate.rt) let through at one rate, all their bytes are at most the rate times the time, plus one second's worth, or the last send if that is larger ([`bounded`](../kuic_settings/lemmas/Bounds.antt)) | **Proven** |
| `validate` refuses exactly the settings that a peer would, and the defaults are valid | **Proven** |
| An ID that names a shard is accepted by the generator that made it. [SipHash-2-4](../kuic_tokens/src/siphash.rt) is [its definition](../kuic_tokens/specs) | **Proven** |
| That definition is the published one | **Tested** on [its 64 vectors](../../generated/kuic_ids/tests/siphash.rs) and against the [`siphasher`](https://crates.io/crates/siphasher) crate |
| What a key does. [`HandshakeTokenKey` and `HmacKey`](../kuic_tokens/src/crypto.rt) say what we ask of one, such as that it opens what it sealed and nothing else | Trusted. The tests' keys only mix bytes |
| What the log of used tokens answers, and the rate over a change of it by `set_rate` | **Tested** |
| The Rust that we translate it to answers as Rattle's interpreter and as `kuic`'s own files | **Tested** on [462 recorded inputs](moq.txt) in debug, release, AddressSanitizer and Miri ([only built](../../docs/testing.md#which-tests-run-on-32-bits) for wasm32 and armv7), and by `just parity kuic_ids` on 2 million random inputs of each kind |

**It differs from `kuic` in shape, not in its answers:**

- **Randomness and time are arguments.** The caller has to give secure bytes for tokens, reset keys and connection IDs. We prove nothing about them.
- `CidState` leaves out two branches of `kuic`'s that never run.
- `Bucket` counts what is missing instead of what is there, so it has no negative numbers.
- Comparing two reset tokens in constant time stays with the crypto provider.
- The old tag that `HashedConnectionIdGenerator` still knows is always the 64-bit one. On a 32-bit machine `kuic` computes another.

The congestion controller and `qlog` in a transport's settings aren't ported. We haven't compared speeds.
