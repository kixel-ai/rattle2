# [M] Port and prove kuic's connection IDs, tokens and settings

## Goal

The small parts that recovery, the connection and the endpoint all stand on are proven: which connection IDs are in use, what a token says, what the limits are, and how a connection is held to a rate.

## Plan

- Port `cid_queue`, `cid_state`, `cid_generator`, `token`, `limits`, `rate`, and the plain settings in `config/transport`, such as those for `mtud` and `ack_frequency`. This has to come first, since `spaces` uses `cid_queue`. Keep each crate under 1,000 lines, on [`kuic_fields`](/rattle/kuic_fields) and [`kuic_base`](/rattle/kuic_base).
- **Prove:**
  - The queue of a peer's connection IDs always has an active one, on an array of `Slot`s, for any frame that [`kuic_frame`](/rattle/kuic_frame) lets through.
  - An ID of ours that was retired is never active again, and at most as many are active as the peer allowed.
  - Reading a token that was written gives it back, and reading any bytes ends without a panic.
  - The bucket of `rate` never lets through more than its rate and burst.
- Write SipHash-2-4 in Rattle for `cid_generator`, and test it against its published vectors and the `siphasher` crate.
- The cipher and the comparison in constant time stay behind `kuic`'s traits. Randomness and time are arguments, and the caller gets secure bytes for tokens, reset keys and connection IDs.
- Take the `klaw` models of `cid_queue` and `cid_state`, and the Kani proofs of `token`, as statements to prove.
- Compare with `kuic` on random scripts. Test the translation in debug, release, ASan, Miri, `wasm32` and `armv7`, and track the files in `rattle/moq.tsv`.
- Plant a queue that retires its last ID, a retired ID that comes back and a token whose length is trusted.

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
