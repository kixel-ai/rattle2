# [M] Give frames their timestamps, compression, and headers alone

## Goal

A group of `moq_session` says and reads what `moq-net`'s does: timed frames, compressed tracks, and subscriptions for headers alone. Today it only takes tracks without a timescale, and refuses the rest.

## Plan

- **What a track is** comes from the application with its [offer](/quest/m11/moq-lite-announcements.md), and goes out in TRACK_INFO: timescale, compression, publisher max age, priority and refresh.
- **Timestamps:** `moq_lite`'s `Clock` codes them. Frame 0 is at its group's start, times never go down, and GROUP_END says where the group ends. A group then gets too old by its media too, which the engine can already tell.
- **Compression** is [`flate`](/README.md#deflate), one stream for each group. The engine keeps what is on the wire, so a relay passes it on without inflating, and only a reader of the payload inflates. A frame's inflated size is checked before that, and one that comes out longer ends the group with WRONG_SIZE. The engine already counts what encoders cost.
- **Headers alone** (`Meta`): the same groups and losses, without payloads. They never count as the frames themselves. 08 [plans to drop their sizes](https://github.com/moq-dev/moq/blob/main/quest/0.23/kixel-net/lite-08-and-defaults.md), so nothing else may depend on them.
- **Prove** besides: times never go down within a group nor pass its end, and a reader is never given more than the size that was declared and allowed.
- **Plant** a delta from the wrong frame, a group that ends before its last frame, a size that isn't checked, and an encoder that isn't reset between groups.

## Required

- [Tell a peer which tracks a broadcast has](/quest/m11/moq-lite-announcements.md) - the application says there what a track is

## Related

- [Share the stream table of both sessions](/quest/m11/moq-lite-session/stream-table.md) - it moves files that this changes a little

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
