# Wire codecs

<!-- proven -->
| Claim | How we know |
|---|---|
| [moq's wire codecs](#wire-codecs) never panic, overflow or read out of bounds, whatever a peer sends, and always end | **Proven** by Rattle, about their MIR |
| A message reads back as it was written | **Proven** for [the messages listed in its table](#wire-codecs), and **tested** for the rest |
| The codecs do the same as moq's own | **Tested**, [in detail](#wire-codecs) |
<!-- /proven -->

moq's sans-IO core at [`1331ffe`](https://github.com/moq-dev/moq/tree/1331ffec0200ceedb86f5d3b18cac7afc527f69e), in seven crates: [`kio`](https://github.com/moq-dev/moq/tree/9dd3241656edb30e1981e8c5eaa56519959e6092/rattle/kio)'s clock, [`kixel_net`](../kixel_net)'s paths, prefixes, identities, nodes, rates and grants, [`moq_coding`](../moq_coding)'s varints, versions, times and ledger, [`moq_framing`](../moq_framing)'s SETUP for either protocol, and the messages of [`moq_ietf`](../moq_ietf) (moq-transport drafts 18 to 23) and [`moq_lite`](../moq_lite) (moq-lite 01 to 07, and the link between two relays, `kixel-00-wip`, whose types of streams and datagrams start at 0x20 and whose messages are lite-07's). [`moq_wire`](.) is what Rust can call: the messages of [moq-lite](src/messages.rt) and of [moq-transport](src/drafts.rt) as plain values, and [paths](src/path.rt).

| Claim | How we know |
|---|---|
| Every function ends, and none panics, overflows, or reads out of bounds, whatever the bytes | **Proven** by Rattle, for `usize` of 32 and 64 bits. The standard library below it is only proven for x86-64 Linux |
| A message reads back as it was written, and leaves the bytes behind it | **Proven** for those below, if the caller keeps what encoding doesn't check, which each message's `Keeps` says |
| The same for all other messages | **Tested** |
| What path prefixes grant | **Proven**, in [`moq_auth`](../moq_auth/README.md#authorization) |
| What [the ledger, live ranges, rates](src) and the rest answer | **Tested**. Their proofs only say that they end and don't panic |
| Both do the same as moq's own crates | **Tested** by [`just parity moq_wire`](../../parity/net/src): 4.2 million messages, 3 million of them valid and at least 38,000 of each kind, 500,000 streams of announcements, and 500,000 random scripts for each of eleven other parts. Private parts of `moq-net` too, in a copy that has our tests in it |

| Proven to read back | |
|---|---|
| moq-lite | `SUBSCRIBE` of lite-07 with any ranges, `SUBSCRIBE_START`, `_END`, `_DROP` and `_SKIP`, `FETCH`, `GROUP`, `TRACK`, `TRACKS`, `DATAGRAMS` and its update and info, a datagram, `ANNOUNCE_REQUEST`, `ANNOUNCE_OK`, `PROBE`, `GOAWAY`, `AUTH`, `AUTH_ERROR`, the session's info, and the type of each stream |
| moq-transport | `REQUEST_ERROR`, `GOAWAY`, `PUBLISH_DONE`, a subgroup's header, an object datagram, the header and objects of a fetch, and the location filters |
| Both | varints, strings, paths, chains of hops, and lists of versions |

Not proven to read back, among others: moq-transport's `SUBSCRIBE`, `SUBSCRIBE_OK`, `PUBLISH` and `FETCH`, whose parameters are a sorted list, and moq-lite's `SETUP`, `SUBSCRIBE_UPDATE`, `TRACK_INFO`, announcements, and the relays that a track came through (`SUBSCRIBE_PATH` and `DATAGRAMS_PATH`). `SUBSCRIBE` is only proven for lite-07, and where a live join's limits are whole milliseconds, which is all that the wire has.

**The Rust is tested** on [its recorded inputs](mir/cases.txt), with moq-net's fixtures and fuzz regressions among them: it, Rattle's interpreter and moq's own crates give the same answers in debug, release, AddressSanitizer, wasm32 and armv7. Miri takes [some of these](../../docs/testing.md#which-cases-miri-runs).

No contract speaks of defaults, or of what a log may show, such as a credential. Those are only **tested**, by the recorded inputs.

**It takes fewer instructions**, by `just rs-bench moq_wire`:

| | moq's own | port | |
|---|---:|---:|---:|
| Reading and writing five moq-lite messages | 6,672 | 6,647 | 0% |
| Three moq-transport messages | 6,683 | 6,593 | −1% |
| Scripts of paths and prefixes | 4,395,837 | 3,948,629 | −10% |
| Live ranges | 10,394,940 | 8,554,875 | −18% |
| The ledger | 5,866,855 | 5,102,149 | −13% |
| Its steps for 2,000 groups in order | 1,148,093 | 898,183 | −22% |
| The same, with 10 in 256 late | 1,376,773 | 1,103,444 | −20% |
| With 100 in 256 late | 3,072,850 | 2,159,756 | −30% |
| Object properties | 5,615,457 | 4,064,052 | −28% |
| Namespace requests | 6,390,492 | 6,329,080 | −1% |

The last two took 30% and 45% more than moq's until [the port stopped allocating for them](../moq_track/README.md#what-each-lever-is-worth). It still allocates each path, where moq keeps short ones inline.

A few things differ from moq's code. Nothing reads or writes `bytes::Bytes`: a message borrows its text and payload from what it was read from. A caller passes in random numbers. Arithmetic saturates where moq's would panic in a debug build, and a varint is made with arithmetic, not bit operations. `Properties` and `Parameters` are lists in order. `ietf/request_update`, `PeerSetupState` and `PeerImplementation` aren't ported. Nor are what moq-net only uses around its codecs: which extensions a session offers, how much memory a ledger's run takes, and a `Timestamp` of its jittered clock.
