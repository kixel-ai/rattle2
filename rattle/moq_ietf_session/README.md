# One path of moq-transport

<!-- proven -->
| Claim | How we know |
|---|---|
| [`moq_ietf_session`](#one-path-of-moq-transport), one path of a moq-transport session as steps without IO, never panics whatever a peer sends, has a bound on what it buffers and on the groups that wait for their track's name, sends no message where the protocol has none, and ends each stream once | **Proven** by Rattle, about its MIR, [in detail](#one-path-of-moq-transport) |
| Two of these come to rest, and one talks with `moq-net` | **Tested**, [in detail](#one-path-of-moq-transport) |
<!-- /proven -->

The path of [`moq_session`](../moq_session/README.md) in the IETF's `moq-transport`, draft 23, the newest that `moq-net` speaks: SETUP, SUBSCRIBE and its answer, groups with their objects, updates, an unsubscribe and PUBLISH_DONE, from both sides. It is a spike, for [the plan](../PORTING.md#6-session-drivers).

- [`ietf_tracks`](../ietf_tracks) publishes a track to a peer or takes one from it, knows the tracks by their aliases, and has the messages. It runs on the engine and on `session_parts` and `session_tracks`, as `lite` does.
- [`moq_ietf_session`](.) gives each stream its role, in the same [`session_streams`](../session_streams).

A group can overtake the SUBSCRIBE_OK that names its track. Its stream then waits, with nothing read after the header, so its bytes stay with the transport. At most 16 do, so that strays never take most of the 64 streams that groups may have. They wait for a second, as in `moq-net`, and only while a SUBSCRIBE has no answer. One more is stopped.

| Claim | How we know |
|---|---|
| Every step ends, and none panics, overflows or reads out of bounds, whatever a peer sends and whatever the order of calls | **Proven** by Rattle |
| A session has at most 256 streams, and buffers at most 65,553 bytes from the peer and 8,192 for it on each. It offers at most 256 tracks. Its count of each kind of stream never passes a quarter of them | **Proven** ([`held`](../session_streams/src/streams.rt), [`Whole`](specs/Lib.antt)). That the count is right is **tested** |
| At most 16 streams wait for an alias | **Proven** ([`Aliases`](../ietf_tracks/src/alias.rt)). That each goes on, or is stopped in time, is **tested** |
| `due` is later than now | **Proven** ([`due`](src/session.rt)). That the session then does the right thing is **tested** |
| Once the peer broke the protocol, each `next` ends a subscription of ours or closes the connection, and does nothing else, so the connection closes after at most one more call than there are subscriptions | **Proven** ([`IsLast`](specs/Lib.antt)) |
| When a subscription's groups wait for a stream, it has said SUBSCRIBE_OK and answered each update that it read | **Proven** ([`pump`](../ietf_tracks/src/publish.rt)) |
| A message is only written where the protocol allows it: SUBSCRIBE before its updates, and each update after the answer to the one before. One OK or error for a SUBSCRIBE, no group before the OK, one answer for each update, and PUBLISH_DONE last. No object within another or after the group's end, and nothing after the end of a stream | **Proven** ([`talk`](../ietf_tracks/src/talk.rt)) |
| PUBLISH_DONE goes only when no stream of its subscription is open, and says how many there were | **Proven** ([`Response`](../ietf_tracks/src/talk.rt)), if each stream's `Ticket` goes back to the subscription that gave it. It is linear, so none is forgotten. That it is the right one is **tested** |
| A send half is finished or reset once, or the connection closes, and the driver is told of that once | **Proven**, as in `lite` |
| Answers are the right ones: which groups are sent, what is called lost or whole, when a subscription is over, and which code a peer hears | **Tested** by the checks below |
| Two endpoints come to rest, and the subscriber gets the whole track or a reason | **Tested** below, and **not proven** |

**Two endpoints come to rest.** [`tests/model.rs`](../../generated/moq_ietf_session/tests/model.rs) runs the translated code in `klaw`, with one track of at most three groups. It tries every order of deliveries in 11 scenes, which have 26 to 6,722 states: a whole track, one without groups, one that isn't there, streams that hold 9 bytes, a group that comes before its name, a subscriber that leaves or asks for less, updates and groups while streams run out, and time that passes at any moment. It finds a planted answer that is lost, and a planted reset of a group that should have ended. It has no word on longer tracks, or on two at once. [Random scripts](../../generated/moq_ietf_session/tests/interpreter.rs), 5,000 of two endpoints and 5,000 of a hostile peer in each run, cut the bytes anywhere, and each has to come to rest too.

**It talks with `moq-net`.** `just parity moq_ietf_session` connects one of ours with one of `moq-net`'s, in memory, as publisher and as subscriber: whole tracks, a backlog of groups, a live edge, an update, an unsubscribe, a refusal, and a track that is given up.

**The Rust is tested** on [296 conversations](cases.py) that Rattle's interpreter runs too, in debug, release, AddressSanitizer and Miri ([only built](../../docs/testing.md#which-tests-run-on-32-bits) for wasm32 and armv7). Of the mistakes that we planted in the code by hand, a contract refuses 19, and 12 more, which the contracts don't rule out, fail [a test](../../generated/moq_ietf_session/tests/endpoints.rs).

The proof allowed three mistakes that we know of. The interpreter found the first and a review the others, which each have a test now:

- A stream that waited for its name and was given up kept its role, and so was worked on again and again. Each step ended, and `next` never came to rest.
- A track that left out 64 groups in different places lost its subscription.
- A group that came while its subscription wanted less was waited for once it wanted more.

**It takes fewer instructions than `moq-net`**, counted as for `lite`, which is beside it:

| Frames of a group | `moq-net` | ours | | steps | ours for `lite` |
|---|---:|---:|---:|---:|---:|
| 1 of 64 B | 140,220 | 32,871 | −77% | 20,170 | 33,761 |
| 30 of 64 B | 505,239 | 86,833 | −83% | 73,471 | 83,992 |
| 30 of 1200 B | 508,582 | 267,025 | −47% | 139,591 | 269,153 |
| 30 of 1200 B, each as it comes | 1,769,283 | 418,056 | −76% | 179,000 | 441,700 |

These don't do the same work either, for the same reasons.

**What it can't do** is in [the plan](../PORTING.md#6-session-drivers): among others fetches, namespaces, PUBLISH and datagrams. It refuses such a request with a reason. A subscriber that asks `moq-net`'s way for the group under way gets the next one, as that takes a fill.
