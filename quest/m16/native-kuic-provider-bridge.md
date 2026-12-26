# [M] Bridge native TLS and QUIC crypto into kuic_provider

## Goal

Give `kuic_endpoint` and `kuic_connection` an audited native `kuic_provider` implementation backed by `native_crypto` and `native_ffi`, so a native endpoint can make and retire real QUIC Initial, Handshake, and 1-RTT keys and a real `Session`/`Keeper` without the zero-valued stand-in. Refuse unsupported provider operations instead of returning plausible zero keys or tokens.

## Plan

- Replace the native relay's `kuic_provider` stand-in path with a small x86-64 Linux foreign seam that implements the provider's TLS session, packet/header key, randomness, Retry-tag, Initial HKDF, token sealing/opening, freshness, and signature operations. Reuse `native_crypto` key wrappers and `rustls`/`rind` primitives where they have the required QUIC semantics, and add explicit foreign contracts and axioms for operations Rattle cannot prove.
- Keep provider entries opaque and linear at the Rattle boundary. Define when endpoint, connection, session, and Keeper handles are created, borrowed, transferred, and ended. The new native seam may fail loudly after `end` for the six operations that require a live entry (`is_retry`, `open`, `seal_token`, `open_token`, `sign`, and `random`), instead of returning a plausible answer. Keep `stand-ins/src/provider.rs` and its existing quiet-missing-entry contract unchanged for the interpreter and `mir2rs` path. Do not expose a raw table or permit a native entry to outlive its owner.
- Cover QUIC v1 Initial HKDF and Retry/token behavior against `kuic`'s reference implementation, including client/server Initial keys, Retry integrity tags, address tokens, NEW_TOKEN freshness, and key-phase changes. Add negative cases for wrong destination IDs, malformed packets, expired or reused tokens, missing keys, and ended handles.
- Exercise the adapter through `kuic_endpoint` and `kuic_connection` and compare every translated function with Rattle's interpreter. State in the verdict exactly which MIR is proven and which foreign `rustls`/`rind`/randomness behavior is only tested.


## Related

- [/rattle/kuic_provider](/rattle/kuic_provider) - current stand-in declarations and contracts
- [/rattle/native_crypto](/rattle/native_crypto) - existing TLS and packet/header key wrappers
- [/rattle/native_ffi](/rattle/native_ffi) - existing foreign seam and axiom boundary
- [/native](/native) - generated Rust and UDP/TLS implementation

## Hosts

- linux - native Rattle and the foreign rustls/rind implementation run on x86-64 Linux
- x86_64
