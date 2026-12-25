# Routes

<!-- proven -->
| Claim | How we know |
|---|---|
| [moq's route layer](#routes) never panics, overflows or reads out of bounds, and always ends. No route that a router heard, uses or sent leads through itself or crosses more than 32 nodes | **Proven** by Rattle, about its MIR, [in detail](#routes) |
| It does the same as `kixel-net` and `moq-net` | **Tested**, [in detail](#routes). That relays settle on the same routes is proven in Agda by `kixel-net`, and not here |
<!-- /proven -->

The route layer of `kixel-net` at [`e54eebe`](https://github.com/moq-dev/moq/tree/e54eebe875009541acfb8c8ca45a0dfe40c4c987): how relays tell each other which broadcasts they reach. [`kixel_route`](../kixel_route) is the rule for one route or claim, [`kixel_relay`](../kixel_relay) the router that keeps them, [`kixel_node`](../kixel_node) the node that sessions share, with its outbox and GOAWAY, and [`moq_net`](../moq_net) what `moq-net` adds. [`moq_route`](.) is what Rust can call: [the node and a session's drain](src/node.rt), with plain values in place of the types that keep an invariant. No contract says that these stand for the right ones, so that is only **tested**, by the recorded calls. All of it has one owner and no I/O, where `kixel-net` has a lock and wakers.

| Claim | How we know |
|---|---|
| Every function ends, and none panics, overflows, or reads out of bounds, whatever the messages and their order | **Proven** by Rattle, for `usize` of 32 and 64 bits |
| Each step on a route or a claim is [the rule](../kixel_route/specs/Rule.antt): offering, taking, exporting, adopting, joining and ordering | **Proven**, for paths of any length. `kixel-net`'s Kani harnesses say it up to a few hops, and at the limit |
| No route that follows the rule meets a node twice or crosses more than 32, even if every node acts on old news, and no relay is twice on a claim's chain | **Proven** [of the rule](../kixel_route/proofs/Rule.antt): `walk-has-no-loop`, `walk-is-short` and `adopted-has-no-loop` |
| No link improves a route, and one that costs something makes it worse | **Proven** of the rule. It's what `kixel-net`'s Agda proof of convergence needs of it |
| Relays settle on the same routes, whatever is late or lost | Proven in Agda by `kixel-net`, and **not here**. But [its rule is ours](#the-rule-of-the-agda-proof) |
| Every lookup by prefix finds what a scan of the whole map does | **Proven** of [all of them](../kixel_route/src/prefix.rt), for any map or set, also of those that go on from where the last one stopped and take a part at a time. So is that no `Path` ends in a `\` that escapes, since such a text would have nothing below it. Beyond that, only what `Path::new` makes is **proven** to be a valid path: of the other ways to make one, it's **tested** |
| The router's steps for a route are the rule: what it may use of a neighbour's, the least of those by its order, and what it offers on | **Proven** of [`usable`, `reselect` and `offer_for`](../kixel_relay/src/routes.rt) |
| No route that a router heard, uses or sent leads through itself or crosses more than 32 nodes | **Proven**, always: it's an invariant of [`Routes`](../kixel_relay/src/table.rt), which owns them all. A route it sent ends with this node, which is on it nowhere else, unless as its own marked identity, where that route starts |
| The router takes these steps whenever it should, its 15 or so indexes agree, and a neighbour is sent what `Routes` says it was | **Tested** |
| The router's steps for a claim, and the node, keep to the rule | **Tested**. They call the proven steps, but their own proofs only say that they end and don't panic |
| [What a peer asks for](#asking-below-many-claims) queues at most one message at once, however many claims lie above its prefixes. The rest is queued as the peer reads, a part of 64 claims at a time and at most two messages for each | **Proven** of [`defer` and `work_off`](../kixel_relay/src/backlog.rt), for a peer that trades no routes. That the work grows no faster than that is **tested** |
| Restating claims stops because nothing is left, and not after its limit of turns | **Tested**: `Router::is_settled`. `kixel-net` has no limit |
| All of it does the same as `kixel-net` and `moq-net` | **Tested** by `just parity moq_route`: 100,000 random scripts for each of five parts in each run. They reach 94% of the lines of `kixel-net`'s router, 91% of its outbox's and 83% of its node's, whose rest is mostly for tunnels. We planted five mistakes, such as an edit that is told all at once, a part of 63 claims, and a count that never goes down, and it saw each |

## The rule of the Agda proof

`kixel-net` proves in Agda that relays settle, for a rule that it states there. `just route-algebra` translates that rule to AnTT, and Rattle's prover checks that ours equals it.

| Step | How we know |
|---|---|
| Agda's rule converges | **Proven** by `kixel-net` in Agda. We don't run Agda |
| [`AgdaRoute.antt`](../kixel_route/proofs/AgdaRoute.antt) and [`AgdaClaim.antt`](../kixel_route/proofs/AgdaClaim.antt) are Agda's rule | **Tested**. [`agda.py`](../agda.py) writes them from `Route.agda`, `Claim.agda` and `Increasing.agda`, and refuses what it doesn't know. What Agda's libraries and `Order.agda` define is [by hand](../kixel_route/proofs/Agda.antt). The translation gives Agda's result in all 649 cases that tie the proof to `kixel-net`'s router |
| Our rule for a route is that one: a node's own, each step, and the better of two | **Proven** for [every route that nodes can hold](../kixel_route/proofs/BridgeRoute.antt), of any length and over any link |
| Our rule for a claim is that one: given by its publisher or across a grant, taken over a route in a domain, and the better of two | **Proven** for [every claim within the limits below](../kixel_route/proofs/BridgeClaim.antt) |
| The code's steps are our rule | **Proven**, as above. For a route, so are the router's own steps. That it takes them whenever it should is **tested** |

The proofs that the rules are equal assume, and don't show of the router, that:

- A session that is closed by name is below a floor too. Agda knows only floors. `kixel-net` tests this.
- No next hop is in use yet. The router prefers that one among equals, and the order in `Route.agda` has no such thing. `kixel-net` proves in `Sticky.agda` that the rule still settles with it, which we don't translate.
- Two routes to choose from come from different neighbours, and two claims differ in their claimant or giver.
- A priority is at most 127, as an `i8` is.
- A claim's cost stays below its cap of 2^62 - 1, where ours saturates and Agda's goes on.
- A claim's chain names no relay twice, and one taken within a domain ends with its announcer and doesn't name the receiver, which Agda refuses and ours doesn't.

Agda has no unavailable claims, so nothing here speaks of those. Its down links and the step in which a publisher sets a claim's run have no counterpart in our rule.

**The Rust is tested** on [600 recorded scripts](moq.txt), in debug, release and AddressSanitizer ([only built](../../docs/testing.md#which-tests-run-on-32-bits) for wasm32 and armv7). Rattle's interpreter runs a third of them, and Miri a few of each.

**A GOAWAY speaks only of its session.** What the peer gives over that one ranks last from then on, and other sessions to the same peer rank as usual. A session that this side leaves ranks last at both ends. That the routes over a session with such a mark rank as draining, those it gives and those it is offered, is **proven**, as part of the router's steps above. That each of the two sets just that mark, and at once, is **tested** by those scripts. Older relays say `DRAIN` of a whole node. The router checks it and does nothing, and ours never sends one: [`Answer`](../session_answer/src/answer.rt) has no code that writes it.

## Asking below many claims

A peer that asks for many prefixes below the same claims is told each claim at each prefix. Both `kixel-net` and our port once queued all of that as the edit came in, whether or not the peer ever read it. moq fixed that [as a vulnerability](https://github.com/moq-dev/moq/pull/13366), and we ported it. What one edit costs, in instructions of the translated Rust:

| | Before | Now |
|---|---|---|
| 16 prefixes below 64 claims | 17,634,613 | 140,608 |
| 1,024 prefixes below one claim | 27,732,114 | 13,604,578 |
| 1,024 prefixes below 64 claims | 1,335,400,463 | 13,576,908 |

- **The contract of `defer` would have caught it.** It lets an edit add one message to what is queued, and fails once we put the old step back.
- **It counts messages, and not work**, so [a test](../../generated/moq_route/tests/edits.rs) counts how often memory is taken. For an edit that is the same below one claim and below 64, and for one read it is the same with 16 prefixes and with 1,024. The old code took it 40,079 and 1,352,866 times for 1,024 prefixes.
- **A peer that reads it all** costs 619 million instructions for that last row, and `kixel-net` 701 million. `just rs-bench moq_route` has these, and what a change of a claim and the end of the session cost.
- **What is told is still held for each prefix**, so [a session has a limit](../moq_session/README.md#sessions) for it.
