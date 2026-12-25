# Sessions

<!-- proven -->
| Claim | How we know |
|---|---|
| [`moq_session`](#sessions), one path of a moq-lite session, with its announcements, datagrams and lists of tracks, as steps without IO, never panics whatever a peer sends, has a bound on what it buffers, sends no message where the protocol has none, ends each stream once, and gives no reader more of a compressed frame than was declared and allowed | **Proven** by Rattle, about its MIR, [in detail](#sessions) |
| A session of `moq_session` ends by its deadline, never asks to be woken in the past, and sends nothing of a track without a permit of the rights that its peer has now | **Proven** by Rattle, about its MIR, if the driver comes back at each deadline, [in detail](#sessions) |
| Two of these come to rest and show what the other announces and which tracks it has, also as time passes and rights end, and one talks with `moq-net` | **Tested**, [in detail](#sessions) |
<!-- /proven -->

One path of a `moq-lite` session, version 07, as steps for one owner, from both sides: SUBSCRIBE and its answers, groups with their frames, the times and the compression of these, their headers alone, updates, an unsubscribe, the end of a track, tracks of datagrams, announcements, and which tracks a broadcast has. So are the session's own streams: SETUP, tokens and their grants, probes, and GOAWAY. Bytes, what happened to a stream, and the time go in. `next` gives what to open, write, finish, reset or stop, and `due` when to come back. There is no IO, future, lock or clock. [The plan](../PORTING.md#6-session-drivers) has what is left of `moq-net`'s session drivers.

- [`session_parts`](../session_parts) has the send halves, the buffers and the timers, and [`session_streams`](../session_streams) the table of streams with the queue of those that have work. Neither knows a protocol, and the session of [`moq-transport`](../moq_ietf_session/README.md#one-path-of-moq-transport) runs on them too.
- [`lite_parts`](../lite_parts) has the messages.
- [`session_ranges`](../session_ranges) has the ranges that a peer asks for, what each makes of a group, and the account of what became of each group. [`session_serve`](../session_serve) answers for them from the [track engine](../moq_track/README.md#tracks): it places each range, finds the next group, and names those that won't come.
- [`session_tracks`](../session_tracks) sends one group, and takes a track from a peer. It [codes its messages](../moq_wire/README.md#wire-codecs) with `moq_lite`.
- [`session_frames`](../session_frames) has what a frame says of itself: its time, and its size and bytes once inflated, by [`flate`](../flate/README.md#deflate).
- [`session_control`](../session_control) decides who may do what until when, how long a session goes on, and when a probe is due.
- [`session_answer`](../session_answer) tells a peer what it asked to hear of, [`session_asks`](../session_asks) asks a peer and files what it says, and [`session_routes`](../session_routes) runs both as one neighbour of the [route layer's node](../moq_route/README.md#routes).
- [`session_lists`](../session_lists) keeps the tracks that this side offers, tells a peer of them, and hears of the peer's.
- [`session_datagrams`](../session_datagrams) serves a [track of datagrams](../moq_track/README.md#tracks) to a peer or takes one from it.
- [`moq_session`](.) gives each stream its role.
- [`session_checks`](../session_checks) is not part of a session. It connects two endpoints of either protocol, for random scripts. Nor is [`range_checks`](../range_checks), a model of all that a peer was told about its ranges.

| Claim | How we know |
|---|---|
| Every step ends, and none panics, overflows or reads out of bounds, whatever a peer sends and whatever the order of calls | **Proven** by Rattle |
| A session has at most 256 streams, and buffers at most 65,553 bytes from the peer and 8,192 for it on each, and up to 18 more of a frame's header that came or goes in pieces. Its tracks are in the engine, which has a maximum of its own | **Proven** ([`held`](../session_streams/src/streams.rt)), but for those 18, of which each half is. Its count of each kind, ours or the peer's and in one direction or both, never passes a quarter of the streams ([`Within`](../session_parts/specs/Lib.antt)). That the count is right is **tested** |
| `due` is later than now, so a driver that sleeps until then never spins. A timer that is reached is taken out and given back, so it isn't forgotten either | **Proven** ([`due`](src/session.rt), [`Timers`](../session_parts/src/timers.rt)). That the session then does the right thing is **tested**. How old a group may get isn't among these timers, and only **tested** |
| A session that says GOAWAY with a time, or finishes, ends by then. `due` is no later than that. Once `advance` reaches it, each `next` ends a subscription of ours or closes the connection, and does nothing else, so the connection closes after at most one more call than there are subscriptions | **Proven** ([`IsLast`](specs/Lib.antt)), if the driver calls `advance` at `due` and `next` until it is idle |
| The peer has a right only while something that gives it is live. A token that is refused or withdrawn gives nothing any more, and neither does one whose time is over | **Proven** ([`Access`](../session_control/src/access.rt), [`refuse`](src/control.rt)) |
| A stream with a track or its groups gives the driver bytes only with a permit of the rights as they are now. A permit is made only for a path that they cover, and is void once they change, also after any number of changes | **Proven** ([`Permitted`](specs/Lib.antt), [`still_covered`](../session_control/specs/Lib.antt)). That a stream's permit is for its own path, and what the driver already took, aren't. The first is **tested** |
| **A datagram leaves only for a subscription that is live**, which had its DATAGRAMS_INFO and hasn't ended, with its ID and a permit of the rights as they are now. It has at most 1,200 bytes, and no more than the transport takes | **Proven** ([`Leaves`](specs/Lib.antt), [`next`](../session_datagrams/src/serve.rt)). That a permit is for its own path, and which datagram goes first, is **tested** |
| A datagram that comes reaches a track only if it has at most 1,200 bytes, and its subscription is live and had its DATAGRAMS_INFO | **Proven** ([`aim`](src/datagrams.rt)). That the others are dropped without a word is **tested** |
| What waits for a slow driver or reader has a limit: 212,992 bytes for each track, with 64 more for each datagram, or a single one. All tracks together have at most 256 slabs of 64 KiB | **Proven** ([`Held`](../track_datagrams/src/held.rt), [`slab`](../slab/src/store.rt)). That nothing older than 20 ms leaves is **tested** |
| **A peer gets each group of its ranges at most once**, whatever the ranges are and however they change: a group that gets a stream had none, wasn't named and isn't covered by the end of another one, and nothing is said of it later | **Proven** ([`Opens`](../session_serve/specs/Lib.antt), [`Account`](../session_ranges/src/account.rt)) of the subscription's own record. That each group in it reaches the wire is **tested** |
| A subscription is only taken for done once each range has its answer, and each of its groups got a stream, is covered or was named: those before the end of the track, or all if it goes on | **Proven** of [`is_served`](../session_serve/src/end.rt) and the subscription's record. That it ends when that says so, and that a group is named with the right cause, is **tested** |
| No range waits for a stream to get its answer. The subscriber reads no group before that, so the groups that have the streams would never end | **Tested** with `klaw` and random scripts. It was proven while there was one range |
| All subscriptions of a session have at most 256 ranges beyond the first of each, and 16 KiB of them, or what `Config.ranges` says. One tells at most 4,096 runs of groups apart, and ends with TOO_FAR_BEHIND once there is another | **Proven** ([`Budget`](../session_ranges/src/budget.rt), [`Account`](../session_ranges/src/account.rt)). That one range or run more ends that subscription alone, and the subscriber may ask again, is **tested** |
| A message is only written where the protocol allows it: no grant after a refusal, one message on a stream with a token or a GOAWAY, no PROBE before the stream has its type, SUBSCRIBE before its updates, at most one START for each range, no DROP before the first one, at most one END, no frame within another or after GROUP_END, and nothing after the end of a stream | **Proven** ([`talk`](../lite_parts/src/talk.rt), [`control`](../lite_parts/src/control.rt)) |
| A send half is finished or reset once, or the connection closes, and the driver is told of that once. It isn't finished while bytes wait | **Proven**: [`Half` and `Ending`](../session_parts/src/half.rt) are linear |
| What a peer announces stays within what the application allows: claims and routes together, the places that the claims are filed at, and the bytes of their paths. By default that is 100,000 and 16 MiB | **Proven** ([`Claims`](../session_asks/src/held.rt), [`Routed`](../session_asks/src/routed.rt)). What else is kept for each of them, that a peer can ask for no more than one ANNOUNCE_REQUEST holds, and that what waits for a peer that doesn't read grows with what there is and not with each change, is **tested** |
| A peer whose prefixes have the node hold more claims above them than that number is cut off, however slowly it reads. A claim counts once for each such prefix | **Proven**: a [`write`](../session_routes/src/routes.rt) that succeeds, and leaves the stream open, found the node's count within the limit. That the count is right is **tested**. moq has one limit for these and for what the peer announces, and here each has its own |
| On an Announce Stream, no route or claim goes before the first OK, each OK answers one edit, nothing comes between the parts of an edit or between claims and the floor that ends their batch, and only a relay that talks to another says routes and floors | **Proven** ([`Says`](../lite_parts/src/announce.rt)) |
| When an open session knows its peer, and has room for a message but none to write on that stream, all that the node gave it is said. An edit of the peer's without its OK is then with the node, and what this side wants was asked for, or is once the peer has answered the edit before | **Proven** ([`write`](../session_routes/src/routes.rt)). That the node then answers is **tested** |
| **A list of tracks is within its limits**, in number and in the bytes of their names, by default 1,000 and 256 KiB for each list. A broadcast of this side has at most 256, and its peer is owed at most 256 tracks that went, however often they come and go | **Proven** ([`Known`](../session_lists/src/hearing.rt), [`Shelf`](../session_lists/src/shelf.rt), [`Listing`](../session_lists/src/listing.rt)). That a list past its limits ends, and the session goes on, is **tested** |
| **SYNCED comes once**, and again only after a TRACKS_INCOMPLETE, both in what this side says and in what it takes from a peer. Nothing follows the end of a list | **Proven** ([`Lists`](../lite_parts/src/listing.rt), [`Follows`](../session_lists/specs/Lib.antt)). That a TRACKS_INCOMPLETE goes only to a peer whose SETUP allows it, and that a track that is there already or was never there closes the session, is **tested** |
| When a list has room for a message and none to write, no track that went is left to tell of, and as many tracks were told as the broadcast has. The peer has its SYNCED if those are all. If it knows TRACKS_INCOMPLETE, it has that if they aren't. A broadcast that ended leaves nothing but the end | **Proven** ([`Rests`](../session_lists/specs/Lib.antt)), of the broadcast that `write` is given. That these are the right names, and that the session wakes each list after a change, is **tested** |
| When `route` says that nothing is left to do about announcements, it has last looked at the peer's rights since they changed. What it then takes for the peer to subscribe to is just what they cover | **Proven** ([`Goes`](specs/Lib.antt), [`subscribe`](../session_control/src/access.rt)). That nothing outside them is announced, and no claim taken outside of what the peer may publish, is **tested** |
| The driver does what it is told | **Tested**. It is Rust, after the proof |
| The times that a session says and reads never go down within a group, from its key on, and each is the one before it plus the delta on the wire. A group ends no earlier than its last frame. A time that breaks this is refused, whether it comes from the peer or from the application | **Proven** ([`Times`](../session_frames/src/times.rt), [`write` and `close_at`](../track_parts/src/group.rt)). That these deltas are the ones on the wire is **tested** |
| A compressed frame says how large it is, and nothing is inflated unless that is within the reader's limit, at most 32 MiB, and its slice isn't longer than `flate` makes of so many bytes. A reader gets a frame only with just as many bytes as it says. An `Inflater` keeps at most what `flate` does, and one slice | **Proven** ([`check`](../session_frames/src/pack.rt), [`Gives`](../session_frames/specs/Lib.antt), [`held`](../session_frames/src/inflate.rt)) |
| Each group is compressed by an encoder that starts anew, a frame comes out as it went in, and the engine is billed for each encoder | **Tested**. `flate` alone is proven to [read back what it wrote](../flate/README.md#deflate) |
| Answers are the right ones: that a range gets its START, which groups are sent, what is called lost or whole, when a subscription is over, which broadcasts and tracks a peer hears of, which code it hears, and what an estimate is | **Tested** by the checks below |
| Two endpoints come to rest, the subscriber gets the whole track or a reason, and each shows what the other announces, and which tracks it has, as far as the rights go | **Tested** with `klaw` and random scripts, below. **Not proven:** the contracts of `pump`, `write` and `route` rule out some kinds of stall, and none speaks of the others |

**Two endpoints come to rest.** [`tests/model.rs`](../../generated/moq_session/tests/model.rs) runs the translated code itself in `klaw`, with one track of at most three groups, over streams that hold 64 bytes or 9. It tries every order of deliveries in 23 scenes, which have 322 to 236,978 states: a whole track, one with times and compressed frames, the headers of that alone, one without groups, one that isn't there, one of a broadcast that the subscriber names while a newer one has its path, full streams, a subscriber that leaves, one that asks for another end, and sessions with so few streams that groups wait for one, or for the subscriber to read. In six of them time passes too, and each timer may fire as soon as it is set: rights end, a token is presented again or withdrawn, and either side drains or closes. No group leaves after the rights to it ended, and a session closes in time and with the right code. A peer takes the streams of a kind in order, and leaves those that it has no room for. The subscriber's reader looks after each step. In each fair run both sides come to rest, and the subscriber gets the track or a reason. It finds a planted START that is lost, a planted reset of a group that should have ended, and an identity that the subscriber leaves out.

Sixteen more scenes, of 158 to 136,089 states, are about announcements: some that go one way, both ways, through streams that hold 9 bytes, before the SETUP, or beside a track, two relays that trade routes, wants that change while the last change is under way, and an end that leaves. In others the rights change, whether or not the other side asks what they are, or end with the token that gave them or with the session. In each fair run both sides come to rest, and each shows just what the other announces and the rights let through. If any of the first four writes to an Announce Stream is lost, the model finds it.

Eleven more, of 28 to 1,312 states, list the tracks of a broadcast while they come and go, through streams that hold 9 bytes too: before the SETUP, once and once more, until the broadcast or the rights to it end, and with a publisher that may not know of all. In the end the subscriber has just the tracks that there are, or the reason why not. If any of the first three writes of an answer is lost, the model finds it.

Nine more, of 84 to 220,515 states, have a track of datagrams that get lost, come twice and overtake each other, also through streams that hold 3 bytes, with one end that leaves or closes and with rights that expire. Any of them may be missing at the subscriber, but none is there that wasn't sent, and none leaves after the rights to it ended. If the answer to a DATAGRAMS is lost, the model finds it.

All this says nothing of longer tracks, of two tracks at once, or of a delivery that takes a part of what waits.

[Random scripts](../../generated/moq_session/tests/interpreter.rs), 5,000 in each run, go further: 40 bytes in each direction, any part of what waits, time that passes, and a session of any of these sizes. Each has to come to rest too. [Another kind](src/life.rt), also 5,000, plays the life of a session: tokens that are granted, refused, changed, expire or are withdrawn, estimates and targets, GOAWAY and its deadline, with time that likes to stop right at a deadline or 1 ms before it. A ledger beside them says what each peer may have, and nothing else may come. [A third](src/announcing.rt), 5,000 more, changes what each side announces, wants and grants, by the connection or by tokens that expire, with as few as 12 streams. In the end each shows just what the other announces and the rights let through. [A fourth](src/naming.rt), 5,000 more, changes the tracks of a few broadcasts, and who lists them. A copy that the subscriber keeps from the news has to be what the publisher has. [A fifth](src/framing.rt), 5,000 more in release and 1,000 in debug, has a track of any kind, with or without times, compression and payloads, whose groups say where they end or don't. Every group that arrives has to be the one that was written. Half of the subscribers have an engine without room for the track. They may lose groups, and still have to come to rest within a few seconds. [A sixth](src/feeding.rt), 5,000 more, trades datagrams on tracks that come, change their priority, lose their rights and end, over a transport that loses, repeats and swaps them and whose limit changes. [A seventh](src/serving.rt), 5,000 more, is a peer that asks for ranges and changes them, while groups come late, out of order, or not at all, get old, and are aborted or evicted, and few of them can have a stream. [A model](../range_checks/src/audit.rt) has all that the peer was told, and knows what it may expect: one answer for each range, one stream or one word for each group, for the right reason and not too late, the most urgent group first, and the end of each group that a range cuts short. The same scripts run once more on a track with times, where a group also says until when it goes, and gets too old by the media. Besides, [every script of four steps](../../generated/moq_session/tests/ranges.rs) out of eleven runs, in three settings.

**It talks with `moq-net`.** `just parity moq_session` connects one of ours with one of `moq-net`'s, in memory. Each is publisher and subscriber, and client and server. They exchange whole tracks, 500 groups at once, and groups that `moq-net` ends without saying where. They join a live edge, start at a time, update, unsubscribe and refuse. `moq-net`'s subscriber asks ours for several ranges, and gets each group once. [One scripted peer](../../parity/wire/tests/session/ranges.rs) asks both publishers for the same ranges of the same track, by hand and at random, and changes them. They say the same, but for differences that the test names. On a track with times, only eleven cases by hand compare them. Of several broadcasts of a path, each gets the one that it names. Each hears what the other announces, changes and ends, also as relays that trade routes. That follows the rights of either side as they change, come with a token, and expire. Each also lists the tracks of the other, with what they say of themselves, as they come, finish or go, across one of `moq-net`'s relays, and up to the limit of either. What was listed can be read. Datagrams go both ways, of up to the largest size, until the track ends, the subscriber leaves or the rights do. An identity that a session minted stays one, whether we list such a broadcast or announce it further.

[Random tracks](../../parity/wire/tests/session/frames.rs) go between the two in each direction: with any timescale or none, compressed or not, with payloads or headers alone, in slabs of several sizes, and with holes between the groups. Each frame, time, size and end has to arrive, without anybody waiting for a timer. A run has 150 in each direction, and 200,000 passed once.

A subscriber that loses a group before it hears where that ends may never hear which keys come behind it. As in `moq-net`, it waits a second for them, and then takes them for lost up to the next group that has started or was named, or up to the track's end once the publisher said it. This holds for tracks with times alone, and is **tested** only. A subscription that asks for an end, and loses the last group before it, may stay open until the publisher says END or the application unsubscribes: nobody can tell that from a group that is still to start.

**The Rust is tested** on [433 conversations](cases.py) that Rattle's interpreter runs too, some with hostile bytes, in debug, release, AddressSanitizer and Miri ([only built](../../docs/testing.md#which-tests-run-on-32-bits) for wasm32 and armv7).

Tests found six mistakes that the proof allowed, while we wrote it. A GROUP in two pieces closed the session. After an update, a START left out groups that were still under way, groups were named twice, and a DROP of an old range closed the session. A stream that the peer had stopped was never reset. A STOP that came before its RESET hid the reason. A review found nine more, and [each has a test](../../generated/moq_session/tests/endpoints.rs) that fails without its fix:

- A reader left out the first group if the second came earlier.
- No group said GROUP_END, and one that came without it was taken for whole.
- The end of a frame in a chunk of its own became another frame.
- A subscriber that kept up lost a group whose front the engine had dropped.
- A group whose stream was stuck outlived the subscriber's max age.
- An update dropped that max age.
- A subscription that didn't fit ended the application's track, and stopped streams that nobody had opened.
- A Track Stream stayed open after its subscription.
- An answer woke a reader of the application that didn't wait.

Later reviews found twelve more, and fixing those another one. Each has a test there too:

- **Both sides stopped for good.** If an update came before START, and the groups had all the streams that a subscription gets, the publisher waited for a stream before it answered, and the subscriber for the answer before it read. The model had never run out of streams, and now does. A contract rules it out too.
- An update that no newer group followed was never answered.
- Once all 256 streams were taken, groups that were still in the cache were given up. Now they wait for a stream, and the subscription that waited for longest gets the next.
- A stuck group lost its deadline once the engine had evicted it.
- A reader waited a second for a group that a DROP, a SKIP or a GROUP_END had already ruled out.
- A group without frames was lost if its stream ended before START.
- START called a group over that had been cut short.
- A max age was over up to 99 ms early.
- An update of the max age didn't hold for the groups that were under way.
- A reset of the Track Stream ended a subscription that already had its answer.
- A request for a broadcast of a certain identity got another one's groups.
- A group that was still the newest was called old once the engine had dropped its front.
- A session that closed itself over a mistake of the peer's left its subscriptions open, and their readers waiting.

Times, compression and headers had four, all found by these tests:

- **A slow group was lost behind 64 later ones.** On a track with times each group is a run of its own, and a subscriber that kept 64 of them gave up the lowest gap, though the group in it was still coming. Now it gives up one that no open group is in, if there is any.
- A reader waited a second at each hole, although the group before it said where it ends.
- A stream that was blocked didn't hear that its group had got too old by its media.
- To compress a frame of a group that was finished left its encoder in use.

Reviews found eight more in them. All but the last have a test that fails without the fix:

- **A subscription never ended.** Its engine had no room for a group on a track with times, so nobody said which keys came behind it.
- A frame over the limit of one reader ended the group for all of them. Now only that reader loses the group.
- A group that was stopped after its GROUP_END was queued left the keys behind it unnamed.
- A group that `append` started too early stayed open without a frame, and the track never got past it.
- A first frame at another time than its group's key went in, and then every subscriber's stream was reset. Now the application hears it.
- A frame that was refused for its length still said where its group starts, so the group before it had to end there.
- The keys behind a lost group were given up when the next one ended, not when it started.
- An encoder stayed after its track was closed or its group evicted, until another group needed one.

A planted mistake went unseen at first: a frame's time stayed for a later one that has none. [A test](../../generated/moq_session/tests/endpoints/frames.rs) now sees it.

With many ranges, the model, the talks with `moq-net` and tests of the draft's rules found five more that the proof allowed:

- A slice that ended just where its group did said no GROUP_END, so the subscriber couldn't tell that no more frames come.
- A stream stayed open if an update moved its end before what it still had to say.
- An update left the end of a group that was under way where it was.
- A closed session still had something due.
- A second SUBSCRIBE with an ID that is in use was served. That is a violation.

Reviews found four more:

- **A subscription with 4,096 runs gave up its lowest gap, also if a group waited in it** or one before it was still going to say what is there. Now it ends.
- **Where 64 gaps or more were before a subscription, it didn't hear of new ones.** One step of the search looked at so many, and then took it for done.
- A group that got too old just as the peer's stream had no room left was never named.
- A live join that goes further back than the first group started with a group that never was, and no test had looked at that. Now the model and the random talks with `moq-net` do.

Ranges on a track with times brought seven more. The [random scripts](src/serving.rt) found the first five, and a look at the draft the sixth:

- **A subscription never ended.** The keys that a group on its way could still account for weren't looked at again once that group was lost.
- The same happened to keys past the newest group once a group before them ended without a word on where it ends.
- Keys in the time of a group that had no stream yet were named, and then the group went out and accounted for them again.
- A stream that ended could still get a new priority.
- A group that was evicted while it was the newest never got too old, so its stream kept a priority that no range asked for.
- A gap that the publisher declared was named as dropped, not as skipped.
- **All gaps were named at once, before the groups between them went out.** Our subscriber tells 64 runs of keys apart, so it gave up a group that was still to come. A test of slow groups found that one.

So the proof kept out panics, endless loops and buffers without a bound, and none of these 56, which are about what a session should say and when.

Announcements had twelve mistakes that the proof allowed as well. Talks with `moq-net`, the scripts and the model found five:

- Their stream started with the number of another one. Our own two ends agreed on that.
- An end that left before the peer's SETUP failed.
- Broadcasts were still shown after their peer had finished its stream, and a grant that changed after that closed the session.
- A region that was granted and taken away again left a prefix waiting for good.

The other three came up while we stated `write`'s contract, for which it had no proof. A side that left in the midst of the peer's edit closed the session over it. When the peer left in the midst of our batch, its floor was lost, and our side could never leave. When it left in the midst of our edit, the rest was lost.

A review found four more:

- **Broadcasts that came and went piled up without a bound** if the application never asked for the news.
- So did changes of what a peer lets us ask for, while it left our edit without an answer.
- A relay that decides on another one's rights after it has read its SETUP closed the session before. No script had begun without rights. Now they do, and find it.
- A relay that asked for all anew, in one edit, wasn't told what there is.

Each has [a test](../../generated/moq_session/tests/announce.rs) that fails without its fix.

Lists of tracks had six. The random scripts found one: a second request for the same list replaces the first, but the first may arrive later, and then it replaced the newer one. Now the order counts in which the peer opened them. A review found three more, of which the last cost time only:

- A track that had finished before it was offered was told of as removed.
- `publish` told peers a maximum age that this side didn't keep to. Now it does.
- To hear of one track copied all that waited behind it.

A later round found two more:

- **A broadcast whose identity a session had minted couldn't be listed by it**, since an application got only the text. Now it gets an `Identity`, which only `announced` can give as a minted one, and each call takes that.
- A new broadcast hid the one that was announced at its path as soon as it had a track, before it was announced itself.

Datagrams had one that the proof allowed, and the random scripts found it: **no datagram ever left**, as a subscription forgot that it had some once its stream was looked at.

**Which broadcast a request gets that names no identity:** the newest of those that are announced at its path, as with `moq-net`, even if that has no track yet. So publish the tracks of a new one before announcing it. `moq-net` has nothing for the peer if none is announced, and ours then gives the newest that has a track. A [talk](../../parity/wire/tests/session/tracks.rs) takes both through the same nine steps.

**One that names an identity gets that broadcast or is refused,** by `subscribe` as by `list`. If that one is announced no more, a subscription goes on as long as its track does. Once the track is closed, the subscription fails, and no other broadcast of the path takes over. So does `moq-net`. Both say UNROUTABLE if the broadcast is gone, so that the subscriber asks elsewhere, and INTERNAL_ERROR if only its track is. All this is tested, not proven.

**It takes fewer instructions than `moq-net`.** `just rs-bench moq_session` compares the first two, and `swole` counts all three. It sends one group from one session to another. "Steps" has no transport, and the other two use the same one, in memory:

| Frames of a group | `moq-net` | ours | | steps |
|---|---:|---:|---:|---:|
| 1 of 64 B | 140,116 | 36,843 | −74% | 23,641 |
| 30 of 64 B | 472,995 | 87,446 | −82% | 73,032 |
| 30 of 1200 B | 476,435 | 272,013 | −43% | 144,880 |
| 30 of 1200 B, each as it comes | 1,276,170 | 452,963 | −65% | 189,262 |

These don't do the same work. `moq-net` also has statistics, and works across threads. Times and compression aren't in use here. That a session knows of them costs a group of small frames 1% to 2%, most of it once for each group, and one of large frames nothing. Ours copies each frame into a slab, which is what most of the third row is, where `moq-net` shares its bytes.

**More ranges cost more, for each of them.** In instructions, for a session that publishes to a scripted peer, with its transport. In the first two rows all ranges are live joins, and each group goes to all of them at once. In the last they are of older groups:

| Ranges | 1 | 16 | 200 |
|---|---:|---:|---:|
| A group | 37,000 | 66,000 | 419,000 |
| An update that retunes one | 18,000 | 37,000 | 449,000 |
| One that removes one and adds another | 28,000 | 49,000 | 430,000 |

So a session [has a limit](../session_ranges/src/budget.rt), `Config.ranges`, by default 256 beyond the first of each subscription. A SUBSCRIBE or an update that goes past it ends that subscription with NOT_SUPPORTED.

**Ranges.** A group goes out for the most urgent range that still wants it, by that one's priority and order, also after an update: `Event::Priority` then says how urgent its stream is now. Only what live joins alone want gets too old, by the largest max age among them. A gap that nobody declared isn't named while the track goes on, since a group may still come there. A gap is named only once the group before it went out or has a name, so a subscriber has few runs of keys to tell apart. On a track with times a live join goes back by the media, a group is named with all of its time, and keys that a group before them may still account for wait for that. `Event::Wanted` says that a subscriber wants a new group, if the track's [`Info`](src/edge.rt) offers a refresh.

**A subscriber without room** leaves a group's bytes to its stream, whose flow control then holds the publisher back. Only a group that gets nowhere for a second is lost, as `EVICTED`.

**A track says what its frames have.** `publish` takes it in an `Info`: a timescale, whether frames are compressed, a max age, a priority, and how often to ask again. A group of a track with times has the time of its first frame as its key, which `append` picks like `moq-net`'s `append_group`. The max age holds for the publisher's track and, once TRACK_INFO came, for the subscriber's. Where the copies and conversions are:

- `deflate` makes a compressed frame, and `inflate` one that isn't, into buffers of their own. The engine has only what is on the wire, so a relay passes frames on without either.
- `subscribe_headers` asks for the times and sizes of frames without their payloads. It has a `Headers` and a `HeadersReader` of its own, so nobody can take these for the frames, and nothing can offer them to others.
- moq-lite 08 plans to drop those sizes, so don't build on them.

**Datagrams** need a transport that has them, so the driver says how large one may be, and 0 over QMux. Then nobody can subscribe to such a track, which gets NOT_SUPPORTED, where `moq-net` answers and sends nothing. After `Event::Datagrams`, `next_datagram` and `datagram` lend the next one, the most urgent first. A driver without room for it drops it. The bytes are copied into a slab when they are written, and once more into the one that leaves. On both sides a track drops a time of 2^61 or more if its times have units, as `moq-net` does. The draft doesn't say what becomes of a subscription whose subscriber finishes its half: ours ends with a FIN if it had its answer, and else with a reset, as with `moq-net`.

**What it can't do:** asking for more than one range itself. It mounts nothing elsewhere, and speaks no version before 07, though `moq-net` does for clients that are deployed. Two relays tell each other all, so between them announcements begin once each has the rights to all. After a GOAWAY, its node takes what goes through the session as the last choice. An endpoint has one session, so nothing here tests what that does to others. Nor does the node know which peer is a client, as [`session_routes`](../session_routes/src/routes.rt) always passes `local: false`. With several sessions on one node, a client could name another relay as its claim's announcer, and by ending the claim hold back that relay's own.

The driver measures the bandwidth, and sends the padding that a peer asks for to find more of it. An application decides on tokens, and closes a session whose last right is gone if it wants that, as with `moq-net`. A peer has at most 8,192 bytes to hear of its rights in, a GOAWAY's address and our tokens 8,000, and a reason of over 1,000 is left out. [The plan](../PORTING.md#6-session-drivers) has the rest.
