# [M] Prove a relay's two drains and its set of links to dial

## Goal

What `moq-relay` decides about its cluster is proven to the end: clients leave before the links to other relays do, a session that has to reconnect gets the same goodbye as in a drain, and each peer has one link for as long as anyone wants it.

Not in scope: mDNS, fetching the peer list, sockets and tasks, which stay in Rust.

## Plan

Port from `moq` at [b4a2b704](https://github.com/moq-dev/moq/tree/b4a2b70402c241f63eccb6137e95ab20c5137caa/rs/moq-relay/src), where [the rest](/README.md#a-relay-that-leaves) came from.

- **Two drains** (`shutdown.rs`): an embedder can give the links a drain of their own, `cluster_shutdown`. Put two [`Drain`](/rattle/moq_drain/src/drain.rt)s in one owner, one for clients and one for links, and with one drain for all, today's behavior stays. **Prove:**
  - Each session is in exactly one of the two.
  - The first drain gives no link a GOAWAY, and admits nobody new from its start on.
  - Each drain keeps its own deadline, and all that `moq_drain` promises.
  - A dialed link is released early only when neither drain has an accepted session open.
- **A session that has to reconnect:** `Reason::Reconnect` ends a lease (`moq-auth/src/lease.rs`), and has nothing to do with dialing again. The session gets a GOAWAY and a deadline of its own while the relay goes on. Add that as a step of `moq_drain`. **Prove** that a drain which starts meanwhile sends it no second GOAWAY and can only shorten its time, and that the drain counts it from then on.
- **What to dial** (`DialSources` and `DialMap` in `cluster.rs`): a crate of its own, which says when to start, stop or change a dial, and leaves the task to Rust. A peer can be wanted by the configuration, the API's list, a handle or mDNS. **Prove:**
  - A peer has at most one dial, and an entry exactly as long as a source wants it. The relay never dials itself.
  - When the active source lets go, the most durable one that is left takes over, in that order.
  - A change of token or address reaches the running dial, and only a change of rights replaces it. A dial that gave up starts again once more than its token changed.
  - Once the links' drain has started, the set stays as it is.
  - Key the map by `SeededState::tag`, as peers on the LAN choose their names.
- Compare each part with `moq-relay` on random scripts by `just parity moq_relay`, and test the Rust as [`moq_relay`](/rattle/moq_relay)'s is. Then the README has nothing left to call not ported there.

## Closes

- [Port what is left of moq-relay's cluster: its second drain, a lease that reconnects and the dial set](https://github.com/kixel-ai/rattle2/issues/160)

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
