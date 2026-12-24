# [L] Ask for what readers want, as it changes

## Goal

`moq_session` asks a peer for just what the readers of a track want, in one subscription whose ranges follow them, and settles each reader with what the peer says. A reader that wants an older group gets it from the same subscription, or from a new one if this one already gave it up. Today a caller asks for one range by hand.

## Plan

- One or two crates take the place of `session_tracks`' `Subscription`. `Engine::demand` gives what the readers want together. Each change of that becomes one SUBSCRIBE_UPDATE that removes, retunes and adds, and leaves out what already came.
- **Older groups:** 07 has no FETCH. What `moq-net` calls a fill is a range with an end, at a priority of its own, beside the live ones. An update never opens a group again that was dropped, so that one takes a new SUBSCRIBE, which ends with a FIN at once.
- **Too many ranges** for one message are joined across the narrowest gap. If the peer refuses that many, the readers hear why.
- **What a loss settles:** DROP speaks for this subscription alone, OLD only for readers whose max age is no larger than its own, and SKIP for good, in the engine too. END ends those that wait past it. A stream that is reset before its GROUP came is accounted for by its name.
- **Frames that come before TRACK_INFO** wait, within a limit, or stay in the stream.
- Which route a reader goes on with belongs to [origins](/quest/m11/moq-origin-resume.md). This only offers a `Joined` start for it.
- **Prove** besides: what is asked covers what the readers want and wasn't given up, no group is asked for twice in one subscription, and nobody who waits is forgotten, by the engine's linear `Owed`.
- **Compare** what goes on the wire with `moq-net` in `just parity`, for random readers that come, change and leave.
- **Plant** a reader that is settled by an OLD which is too narrow, a DROP that is kept for good, a group that is asked for again in vain, and a change that is never sent.

## Required

- [Share the stream table of both sessions](/quest/m11/moq-lite-session/stream-table.md) - its streams are in there

## Related

- [Serve any ranges, which change](/quest/m11/moq-lite-session/ranges-served.md) - the other side. Whichever lands second runs both against each other

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
