# Native relay

<!-- proven: shard -->
| Claim | How we know |
|---|---|
| [`native_relay`](#native-relay), a relay loop on `epoll` with no foreign code, never panics. Before a worker hears of a peer it [gives its rights up](../lockdown/README.md#locked-down), and then makes only [the system calls that it lists](specs/Lib.antt) | **Proven** by Rattle, the panics down to its x86-64 executable, [in detail](#native-relay) |
| `shard`, one of its workers without the sockets, makes no system call but for memory and locks | **Proven** by Rattle, about its MIR |
| It forwards the bytes that it was sent, to those who asked for them | **Tested** over loopback, [in detail](#native-relay) |
<!-- /proven -->

[`rattle/native_relay`](.) is a MoQ relay in Rattle alone: no foreign code, no axiom and no `mir2rs`. Rattle compiles it to one static x86-64 file of 2 MB. It has a thread for each worker, on `epoll`, `timerfd`, `eventfd2` and `std::net`, over the crates that we had proven: [`moq_lite`](../moq_wire/README.md#wire-codecs) for the messages, [`kixel_relay`](../moq_route/README.md#routes) for the routes, [`moq_track`](../moq_track/README.md#tracks) for the groups and [`worker`](../worker/README.md#workers) for the readers on each thread. It is an experiment, and [far from a relay that one could run](#what-it-lacks).

```bash
just native-relay                       # prove it, compile it at -O3, and test it over loopback
.tmp/proofs/native_relay 4443 4         # serve 127.0.0.1:4443 with 4 workers
```

**The framing is ours, and nothing else speaks it.** MoQ runs over QUIC, where each stream is its own. Here a peer has one TCP connection, whose records start with a length in four bytes and [a kind](shard/src/wire.rt), and then have moq-lite-07's own bytes. Datagrams go over UDP.

[`shard`](shard) is one worker without its sockets, and [`relay.rt`](src/relay.rt) the loop around it. The first worker has all routes, and takes the connections and deals them out. A group goes from its publisher's worker to each worker with a reader, once, and is stored there. Workers hand each other batches through [a box for each two of them](src/mail.rt), and wake whoever sleeps with an `eventfd`.

| Claim | How we know |
|---|---|
| The program has no undefined behavior and never panics, whatever its peers send | **Proven** by Rattle for the executable, given its models of x86-64 and Linux and the rest of [what it trusts](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md#what-is-trusted). It can still run out of memory or stack, and abort |
| A worker first [gives its rights up](../lockdown/README.md#locked-down). Only if that worked it goes on, and then makes [11 system calls](specs/Lib.antt), beside those for memory and locks: for its sockets, `epoll`, the clock, and to read and write what is open. None opens a file, starts a program or connects a socket | **Proven**, but in the theorem of its crate, not in the program's, [as below](#what-the-limit-says) |
| `shard` and the 13 crates below it make no system call but for memory and locks | **Proven**, each in its own theorem |
| A worker holds at most 64 KiB of a peer's unfinished record, and 400 KiB of output that waits for it to read | **Proven**, as [invariants of the types](shard/src/peer.rt). Requests that a publisher has yet to get wait beside that, one for each track at most, by the limit below |
| A worker takes at most 16,384 peers, 1,024 subscriptions at a time and 1,024 announcements ever from each, 65,536 tracks, 256 KiB for a group, and 64 MiB each for the groups that it keeps and for unfinished ones | **Checked** by the code, which no theorem says, nor that it bounds the notes between workers. **Tested**, but for the peers and the tracks: a peer that wants one more is closed, 120 MB of a group that never ends cost 32 to 34 MiB, and tracks that are over make room for others |
| Readers get the bytes that were sent, each group once and in order | **Tested** by [a peer in Python](test.py) that shares no code with it, with 1, 4 and 16 workers: 11,520 groups of 16 tracks, 8,020 datagrams, readers that leave and publishers that die within a record, and 370 connections with nonsense |
| A slow reader misses groups, and neither holds up others nor grows the relay. Once its socket is full, it keeps none of the groups that others share alive | **Tested**: one that stops reading got 63 to 108 of 3,000 groups, while another got all, and the relay took 3 to 10 MiB. Another stops with 400 tracks, and the rest goes on |
| `shard` does the same through `mir2rs`, which only the benchmark below has a use for | **Tested** by the same peer. It isn't among the crates that we compare with Rattle's interpreter |
| Every wake arrives, and no lock deadlocks | **Tested** only. The boxes are leveled mutexes, so Rattle refuses to take one under another, but we state no theorem about wakes |

`moq_track` was only a program, so it [is a library too](../moq_track/src/lib.rt) now. Its MIR, and so its Rust, is the same to the byte. `worker` got three functions, to put a reader off and to forget a track.

## What the limit says

- **It is the crate's.** Only one thread of a program can own the log of its calls, so `main` starts the workers outside of any claim about it. Rattle proves [`relay::run`](src/relay.rt) twice, with its clauses about IO and without. The first is part of the crate's theorem, which the same `just prove` checks. The program's theorem says nothing of it, nor that `main` runs its workers by this function.
- **It names calls, and not what they are given.** One that allows `sendto` and `sendmsg` allows any address, and one that allows `write` any open descriptor. That datagrams go only to where a peer's subscription came from is not proven.
- **It says when only for the first four.** After those, the 11 may come in any order. `setup` opens the sockets before the workers start, with [a list of its own](specs/Allows.antt) that has no read.

## What else Linux offers

What `std` has beside that, and whether it could replace the C and Rust that [`native_ffi`](../native_ffi/README.md#foreign-calls) trusts. It has 25 axioms, 3 of them for UDP, and still does. `native_relay` and `lockdown` have none. We only read the rows without a "used" or "measured", and built nothing for them:

| | Worth it? |
|---|---|
| `lock_down` elsewhere | **For a native program that gets its input open,** such as a demuxer: it needs no rule. moq's and kodecs' run in Rust, inside the app's process, so they would need a process of their own first, and Rust's own Landlock crate. A worker that dials or opens files after it starts needs rules by port or path, which `std` has and we haven't tried |
| Vectored and batched IO | **Not for UDP.** `send_message` and `receive_message` take no control data, so no GSO, GRO or ECN, and there is no `sendmmsg` or `recvmmsg`. For streams it is used: `native_relay` writes by `send_message` |
| Socket options, about 30 to set | **For TCP, yes,** and `TCP_NODELAY` is used. **Not for QUIC:** of what `kuic-sock` and our C set, `std` has `SO_REUSEPORT` and the sizes of the buffers, and lacks `UDP_SEGMENT`, `UDP_GRO`, `IP_RECVTOS`, `IP_PKTINFO` and `IP_MTU_DISCOVER`. So the 3 axioms stay |
| `sendfile`, `splice`, `copy_file_range` | **No.** What a relay sends is in memory. A file sent over HTTPS or QUIC is encrypted in the program first, and `std` can't turn on the kernel's TLS |
| `memfd_create` and seals | **No.** They are for memory that processes share, and nothing here does. There is no `mmap` to read it by either |
| `timerfd`, `eventfd2` | **Yes,** and [both are used](src/alarm.rt) |
| `Signals` | **Not yet.** It would replace no foreign code. [`moq_drain`](../moq_relay/README.md#a-relay-that-leaves) decides whom to send a GOAWAY and when to close, but the records of `native_relay` have none, so a relay that speaks QUIC is the one to use both |
| `Logged`, for a claim about a file's calls | **Not for the archive,** whose [order of writes](../moq_archive/README.md#archive-core) is proven of a model, while Rust talks to an object store. It fits [`snek`'s cache](../../quest/m12/snek-native-rattle.md), if that gets a claim about files |
| `std::env` | **Yes,** and it is used. The arguments and the environment are in memory from the start, so they take no system call |
| `net::dns::Resolver`, to dial only what is allowed | **No.** `look_up` promises only not to panic, and not whose addresses it gives. A check of an address can be proven without it, and the dialing is in Rust |

**What is missing:** `io_uring`, `sendmmsg`, `recvmmsg`, `seccomp`, `mmap`, `fork` and `execve`. So a native program can't limit which system calls it makes but by its proof, nor start another. TLS, AEAD and batched UDP stay foreign, with their axioms.

## What it costs

`just native-relay-bench` counts what a relay spends on each frame that it delivers, in the shape of moq's `chat`: 2,000 viewers of one track, and a group of one 300-byte frame every 100 ms. `mir2rs` can't translate threads or sockets, so its table has [a loop in Rust](../../parity/native/src/bin/relay.rs) around the same `shard`, which asks Linux for the same things, but keeps its rights, and passes the same tests but the one for those. These are the medians and ranges of three runs, on four fast cores of a Core Ultra 7 270K Plus, from before the workers [locked themselves down](../lockdown/README.md#locked-down):

**Rattle's own binary,** `native_relay` at `-O3`:

| For each frame | 1 worker | 4 |
|---|---|---|
| Instructions | 18,181, 18.1k to 18.3k | 17,886, 17.9k to 18.2k |
| of these in the program, not the kernel | 1,177, 1,166 to 1,178 | 1,179, 1,173 to 1,183 |
| CPU time | 3.46 µs, 3.26 to 4.37 | 4.90 µs, 3.46 to 8.47 |

**`mir2rs` and `rustc`,** the same `shard` behind the loop in Rust:

| For each frame | 1 worker | 4 |
|---|---|---|
| Instructions | 18,272, 18.1k to 19.0k | 18,178, 18.2k to 18.3k |
| of these in the program, not the kernel | 1,465, 1,452 to 1,483 | 1,478, 1,468 to 1,490 |
| CPU time | 4.17 µs, 3.49 to 4.47 | 5.65 µs, 3.38 to 8.84 |

**`moq-relay`,** which does more, in moq's own [harness](../fanout/README.md#in-a-relay) by `PARITY_DESIGNS=moq-net just relay-process`:

| For each frame | 1 worker | 4 |
|---|---|---|
| Instructions | 150,001, 150k to 151k | 157,650, 156k to 159k |
| CPU time | 42.87 µs, 40.2 to 48.3 | 50.71 µs, 48.6 to 53.8 |

- **It is nearly all Linux.** More than nine in ten instructions are the kernel's, mostly for one `sendmsg` for each viewer. Rattle's binary has 20% fewer in the program than the one from `rustc`, but that is only about 290 of 18,000, and the ranges of the times overlap. The two loops and allocators aren't the same code, so that 20% isn't the compilers' alone.
- **`moq-relay` does other work.** It encrypts each packet, runs QUIC's acknowledgements, timers and congestion control itself, opens a stream for each group, and has authorization, statistics and a runtime. Ours leaves the network to the kernel's TCP on loopback and has none of the others. Its table says how much room there is, and not what a native relay with QUIC would need. It lost no group in these runs.
- **A connection is dear when new.** For its first second or two each frame cost up to 7,000 instructions more in the kernel, probably as Linux acknowledges the first segments at once. So we count after 2.5 seconds.

## What it lacks

- **TLS, QUIC and authorization.** Anyone who connects can publish anything, and there is no congestion control but TCP's. [Foreign calls](../native_ffi/README.md#foreign-calls) are one way to the first two.
- **A graceful end.** It stops when it is killed.
- **Interop.** There is no `SETUP` and no discovery: a reader has to know the path and the identity of a broadcast. It is IPv4 on loopback only.
- **Most of MoQ.** A subscription is live, for whole groups, from the newest one on. There is no fetch, and one group at a time for each track.
- **A life of many tracks.** The number of a track isn't used again, so a relay ends its service after 65,536 of them. It also stays subscribed to a track that nobody reads any more.
- **Room for more than 32 MiB of groups that stay.** Up to there a worker [moves small ones out of its slabs](../worker/README.md#workers), so quiet tracks can't fill all 64 MiB. Above that, whoever keeps more can still leave others without new groups, and one publisher can do that alone.
- **A way back for a declined track.** Once a publisher says that it won't send a track, nobody gets that from it until it connects again.
- **Clean ends.** If a publisher leaves, readers can miss its last groups. If another has the same broadcast, they have to ask again.
- **Any defense against a forged address.** Whoever can send UDP from a publisher's address and port can send datagrams for it.
