# [L] Port moq-net's reconnect policy, proven to dial once, wait and end

## Goal

What `moq-net` decides about a connection runs as proven sans-IO steps in Rattle: which address to dial, how long to wait, how to follow a GOAWAY, when to move back from a fallback, and when to give up. Native clients and relays could then share one proven policy, and so could browsers later.

Not in scope: URLs, DNS, TLS and the dials themselves, tokens and the queue of [`Dials`](https://github.com/moq-dev/moq/blob/b4a2b70402c241f63eccb6137e95ab20c5137caa/rs/moq-net/src/reconnect/dials.rs), and the text of errors. They stay in Rust. So does replacing `moq-net`'s own file, which needs the maintainer's word in `moq`.

## Plan

- **Port** [`reconnect.rs`](https://github.com/moq-dev/moq/blob/b4a2b70402c241f63eccb6137e95ab20c5137caa/rs/moq-net/src/reconnect.rs) and [`redirect.rs`](https://github.com/moq-dev/moq/blob/b4a2b70402c241f63eccb6137e95ab20c5137caa/rs/moq-net/src/reconnect/redirect.rs) from what is on `main` then, as `moq` plans to replace `once` by a mode, and pin both in the `[oracle]` of its crate's `snek.toml`. Its private `Core` has one owner already, and asks for sessions and tokens by two traits. Port that, and leave `Reconnect` around it in Rust. Where it asks for tokens, ours asks Rust by an action and waits for the answer as an event.
- **Start** with `just migrate FROM TO --rust`, as [the guide](/rattle/GUIDE.md#port-in-the-dialect-of-rust-first) says. That proves memory safety only, and all below comes on top. Split it into two crates under 1,000 lines each: the waits and the redirect rule, and the policy itself.
- **Shape:** events come in, and `next(now)` gives one action. Sessions are linear handles that the policy gives back, as the links of [`moq_rotate`](/rattle/moq_rotate). An address is a number and the facts that Rust parsed from its URL. Time and dice are arguments. `moq_rotate`'s own `Backoff` has fixed limits and another jitter, so it doesn't fit as it is.
- **Prove**, besides `#![never_panics]` and `#![total]`:
  - **One dial:** at most one dial or probe is in flight, and each ends exactly once: by its answer, or by `Abandon` or the end of its session.
  - **Two sessions at most,** the live one and its predecessor. Each is given back exactly once. The predecessor ends only when it closes, its time is up, the live session gets a GOAWAY too, or its replacement is established, has its peer's announcements and nothing is left on the old one. The time after a peer's GOAWAY never grows, and a session that we left by ourselves serves until a replacement is established.
  - **Bounded waits:** each wait is within the jitter's range of a delay that grows to its cap. Only a session that was established and healthy, outside a loop of redirects, resets the delay. The window for giving up starts again then, or after the wait for a peer that restarts.
  - **No busy loop:** each `Wait` ends later than `now`, and a bounded number of actions comes between two waits or events. Between two walks over the addresses there is a wait, a healthy session, or a redirect from the predecessor's peer, which is followed once. An `initial` of zero turns waiting off by choice, so the clause names it.
  - **No lost end:** a GOAWAY or close that arrived is acted on, or its session is already on its way out. `Done` comes exactly once, with no session or dial left behind, and nothing is asked after it.
  - **Fail fast:** before the first established session, a failed walk or a close ends the policy, unless the caller asked for retries.
  - **Where it dials:** only the addresses it was given, or one that an accepted redirect named. A redirect is accepted only within its rule: no weaker scheme, and the limits on hosts, local addresses and pinned certificates. One that the live session's peer names against that rule ends the policy. A loop is reported only where an address really came twice.
- **Compare** with `moq-net` on random scripts of answers, GOAWAYs, closes and times, with the same dice for both. Then put the port under `moq-net`'s own `reconnect/tests.rs` and its `klaw` model, as `just parity moq_relay` does for the relay, and see both fail on a planted mistake. The Rust is only tested: in debug and release, under ASan and Miri, and on `wasm32` and `armv7`.
- **Say in the README** what holds only if the caller does its part: polls by the time of each `Wait`, and reports each answer, GOAWAY and close.
- **Later:** browsers have a second policy by hand, `js/net/src/connection/reload.ts`. Once [Rattle becomes plain TypeScript](/quest/m14/README.md), the same core can replace it. Shape the actions for that, with no Rust types in them.

## Related

- [moq-lite's control streams](/quest/m11/moq-lite-control.md) - reads the GOAWAY that this policy follows
- [Resume an origin](/quest/m11/moq-origin-resume.md) - keeps tracks going over the handover

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
