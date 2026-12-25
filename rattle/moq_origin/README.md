# Origins

<!-- proven -->
| Claim | How we know |
|---|---|
| [moq's origin](#origins) serves a path by a route that stands, that the reader may see, and that no other such route comes before. Each front hears which of its routes are gone, and a listing's reader hears what the listing shows | **Proven** by Rattle, about the MIR of five crates, [in detail](#origins) |
| That origin decides the same as moq's own, with the routes that a listing picks and what a judge concludes | **Tested**, [in detail](#origins), on random scripts and in moq's own tests |
<!-- /proven -->

What [`moq-net`'s origin](https://github.com/moq-dev/moq/blob/2c067cc4821e546c96d6683da7357dbd63a26d1c/rs/moq-net/src/model/origin.rs) decides: which route serves a path, which [front](../moq_front/README.md#fronts) a request gets, and who hears of a change. Rust does all I/O, asks the routes, and says what came of it. Times are arguments, and nothing has a lock. moq doesn't use it yet.

| Crate | Decides | Ports |
|---|---|---|
| [`origin_route`](../origin_route) | Whom a route may serve, who may see it, how routes rank for a path, and which is the best | `origin.rs` |
| [`origin_index`](../origin_index) | The routes of each prefix by their rank, their stream, how late their run is, and the relays that they lead through | `origin.rs` |
| [`origin_table`](../origin_table) | Which routes there are, which one a path gets, and which streams a judge found silent | `origin.rs` |
| [`origin_fronts`](../origin_fronts) | Which front a request gets, what each front reads of the table, and whether an answer still counts | `origin.rs` |
| [`origin_list`](../origin_list) | What a listing shows, and what its reader has yet to hear | `announced.rs`, `follow.rs` and `origin.rs` |
| [`origin_judge`](../origin_judge) | That the copy which is read lags, or that its stream is silent while another one goes on | `standby.rs`, `rival.rs` and `origin.rs` |

[`moq_origin`](.) has what [safe Rust calls](src/routes.rt), and runs scripts.

| | |
|---|---|
| **No panic or overflow, and every step ends** (`#![total]`) | **Proven** |
| **The best route.** It stands, covers the path, may serve it, is one that the reader sees, and isn't among those that failed. No later run of its publisher and no closer way to its claim replaces it, and [none such comes before it](../origin_route/specs/Rank.antt). There is none only if no route is left, or if the first one serves nobody there and hides the others. A judge's verdict puts another one in its place, but never leaves a path without | **Proven**, but for the verdict's choice of another, which is just what [the specification](../origin_route/specs/Pick.antt) says |
| **The index changes no answer.** It has just the routes of the table. The walk through it gives what a look at every route that covers the path would | **Proven** |
| **A change stays at its prefix.** An announcement, an update, a withdrawal and a retraction file just the route that they should. The other routes there change at most in whether they may serve, and since when. Every front at or below the prefix is told, and any other would get the route that it had | **Proven** |
| **A request gets a front of the route that would serve it**, or hears why not: no route, a handler that stands back for what is published here, or no room | **Proven** |
| **A front hears just which of the routes that it left out are gone**, and the best of the others. `moq_front` relies on that | **Proven** |
| **Whether an answer still counts.** One for a front's best route comes too late if the route or the front has another stream by now, or the path has another stream or a later run. If the route has left, it still counts as long as nothing better has come. One for another route of the front, or for a judge's rival, comes too late if the route has left or has another stream, or whoever asked wants another one. A later run doesn't matter to these | **Proven** to be [what the specification says](../origin_fronts/specs/Fronts.antt), and **tested** to be what moq does |
| **A listing's reader hears what the listing shows now.** It hears of a start only if it knew no stream by the name, of a restart only for another one, and of an end only of the one that it knew. Once nothing waits, it knows the stream that is shown. At each prefix, that is of the best route which the listing's scope and its reader admit | **Proven** |
| **It decides the same as moq's origin** | **Tested** by `just parity moq_origin`, on 200,000 random scripts, and beside moq's in the 2,433 tests that `moq-net` has for its model |
| The Rust answers as Rattle's interpreter and as moq | **Tested** on [1,500 more recorded scripts](moq.txt), and 1,802 inputs, in debug, release and AddressSanitizer ([only built](../../docs/testing.md#which-tests-run-on-32-bits) for wasm32 and armv7), and on some of them in Miri |

**Only tested:** when a listing is in sync. Which other routes a front hears of, and in what order. `follow`. When a copy lags, which streams a judge watches, that it takes turns at all, and when it calls one silent. When a route goes stale, and which verdicts are dropped.

**We planted mistakes**, to see what each check is worth:

| In | Mistakes | Seen by |
|---|---|---|
| The code alone | 48 | The proof refuses 39. The recorded answers see 8 of the others, which are about what is only tested: a listing that picks nothing or is in sync at once, a judge with no turns, no streams or a late deadline, a front that hears of no other route or doesn't ask for them once it has a source, and a relay forgotten too early. [A test](../../generated/moq_origin/tests/late.rs) sees the last, a listing that shows routes after the origin's end |
| The code and its specification alike | 24 | Lemmas about the specification refuse 2, one of which let an earlier run of a publisher serve. The proof of an update refuses a third only because it names a step that is gone. The recorded answers see 15, and the tests of late answers there the other 6, which nothing saw before |
| The Rust that `mir2rs` makes | 43 | The recorded answers see 39, more random scripts one, moq's own tests one, and the tests of late answers one. A judge that keeps probes which have left only costs memory, which its proof bounds |

**What a peer can make it cost.** Peers choose how many routes a path has. [The index](../origin_index/src/index.rt) keeps those of each prefix in their order, as moq's table does, so a pick takes the first one that may serve. It looks at the others of its stream only if one of them is of a later run, or if that first route isn't the closest way to its claim. Instructions by Valgrind, for ours as Rattle compiles it, with this many claims at one prefix:

| | 1 | 100 | 1,000 |
|---|---|---|---|
| The best route for their own path | 1,706 | 1,922 | 2,391 |
| The same if all have one stream | 1,702 | 1,839 | 1,881 |
| moq's | 2,576 | 2,728 | 2,798 |
| A request for their own path | 3,821 | 4,076 | 4,568 |
| The same if all have one stream | 3,821 | 3,997 | 4,086 |
| A request for a path that they don't cover | 1,475 | 1,475 | 1,475 |
| Opening a listing | 7,396 | 9,303 | 17,795 |
| One more announcement, with no listing or front | 7,145 | 8,267 | 9,170 |
| The best route for a path below them, if all tie | 2,023 | 51,750 | 472,910 |
| moq's | 3,940 | 92,210 | 894,579 |
| moq's, if a listing has just that path as its root | 4,396 | 7,089 | 32,421 |
| A request for a path below them, if all tie | 5,975 | 58,451 | 488,179 |

So these still cost more with more routes, and each session has to limit its peer's:

- A path below claims that tie. A hash of the path says which of them is the first, so no one order holds for all paths. Those that rank lower cost nothing.
- Routes that rank first and that the reader doesn't see, and those of a stream with a later run.
- A request that finds nothing looks at every route which covers the path, to say why. moq does so too.
- An announcement or a withdrawal at a prefix that a relay has taken back goes over the hops of every route there.

A request picks once, twice if it names another stream than the best route's, and three times if a handler serves that. A change picks once for each listing that it reaches, and up to three times for each front.

| List | Bound |
|---|---|
| The fronts, and what finds them | `Bounds::fronts`, **proven** |
| What waits for a listing's reader | One change for each name that it knows or is shown, **proven** |
| What a lag has yet to see | 256 runs of frames, **proven** |
| What a judge keeps | Its probes, and the routes at its path, **proven** |
| The other routes that a front has heard of | As many as covered its path when that list last changed, **proven** |
| The relays that took a prefix back | As many as the routes there have hops, so none where no route is left, **proven** |
| The routes and their hops, the verdicts, the listings and the judges | The caller's. One limit for all would let a peer keep the others out, so each session has to limit its peer |

**Left out:** the rule by which a claim of moq-lite-07 replaces a route of moq-lite-06 while relays migrate, that version's holds and quarantine, mounts, interests, replay, and feeds of frame headers.
