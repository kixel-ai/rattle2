# [M] Send and take a track's datagrams

## Goal

`moq_session` serves tracks of datagrams to a peer and takes them from one, on [`track_datagrams`](/README.md#tracks). Today it only lists them.

## Plan

- One crate, with one stream in both directions for each subscription (`0x9`): DATAGRAMS, its updates of the priority, and DATAGRAMS_INFO, whose messages `moq_lite` has. Its IDs come from the same space as SUBSCRIBE's.
- **The driver** gives a datagram as it came, and takes the next one to send. One that the transport has no room for is dropped and never waits.
- **The publisher** sends what comes after the subscription began, urgent ones first, and ends the stream with the track.
- **The subscriber** drops, without a word, what is too long, of an unknown type, of a subscription that it doesn't know, or before DATAGRAMS_INFO.
- **Prove** besides: a datagram leaves only for a live subscription and with a permit of the rights as they are now, as a group's bytes do, none is over 1,200 bytes, and what waits for the driver has a limit.
- **Check** with a transport that loses, repeats and swaps them.
- **Plant** one that leaves after its rights ended, one that comes before DATAGRAMS_INFO, and an ID that a SUBSCRIBE already has.

## Required

- [Share the stream table of both sessions](/quest/m11/moq-lite-session/stream-table.md) - its streams are in there

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
