# QUIC recovery

<!-- proven -->
| Claim | How we know |
|---|---|
| [QUIC's loss recovery](#quic-recovery): a packet number is accepted at most once, those sent only grow, and the bytes in flight are the sum over the packets that are tracked | **Proven** by Rattle, about its MIR |
| It answers as moq's own `kuic` does | **Tested**, [in detail](#quic-recovery) |
<!-- /proven -->

Eight crates know what a connection sent and received, and when it has to act, at [`db25a88`](https://github.com/moq-dev/moq/tree/db25a8857684861cefd2bdd681d4ec310fd9c46d/rs/kuic):

| Crate | Holds | Ports |
|---|---|---|
| [`kuic_numbers`](../kuic_numbers) | Which packet numbers came, which to acknowledge, and which to send | `spaces.rs`, `receive_timestamps.rs` |
| [`kuic_resend`](../kuic_resend) | The frames to send again | `spaces.rs` |
| [`kuic_sent`](../kuic_sent) | The packets that wait for an answer, and what of them is in flight | `slots.rs`, `sent_packets.rs`, `paths.rs` |
| [`kuic_timing`](../kuic_timing) | Timers, RTT, keep-alive, ACK frequency, counters and the phases of a connection | `timer.rs`, `paths.rs`, `keep_alive.rs`, `ack_frequency.rs`, `stats.rs`, `state.rs` |
| [`kuic_probe`](../kuic_probe) | The searches for the MTU and for more bandwidth | `mtud.rs`, `bandwidth_probe.rs` |
| [`kuic_spaces`](../kuic_spaces) | Packet number spaces, and the packets that count as lost | `spaces.rs`, `lost_packets.rs` |
| [`kuic_paths`](../kuic_paths) | Paths, and the addresses that each was at | `paths.rs` |
| [`kuic_loss`](../kuic_loss) | What an ACK, a loss and a timeout do to a path | `connection/mod.rs`, `packet_builder.rs` |

[`kuic_recovery`](.) is the program that runs the first seven, and [the keys](../kuic_keys/README.md#the-keys-of-a-connection). `kuic_loss` is translated and compared with `kuic` as part of [the connection](../kuic_connection/README.md#a-connection-for-rust).

| | |
|---|---|
| **No panic, overflow or read out of bounds** (`#![never_panics]`), and every method ends (`#[total]`), for a 32-bit and a 64-bit `usize`. The scripts aren't total. `kuic_loss` says so for any congestion controller that never panics | **Proven** |
| **A packet number is accepted at most once** over any run of packets ([`at_most_once`](../kuic_numbers/lemmas/Once.antt)). One that is too old to tell is refused, and any other that didn't come is accepted ([`Inserts`](../kuic_numbers/specs/Dedup.antt)) | **Proven** |
| **The numbers sent in a space only grow,** also with the ones that are skipped ([`grows`](../kuic_numbers/lemmas/Growing.antt)) | **Proven** |
| **The bytes in flight are the sum over the packets that are tracked** ([`Outstanding`](../kuic_sent/src/flight.rt)), for the address that a path is at and for the one before. That stays so when a packet is acknowledged or lost, keys are discarded, or the path moves, goes back or stays | **Proven**, as an invariant of its type |
| **Each packet that was sent leaves flight once, or is there still,** over any run of calls on a path, whether it's acknowledged, lost, given up or its keys go ([`each_once`](../kuic_loss/lemmas/Once.antt)). The numbers have to grow, as those of [`SentNumbers`](../kuic_numbers/src/filter.rt) do | **Proven** |
| **The timer of loss detection is set while a packet asks for an ACK,** after an ACK that is no error, a timeout, a packet that is sent, and keys that go ([`Armed`](../kuic_loss/specs/Timer.antt)). [`Excused`](../kuic_loss/specs/Timer.antt) names each exception: the connection is closed, the address isn't validated and got three times what came from it, 1-RTT until the handshake is confirmed, and packets that went to an address before | **Proven** |
| **Packets are found by their numbers** as in [a sorted list](../kuic_sent/specs/Entries.antt), and the mask of each 64 [agrees with its slots](../kuic_sent/specs/Slots.antt) | **Proven** |
| A path's packets are all dropped with it. A slot never drops its value, and to leak is safe, so only [one contract](../kuic_sent/src/chunks.rt) says so | **Proven** for `Chunks::clear`, and **tested** with AddressSanitizer and Miri |
| The next deadline is the first one that is set. A connection's phase only moves forward, and it keeps its first reason to close | **Proven** |
| The MTU rises only when a probe is acknowledged, and no probe is larger than what the peer takes | **Proven** |
| Which packets an ACK is the first to acknowledge, and that one of a skipped number is an error ([`newly_acked`](../kuic_spaces/src/numbers.rt)). What waits to be sent again. When a path asks for fewer ACKs | Only **tested**, as in the last row. No contract says what they do, only that they end and never panic |
| Which packets count as lost, what an ACK does to the round trip and tells the congestion controller, and to when that timer is set ([`kuic_loss`](../kuic_loss)). No contract says that, only that each call ends | Neither: it follows `kuic` line by line, and what it decides is **not tested** yet |
| The Rust that we translate it to answers as Rattle's interpreter and as `kuic`'s own files | **Tested** by 12 scripts, one of which follows `kuic`'s own tests, on [462 recorded inputs](moq.txt) in debug, release and AddressSanitizer ([only built](../../docs/testing.md#which-tests-run-on-32-bits) for wasm32 and armv7), on a sixteenth of the shorter ones in Miri, and by `just parity kuic_recovery` on 2 million random inputs of each kind |

The scripts reach every function of the first seven crates, but for the few that only `kuic_loss` calls.

No contract says that an ACK's timer is set again after an ACK, or that an ACK has the last packet of each range. Both are only **tested**, by the recorded scripts.

**It differs from `kuic` in shape, and in a few answers:**

- **What it takes from the connection is an argument** or a small trait: the streams, randomness, and comparing reset tokens in constant time.
- What is in flight is in `Outstanding`, with the packets that it counts, and not in each address. No caller can forget to subtract one.
- Where `kuic` asserts, as when it runs out of packet numbers, sequence numbers or generations, ours returns `None` or `false`.
- ACK frequency compares two delays in integers, and `kuic` with an `f32`. The scripts avoid delays where only the rounding decides.
- The scripts keep to what `kuic`'s connection does, such as to find losses from the oldest packet up. Late packets come in another order.
- `qlog`'s metrics, the route's hooks and what streams count of their credit aren't ported.

## What a packet costs

`just rs-bench kuic_recovery` counts the instructions of a steady flow, with those of the script around it, which is the same on both sides. This is measured, and not proven.

| Instructions for each packet | `kuic` | Ours | |
|---|---:|---:|---:|
| Sent and acknowledged, 10 in flight | 812 | 970 | +19% |
| The same, 1,000 in flight | 820 | 985 | +20% |
| The same, and one in 10 is lost. Each ACK is held against the hundreds that were lost before | 1,134 | 1,419 | +25% |
| The same as the second, without stream data | 780 | 809 | +4% |
| Received, with an ACK for every other one | 407 | 349 | -14% |

Without losses, nearly all of the difference is the stream frames of a packet. `kuic` keeps the first one inline, and ours are a `Vec`, which allocates. With losses, the script copies each ACK for `kuic`, and the 214 instructions of that are left out here. Ours has what reading the ACK costs.
