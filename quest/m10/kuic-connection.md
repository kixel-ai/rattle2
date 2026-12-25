# [L] Give kuic's connection several paths

## Goal

A QUIC connection that both ends allow several paths opens, uses and abandons them as `kuic` does ([RFC 10069](https://www.rfc-editor.org/rfc/rfc10069)), and what is proven of one path holds of each. One that doesn't allow them costs nothing more than now.

## Plan

[The connection on one path](/rattle/kuic_conn/README.md#quic-connection) is done: proven, [translated to Rust](/rattle/kuic_connection/README.md#a-connection-for-rust), and compared with `kuic`. The quest's advisor ruled `split` into three parts, of which this is the last: see the decisions in https://github.com/kixel-ai/rattle2/pull/135.

- **Port** `multipath`, and what `connection` has for it, at the commit that `parity/kuic_connection` pins.
- [`Route<C>`](/rattle/kuic_route/src/route.rt) is one path with its IDs, and [`PathMap`](/rattle/kuic_paths/src/map.rt) can hold several, the first one inline. So [`Core`](/rattle/kuic_core/src/core.rt) gets a map of routes, and its four invariants hold of each. No trait is needed, nor a generic associated type, which the prover can't take.
- What no call undoes ([`Lasts`](/rattle/kuic_core/specs/Calls.antt)) then holds of each path, and [`Heard`](/rattle/kuic_conn/specs/Steps.antt) of a number on any of them.
- `forward`'s `replace_inner` becomes `Option::take` or a `Slot`.
- **In [`kuic_connection`](/rattle/kuic_connection):** `max_paths` in its `Config`, the calls and events that name a path, and `path` in what the TLS provider seals and opens, which is 0 now.
- **Compare with `kuic`** in the same lockstep: the scripts get a second path that opens, fails and is abandoned, and their network one weather for each. A difference on purpose is patched in `kuic` or stops a run by name, and has a test in [`differences.rs`](/generated/kuic_connection/tests/endpoints/differences.rs). [The model](/generated/kuic_connection/tests/endpoints/model.rs) gets a scene in which one path dies.

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
