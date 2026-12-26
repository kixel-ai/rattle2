# [S] Link the native provider to the QUIC cores

## Goal

Link a native x86-64 Linux `kuic_endpoint` and `kuic_connection` to the tested owned provider adapter from [PR #441](https://github.com/kixel-ai/rattle2/pull/441). Prove and run both cores together in a native image with no calls to the zero-valued [`kuic_provider`](/rattle/kuic_provider) stand-in.

## Plan

- Decided 2026-12-26 (maintainer, /quest-back): ✅ split the tested linear opaque native adapter into [PR #441](https://github.com/kixel-ai/rattle2/pull/441) and leave this quest responsible for linking `kuic_endpoint` and `kuic_connection` to it. Pinned Rattle forbids `Model` on extern opaque types and parametric foreign axioms. Rejected: forcing the core integration into PR #441 or adopting stand-in equations as native axioms.
- Change the provider contracts used by the cores to accommodate checked outcomes. Keep the deterministic equations of [the interpreter](/rattle/kuic_provider/specs/Lib.antt) out of the foreign axioms, and preserve interpreter and `mir2rs` behavior, including the quiet missing-entry contract in [the test table](/stand-ins/src/provider.rs).
- Give the endpoint and each connection the adapter's linear Keeper, TLS Session and randomness. Transfer each level's keys once and retire them with the level. Keep uses after owner consumption unrepresentable, and retain checked failure statuses at the `#[total]` native boundary.
- Drive the native endpoint and connection through Retry, a handshake, protected traffic, key changes, token reuse, malformed packets, missing keys and teardown. Compare every translated function with Rattle's interpreter. Separate the native MIR verdict and its foreign axioms from the tests of cryptography and the executable.

## Related

- [Endpoint](/rattle/kuic_endpoint) - admission and secrets
- [Connection](/rattle/kuic_connection) - TLS and packet protection
- [Native provider adapter](/rattle/native_kuic_provider/src/lib.rt) - landed in PR #441

## Hosts

- linux - native Rattle and the foreign rustls/rind implementation run on x86-64 Linux
- x86_64
