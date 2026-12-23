# [L] Port and prove kuic's loss recovery

## Goal

What `kuic` knows of sent and received packets, paths and timers is proven: a packet number is accepted at most once, numbers sent only grow, and the bytes in flight are the sum of what is outstanding. It never panics, whatever a peer acknowledges.

## Plan

- Port `spaces`, `slots`, `sent_packets`, `paths`, `mtud`, `bandwidth_probe`, `ack_frequency`, `keep_alive`, `packet_crypto`, `timer` and `state`, about 3,200 lines, with `lost_packets`, `receive_timestamps` and `stats`, to several single-owner crates of under 1,000 lines. They stand on [`kuic_buffer`](/rattle/kuic_buffer), [`kuic_ack`](/rattle/kuic_ack) and [`kongest`](/rattle/kongest).
- **Cut the imports first** that tie these to the connection, as [KUIC_PORTING.md](/rattle/KUIC_PORTING.md#5-the-split) lists: the queues of what to send again and `SentPacket` move below, and functions take the parts of `Conn`, `Route` and `StreamsState` that they need as arguments.
- **Prove:**
  - `Dedup`'s window of bits against a set of numbers, so that no number is accepted twice and one that is too old is refused.
  - Each number sent is above the last, in each space.
  - The bytes in flight are the sum over packets that are neither acknowledged, lost nor dropped, also when keys or a path are discarded.
  - `Slots` for each chunk of 64 packets, with a mask that agrees.
- Seed proofs from `kuic`'s Kani harnesses and `klaw` models of the same modules. State contracts for any size where those have a bound.
- Compare with `kuic` on its own tests and random scripts of sends, losses and acknowledgements, where every counter and timer has to agree. Test the translation in debug, release, ASan, Miri, `wasm32` and `armv7`, and track the files in `rattle/moq.tsv`.
- Plant a window that is off by one, a loss that is counted twice and a timer that is never set again. Each is refused, or found by the scripts.
- Report instructions for each packet sent and acknowledged, against `kuic`.

## Required

- [Connection IDs and settings](/quest/m10/kuic-ids-and-settings.md) - `spaces` uses the queue of IDs, and `mtud` and `ack_frequency` their settings

## Related

- [The stream core](/quest/m5/kuic-mux-qmux.md) - uses the same queues of what to send again

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
