# One path of moq-transport

<!-- proven: ietf_requests ietf_setup -->
| Claim | How we know |
|---|---|
| [`moq_ietf_session`](#one-path-of-moq-transport) takes finite, panic-free steps without IO, bounds the stream buffers and groups waiting for a track alias, orders messages and ends each stream once | **Proven** by Rattle, about its 64-bit MIR, [in detail](#one-path-of-moq-transport) |
| [`ietf_setup`](../ietf_setup) terminates without panicking. The local [`ietf_requests`](../ietf_requests/src/request.rt) allocator keeps client IDs even and server IDs odd, advances strictly and returns only IDs below 2^62. [Its count](../ietf_requests/src/updates.rt) of a peer's updates under way never passes the 16 that we advertise | **Proven** by Rattle, about its 64-bit MIR |
| [Peer request admission, stream ownership, queue progress and GOAWAY](#requests-and-goaway), [namespaces and offered tracks between two sessions](#namespaces-and-offered-tracks), two endpoints coming to rest and interoperation with `moq-net` | **Tested** |
<!-- /proven -->

The IETF `moq-transport` counterpart to [`moq_session`](../moq_session/README.md#sessions), implementing draft 23 (the newest that `moq-net` speaks): SETUP, SUBSCRIBE and its answer, groups with their objects, updates, an unsubscribe and PUBLISH_DONE, namespaces, and tracks that a publisher offers, from both sides.

- [`ietf_tracks`](../ietf_tracks) publishes a track to a peer or takes one from it, knows the tracks by their aliases, and has the messages. It runs on the engine and on `session_parts` and `session_tracks`, as [`moq_session`](../moq_session/README.md#sessions) (`moq-lite`) does.
- [`moq_ietf_session`](.) gives each stream its role, in the same [`session_streams`](../session_streams). [`ietf_setup`](../ietf_setup/src/setup.rt) advertises MAX_REQUEST_UPDATES and checks PATH and AUTHORITY. [`ietf_requests`](../ietf_requests/src/request.rt) allocates local request IDs.
- [`ietf_namespaces`](../ietf_namespaces/README.md#namespaces-of-moq-transport) has the namespaces of either side, and [`ietf_publish`](../ietf_publish/README.md#tracks-that-a-publisher-offers) the lists of tracks and what a PUBLISH offers.

A group can overtake the SUBSCRIBE_OK that names its track. Its stream then waits, with nothing read after the header, so its bytes stay with the transport. At most 16 do, so that strays never take most of the 64 streams that groups may have. They wait for a second, as in `moq-net`, and only while a SUBSCRIBE, or the update that resumes an offered track, has no answer. One more is stopped.

| Claim | How we know |
|---|---|
| Every step ends, and none panics, overflows or reads out of bounds, whatever a peer sends and whatever the order of calls | **Proven** by Rattle |
| A session has at most 256 streams, and buffers at most 65,553 bytes from the peer and 8,192 for it on each. It offers at most 256 tracks. Its count of each kind of stream never passes a quarter of them | **Proven** ([`held`](../session_streams/src/streams.rt), [`Offers`](../ietf_publish/src/offers.rt)). That the count is right is **tested** |
| At most 16 streams wait for an alias | **Proven** ([`Aliases`](../ietf_tracks/src/alias.rt)). That each goes on, or is stopped in time, is **tested** |
| `due` is later than now | **Proven** ([`due`](src/session.rt)). That the session then does the right thing is **tested** |
| Once the peer broke the protocol, each `next` ends a subscription of ours or closes the connection, and does nothing else, so the connection closes after at most one more call than there are subscriptions | **Proven** ([`IsLast`](specs/Lib.antt)) |
| When a subscription's groups wait for a stream, it has said SUBSCRIBE_OK, or heard REQUEST_OK to its PUBLISH, and answered each update that it read | **Proven** ([`pump`](../ietf_tracks/src/publish.rt)) |
| A message is only written where the protocol allows it: SUBSCRIBE before its updates, and each update after the answer to the one before. One OK or error for a SUBSCRIBE, no group before the OK, one answer for each update, and PUBLISH_DONE last. No object within another or after the group's end, and nothing after the end of a stream | **Proven** ([`talk`](../ietf_tracks/src/talk.rt)) |
| PUBLISH_DONE goes only when no stream of its subscription is open, and says how many there were | **Proven** ([`Response`](../ietf_tracks/src/talk.rt)), if each stream's `Ticket` goes back to the subscription that gave it. It is linear, so none is forgotten. That it is the right one is **tested** |
| A send half is finished or reset once, or the connection closes, and the driver is told of that once | **Proven**, as in `lite` |
| Answers are the right ones: which groups are sent, what is called lost or whole, when a subscription is over, and which code a peer hears | **Tested** by the checks below |
| When `next` says `Idle`, the application knows each namespace that the peer publishes, or was told by `Event::Announced` that there is news | **Proven** ([`IsTold`](specs/Lib.antt)) |
| Two endpoints come to rest, and the subscriber gets the whole track or a reason | **Tested** below, and **not proven** |

## Requests and GOAWAY

SUBSCRIBE and REQUEST_UPDATE draw from the same local allocator. Its parity, strict increase on successful advance and upper bound are **proven** for Rattle's 64-bit MIR. [Interpreter cases](src/cases.rt) exercise the last legal ID of each parity and exhaustion.

The [receiver](src/hear.rt) checks the peer's parity and range. QUIC can deliver a higher ID on one stream before a lower one on another. Each update must increase its own stream's ID. The table holds only the current ID per stream, rejects collisions with other current IDs and releases the entry when the request is refused or over, or the stream retires. Its limit is twice the peer's share of bidirectional streams, as the peer also updates tracks on the streams that we opened for a PUBLISH. These checks, cleanup and request queue progress are **tested**. [Their contracts moved to `moq-dev/moq`](https://github.com/moq-dev/moq/issues/14627).

**Requests wait for SETUP.** SETUP and requests go on different streams, so a request can overtake it. Its stream then waits, with what fits in its inbox, and the rest stays with the transport. Once SETUP came, it is read as if it had come after, also if the peer ended its half. How many wait is bounded as for any stream. This is **tested**.

**Updates under way.** We advertise that a peer may have 16 updates without an answer on each request. One is under way until the transport took all of its answer, so a peer that keeps to that is never refused. One more ends the request, and not the session, which the draft asks for: as in `moq-net`, the peer's other requests go on. That the count never passes 16 is **proven**, and that it is right is **tested**. Our own updates of a subscription wait for each other, which is **proven** ([`talk`](../ietf_tracks/src/talk.rt)). So at most one is under way, any limit that a peer can say allows that, and we don't read the peer's. What is wanted meanwhile takes no request ID, which is **proven** too ([`needs_update`](../ietf_tracks/src/subscribe.rt)).

On the SETUP stream, the first valid GOAWAY raises `Event::GoAway` once. [`Endpoint::goaway()`](src/edge.rt) returns the URI and timeout in milliseconds. An empty URI means the same destination and zero means no deadline. Existing subscriptions can finish, but new local ones are refused. A GOAWAY on a subscription stream applies only to that request and is skipped. The driver neither sends GOAWAY nor enforces a timeout. This behavior and the SETUP error codes are **tested**.

## Namespaces and offered tracks

| Call | What it does |
|---|---|
| `announce`, `unannounce` | Publish a namespace to whoever subscribes to one above it |
| `publish_namespace` | Publish one to a peer that may not have asked, by a request of its own |
| `subscribe_namespaces`, `announced` | Ask for the peer's namespaces, and read what changed, whichever way the peer published it |
| `list_tracks` | Ask for a PUBLISH of each track below a namespace |
| `offered`, `take` | See what a PUBLISH offers, and make a subscription of it. `unsubscribe` declines |
| `skipped` | Read which track the peer won't offer that way |

What each part promises is on the pages of [`ietf_namespaces`](../ietf_namespaces/README.md#namespaces-of-moq-transport) and [`ietf_publish`](../ietf_publish/README.md#tracks-that-a-publisher-offers). The rest is **tested**:

- **What a peer can hold.** Its PUBLISH_NAMESPACE requests hold at most half of its bidirectional streams. One more is refused with EXCESSIVE_LOAD, and may be tried again after a second. Its lists, and its offers whether they were taken or not, count only against its whole share, of at most 64 streams.
- **What we open.** A PUBLISH goes out only while more than half of our own bidirectional share is left and the peer sent no GOAWAY. For any other track, the peer hears PUBLISH_SKIPPED and can subscribe by name.
- **Offers are paused.** We ask for paused tracks and resume one by a REQUEST_UPDATE when it is taken. What is published before the peer hears that isn't sent. A list that asks for tracks at once gets each from the object after the one that its PUBLISH names.
- **What we refuse.** A reserved namespace, a list with filters, a track that we didn't ask for, and one that has the alias of a request for the same track. A track with a mandatory property that we don't know, or that would send at once, also ends the list that asked for it, once the application took the skipped track that it was told of. Later ones that the list still had to say are lost. That is the list that the PUBLISH names, or else the first that the track is in. If the alias is another track's, the session closes.
- **Replaced tracks.** A second offer of a name is the application's to take or not, as a publisher that starts again under one name offers a new track. `moq-net` refuses one while it has the first, so its list can lack the new track. A REQUEST_UPDATE of a list is refused, which ends it, and one of an offered track gives the track up.
- **Rest.** `is_quiet` leaves out requests that stay open by design: namespaces and lists.

## Tests

**Two endpoints come to rest.** [`tests/model.rs`](../../generated/moq_ietf_session/tests/model.rs) runs the translated code in `klaw` with at most one offered track of up to four groups. It tries every delivery order in 23 scenes with 26 to 134,659 states. In three of them the subscriber lists tracks and takes the one that it is offered, also when that is published late. In eight, a namespace comes and goes by either kind of request or by both, and the subscriber may leave at any time. It has to end with the publisher's namespaces. These include short lanes, early groups, missing tracks, updates while streams run out and timers firing at any point. In one scene the subscriber fills its three request slots, cannot open a fourth and must receive one completion and two separate refusals. The model also detects a lost answer, a lost namespace and a premature reset planted in the driver.

The [endpoint tests](../../generated/moq_ietf_session/tests/endpoints.rs) check that a half-closed subscription keeps its slot until the other half closes, then a new subscription can use it. [More of them](../../generated/moq_ietf_session/tests/names.rs) have namespaces, offers, skipped tracks and what a peer may not say about them. [Random scripts](../../generated/moq_ietf_session/tests/interpreter.rs) cut deliveries anywhere and check that both paired endpoints and an endpoint facing a hostile peer come to rest.

**It talks with `moq-net`.** `just parity moq_ietf_session` connects one of ours with one of `moq-net`'s, in memory, as publisher and as subscriber. [Wire tests](../../parity/wire/tests/ietf.rs) cover whole tracks, a backlog of groups, a live edge, updates in both client and server roles, an unsubscribe, a refusal, a track that is given up and a session GOAWAY. Namespaces come and go in both directions, and `moq-net` lists our tracks and takes one. **It never sends PUBLISH** and refuses to list its own tracks, so what we do with an offer is tested only between two of ours and with scripted peers.

**The Rust is tested** on [conversations](mir/cases.txt) that Rattle's interpreter runs too, in debug, release and AddressSanitizer ([only built](../../docs/testing.md#which-tests-run-on-32-bits) for wasm32 and armv7), and on [some of them](../../docs/testing.md#which-cases-miri-runs) in Miri. Of the mistakes that we planted in the code by hand, a contract refuses 19, and 12 more, which the contracts don't rule out, fail [a test](../../generated/moq_ietf_session/tests/endpoints.rs).

The proof allowed three mistakes that we know of. The interpreter found the first and a review the others, which each have a test now:

- A stream that waited for its name and was given up kept its role, and so was worked on again and again. Each step ended, and `next` never came to rest.
- A track that left out 64 groups in different places lost its subscription.
- A group that came while its subscription wanted less was waited for once it wanted more.

**It takes fewer instructions than `moq-net`**, measured the same way as [`moq_session`](../moq_session/README.md#sessions) (`lite`):

| Frames of a group | `moq-net` | ours | | steps | ours for `lite` |
|---|---:|---:|---:|---:|---:|
| 1 of 64 B | 140,468 | 32,995 | −77% | 20,170 | 33,761 |
| 30 of 64 B | 502,644 | 88,236 | −82% | 73,471 | 83,992 |
| 30 of 1200 B | 506,352 | 270,202 | −47% | 139,591 | 269,153 |
| 30 of 1200 B, each as it comes | 1,764,861 | 426,104 | −76% | 179,000 | 441,700 |

As with [`moq_session`](../moq_session/README.md#sessions), the two sides do not do identical work (single-owner sans-IO vs. `moq-net`'s async runtime and broader feature set).

**What it can't do**, of which most is [planned in moq](https://github.com/moq-dev/moq/issues/14627):

- **Fetches and TRACK_STATUS** are refused as NOT_SUPPORTED. The stream of a fill is reset after its header, so a subscriber that asks `moq-net`'s way for the group under way gets the next one.
- **Range filters** are refused as INVALID_FILTER.
- **Subgroups:** it sends each group whole, as subgroup 0. It stops a stream with another subgroup, or one that lacks the group's first object, and that group is lost.
- **Datagrams, timestamps and compression:** a track that has a timescale or is compressed is refused. The properties of single objects are read past.
- **Tokens:** it sends none and ignores a peer's, so it doesn't check what a peer may do.
- **Groups that won't come:** the draft has no message for one, so a reader waits for it until the track ends.
- **Drafts before 23.**
