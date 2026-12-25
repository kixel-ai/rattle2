# A relay that leaves

<!-- proven -->
| Claim | How we know |
|---|---|
| [A relay that is replaced or stopped](#a-relay-that-leaves) gives each session one GOAWAY and one deadline, stops accepting only once its successor has confirmed all sockets, and ends a link's old connection only once the new one serves | **Proven** by Rattle, about its MIR, for any number of sessions, sockets and links |
| Two relays that hand sockets over never leave one without an owner, whichever of them is killed when | **Tested**, on every small schedule, [but for what no step can prevent](#a-relay-that-leaves) |
| It does the same as `moq-relay` | **Tested**, [in detail](#a-relay-that-leaves) |
<!-- /proven -->

What [`moq-relay`](https://github.com/moq-dev/moq/tree/b4a2b70402c241f63eccb6137e95ab20c5137caa/rs/moq-relay) decides when it is stopped, when a new one takes its place, which other relays it dials, and when the token of such a link changes. Each part has one owner and gets the time as an argument. Rust carries out what it says: DNS, TLS, GOAWAYs on the wire, Unix sockets and file descriptors stay there.

| Crate | Decides | Ports |
|---|---|---|
| [`moq_drain`](../moq_drain) | Who gets a GOAWAY, who is closed, and when a drain is over. The links to other relays may have a drain of their own, and one session can have to reconnect while the relay goes on | [`shutdown.rs`](https://github.com/moq-dev/moq/blob/b4a2b70402c241f63eccb6137e95ab20c5137caa/rs/moq-relay/src/shutdown.rs), and what `drain` in [`relay.rs`](https://github.com/moq-dev/moq/blob/b4a2b70402c241f63eccb6137e95ab20c5137caa/rs/moq-relay/src/relay.rs) and a lease in [`connection.rs`](https://github.com/moq-dev/moq/blob/b4a2b70402c241f63eccb6137e95ab20c5137caa/rs/moq-relay/src/connection.rs) do with it |
| [`moq_dial`](../moq_dial) | Which relays are dialed, and when a dial starts, changes or stops, as the configuration, the API's list, handles and the local network ask | `DialSources` and `DialMap` in [`cluster.rs`](https://github.com/moq-dev/moq/blob/b4a2b70402c241f63eccb6137e95ab20c5137caa/rs/moq-relay/src/cluster.rs) |
| [`moq_handoff`](../moq_handoff) | Which sockets the old relay sends, when it stops to accept, and what the new one adopts | [`handoff.rs`](https://github.com/moq-dev/moq/blob/b4a2b70402c241f63eccb6137e95ab20c5137caa/rs/moq-relay/src/handoff.rs) |
| [`moq_rotate`](../moq_rotate) | When a link asks, dials, waits, and lets its old connection go | `run_remote_session` and `Redial` in [`cluster.rs`](https://github.com/moq-dev/moq/blob/b4a2b70402c241f63eccb6137e95ab20c5137caa/rs/moq-relay/src/cluster.rs) |

[`moq_relay`](.) is the program that runs them on scripts.

| | |
|---|---|
| **No panic or overflow, and every call ends** (`#![total]`), for a 32-bit and a 64-bit `usize` | **Proven** |
| **A drain has one deadline**, fixed when it starts, over any run of calls ([`one_deadline`](../moq_drain/specs/Theorems.antt)). Each GOAWAY says how much of that is left, also to a session that is served later. From the deadline on, nobody gets in, and `next` names each session that is still open until none is left that wasn't closed. A link that is still being dialed ends as soon as the drain starts ([`Does`, `IsQuiet`](../moq_drain/specs/Drain.antt)) | **Proven**, if Rust calls `next` at the deadline and closes what it names |
| **No session gets two GOAWAYs**, and one that was open when it stopped waiting for its own got exactly one ([`at_most_one`, `exactly_one`](../moq_drain/specs/Theorems.antt)) | **Proven**, for any number of sessions |
| **A drain is over once the last session has left**, and stays so. Nobody gets in after that | **Proven** |
| **A session that has to reconnect** gets its one GOAWAY and a deadline of its own. A drain that starts meanwhile sends no other, closes it by the sooner of the two deadlines, and counts it as forced if one of them had to ([`Reconnects`, `is_forced`](../moq_drain/specs/Drain.antt)) | **Proven**, if Rust also calls `next` when `wake` says so |
| **With two drains, each session is in exactly one.** The first never sends a link a GOAWAY, and admits nobody new on a public port once it has started. A dialed link is released early only when neither has an accepted session open. Over any run of calls on both, each keeps its own deadline and nobody gets two GOAWAYs ([`Drains`](../moq_drain/src/drains.rt), [`one_of_both`, `own_deadline`](../moq_drain/specs/Pair.antt)) | **Proven** |
| **Each relay that a source wants has one dial, and no other has any.** A relay never dials itself. If the source that the dial follows lets go, the first that is left takes over: the configuration, the API, a handle, the local network ([`Dials`](../moq_dial/src/dials.rt), [theorems](../moq_dial/specs/Theorems.antt)) | **Proven** |
| **A dial always has the newest target**, and only other rights replace it. One that gave up starts again once more than its token changed. Once the links' drain has started, no source changes the set | **Proven**, if Rust reports with `ended` that a dial gave up before it tells of the next change |
| **A stranger on the local network can't fill the set.** It has at most as many relays from there as the caller says, and finds them by SipHash, whose seeds Rust has to draw at random. Rust also has to limit how long a name and an address from there are. The other sources belong to the operator, so nothing limits them | **Proven**, but for how well SipHash spreads names |
| **The old relay accepts on all its sockets until the new one confirms**, which counts only after all were sent. That stays so if the new one stops halfway ([`Giver`](../moq_handoff/src/giver.rt)) | **Proven** |
| **A new relay that hangs is given up** at a time that is fixed when it connects. Until then the old one neither drains for want of a successor nor gives its sockets to be closed, as the new one may have yet to receive some | **Proven**, if Rust calls `due` when `wake` says so |
| **The new relay can confirm only with all sockets**, and gives each on or back to be closed: to the listener that asked, or as not wanted ([`Taker`](../moq_handoff/src/taker.rt)) | **Proven** |
| **A link's live connection goes only when a new one serves**, by a deadline of its own. Whatever else happens to its token or its dials, the live one stays, unless it ends by itself or the relay stops ([`Rotation`](../moq_rotate/src/rotation.rt)) | **Proven** |
| **Only an answer to the newest token counts.** Each ask has a number, and an answer to an older one changes nothing, or the link would settle on a token that the peer refused | **Proven** |
| **No connection, socket or dial is lost.** A contract says where each goes, and the crates don't know that one can be dropped, so the compiler refuses code that does | **Proven**. Rust still has to close what it is given |
| **Two relays never leave a socket without an owner**, the old one goes only once the new one serves or nobody takes over, and the handoff ends if nobody is killed, stopped or slow | **Tested** by [`klaw`](../../generated/moq_relay/tests/handoff.rs), on every schedule of three sockets, up to three new relays in a row, up to two kills, a relay that is slow, and an old one that is left or stopped at any time. It has to find three bugs: both relays close the sockets, the new one confirms before it serves, and the old one exits while the new one is taking over |
| The Rust answers as Rattle's interpreter and as `moq-relay` | **Tested** on [1,200 recorded scripts](moq.txt) and [2,982 inputs](mir/cases.txt) in debug, release and AddressSanitizer ([only built](../../docs/testing.md#which-tests-run-on-32-bits) for wasm32 and armv7), on some of them in Miri, and by `just parity moq_relay` on 1,000 random scripts of each of six kinds, with `moq-relay`'s own sessions, simulator and Unix sockets |

**What no step can prevent:** if the old relay is killed before the new one has the sockets, the system closes them. The old relay also goes by what the new one said, even if that one has been killed since. `klaw` leaves both out.

**Not compared with `moq-relay`:** the time limit of a successor, which moq doesn't have, the deadline of a replaced connection that still carries something, and what a link does when its live connection ends by itself. Then the one that is being set up is the live one, and if that fails, the link has ended too. Rust has to say so with `lost`, and not with `failed`. Nor are a report that a dial gave up which comes after another has replaced it, and the limit on the local network, which moq doesn't have.

**It differs from `moq-relay`:**

- It gives up a successor that hangs, and drains then if its stand-in has left. In moq, [a successor that connects and never answers](https://github.com/moq-dev/moq/issues/13473) keeps the old relay from draining. `just parity moq_relay` shows both.
- A session whose handshake ends after the deadline is refused. moq serves it, and closes it at once.
- While it dials a connection with a new token, the live one isn't given that token too. moq does that and ignores the answer.
- If a link's live connection ends by itself, those that it replaced are given back with their deadlines. moq drops them.
- It dials at most as many relays from the local network as the caller says, and refuses the rest. moq has no limit.

**What stays in Rust:** mDNS, fetching the API's list, and bringing each relay's URL to one spelling, by which the set knows it.
