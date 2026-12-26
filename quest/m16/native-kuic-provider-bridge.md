# [M] Link the native provider to the QUIC cores

## Goal

Give a native x86-64 Linux `kuic_endpoint` and `kuic_connection` the owned keys, TLS session, Keeper and randomness from [`native_kuic_provider`](/rattle/native_kuic_provider). Prove and run both cores together in a native image with no calls to the zero-valued [`kuic_provider`](/rattle/kuic_provider) stand-in.

## Plan

- [The foreign adapter](https://github.com/kixel-ai/rattle2/pull/441) already exercises QUIC v1 Initial, Handshake and 1-RTT keys, key updates, Retry, token protection, freshness and signatures in [`native_ffi`](/rattle/native_ffi). The translated endpoint and connection tests exercise the [same Rust code](/native/src/provider.rs) through the test table. The native cores still need to call the typed adapter directly.
- Change the provider contracts used by the cores to accommodate checked outcomes. Pinned Rattle cannot put a `Model` on an opaque foreign type or import ghost types in a foreign signature. Keep the deterministic equations of [the interpreter](/rattle/kuic_provider/specs/Lib.antt) out of the foreign axioms. Preserve interpreter and `mir2rs` behavior, including the quiet missing-entry contract in [the test table](/stand-ins/src/provider.rs).
- Move the linear Keeper into the endpoint and each Session into its connection. Transfer each level's keys once and retire them with the level. Cover randomness, NEW_TOKEN issuance, multipath support and refusal, TLS errors and connection teardown. Never expose a numeric native handle. Keep uses of `is_retry`, `open`, `seal_token`, `open_token`, `sign` and `random` after owner consumption unrepresentable.
- Drive the native endpoint and connection through Retry, a handshake, protected traffic, key changes and token reuse. Refuse malformed packets, missing keys and unsupported operations. Compare every translated function with Rattle's interpreter. Separate the native MIR verdict and its foreign axioms from the tests of cryptography and the executable.

## Related

- [Endpoint](/rattle/kuic_endpoint) - admission and secrets
- [Connection](/rattle/kuic_connection) - TLS and packet protection
- [Native provider smoke test](/rattle/native_ffi/src/provider.rt) - the current native call site

## Hosts

- linux - native Rattle and the foreign rustls/rind implementation run on x86-64 Linux
- x86_64
