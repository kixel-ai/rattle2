# Tracks

<!-- proven -->
| Claim | How we know |
|---|---|
| [`moq_track`](#tracks), an engine for a worker's tracks and their cache, strands no reader that waits for a chunk or a group, and never costs more than its maximum | **Proven** by Rattle, about its MIR, [in detail](#tracks) |
| `moq_track` evicts the same groups as `moq-net`'s cache, and gives its readers the same ones | **Tested**, [in detail](#beside-moq-net) |
<!-- /proven -->

What `moq-net`'s tracks, groups, readers, datagrams and cache do, for one worker, at [`1331ffe`](https://github.com/moq-dev/moq/tree/1331ffec0200ceedb86f5d3b18cac7afc527f69e), but for [what differs](#beside-moq-net). It has one owner. Commands go in by `&mut`, and `pop_woken` and `pop_event` give what they cause. There is no lock and no reference count, and no `unsafe` but for [the slabs' one](../slab/README.md#slabs). [`rattle-track`](../../track) wraps it in safe Rust with the tasks' `Waker`s, and wakes all of them when it is dropped. Only Rattle can call its datagrams, its pace and `track_subscriber` so far.

| Crate | What it has |
|---|---|
| [`track_ledger`](../track_ledger) | What each group and track costs, for which account, and the tables that they are in |
| [`track_parts`](../track_parts) | A group, a track's groups by key with the gaps between them, and who waits for what |
| [`track_late`](../track_late) | When groups came and how far their media goes, which says how late one is |
| [`track_demand`](../track_demand) | What readers ask for, and what that adds up to for the publisher |
| [`track_datagrams`](../track_datagrams) | Tracks of datagrams |
| [`track_engine`](../track_engine) | The engine: eviction, readers, pace, and sources that another one replaces |
| [`track_subscriber`](../track_subscriber) | One subscription to any number of ranges by time: which group is next. It opens a reader of the engine for each |
| [`moq_track`](.) | What Rust calls, and the scripts that both sides run |

What must not be forgotten is a linear value, which Rattle lets nobody drop. A reader that parks leaves an [`Owed`](../track_parts/src/owed.rt), and only waking it takes that away. A group's or track's space in the budget is a `Bill`, and a cost that changed is an [`Unbilled`](../track_ledger/src/ledger.rt) until it is billed.

| Claim | How we know |
|---|---|
| Every command ends, and none panics, overflows, or reads out of bounds, whatever the calls and their order | **Proven** by Rattle |
| A reader is told to wait only if a group, a gap or the track's end keeps its `Owed` | **Proven**: `Step::Wait` needs a [`Ticket`](../track_parts/src/owed.rt), which only parking makes |
| No `Owed` is lost: it stays where it is until it is settled, also when a group is evicted or a track closes | **Proven**, by its type. That the wrapper which Rust holds closes the engine is **tested** |
| Nobody waits in a group for a chunk that is there, or in one that ended | **Proven** ([`Group`](../track_parts/src/group.rt)) |
| Nobody waits at the track's end or in a gap for a group that is there, nor in the part of a gap that a caller says won't come | **Proven** ([`Timeline`](../track_parts/src/timeline.rt)) |
| Once a group, a gap or a track's end is asked at a time, nobody waits there for that time or an earlier one, by the clock or by the media | **Proven** (`expire` of each). That each frame and `advance` ask those that are due is only **tested** |
| A reader that changes its range or budget no longer waits for what it wanted before, and is woken if it did | **Proven** ([`retune`](../track_engine/src/asks.rt)) |
| When late groups are taken back, or the end of a track is, no group and no gap between others that is there changes | **Proven** ([`reopen` and `go_on`](../track_parts/src/timeline.rt)). Which groups come back is **tested** |
| If a source says that it answers for its groups, a reader waits for what it says: which group a live reader starts with, which one there never is, which one only a more patient reader gets, and where the track ends, which is over once nothing is late that somebody waits for. A group that was skipped stays so, whoever asks for it later, unless the track had more than 64 runs of skips that lie apart: then it [forgets](../track_parts/src/holes.rt) that the lowest was final, and may wait for that again | **Tested** only, by [scenes and random scripts](../../generated/moq_track/tests/settling.rs): nobody gets a group twice, sleeps while one is there for it, or is left waiting once all is answered. No session answers so yet |
| A writer only waits for readers while its group is open and has the chunk that the fastest one takes next | **Proven** ([`Group`](../track_parts/src/group.rt)). That this one's next step wakes it, or its leaving, is **tested** |
| A writer that waits for room is woken before its group ends or is evicted. There is one for each group, and another that takes its place wakes it | **Proven**, by the type of its [place in line](../track_engine/src/stall.rt), which can only be settled. That it is woken once there is room, and the first in line once a tick to evict what can go by then, is **tested** by [scripts](../../generated/moq_track/tests/stalled.rs) |
| The newest group up to a key isn't after it | **Proven** ([`newest`](../track_engine/src/engine.rt)). That there is none between them, how many frames it has and whether it is over is **tested** |
| A subscription is given no group twice, also after its ranges changed | **Proven** ([`poll`](../track_subscriber/src/subscriber.rt)): what it is given it didn't have, and has from then on, and no call takes a group from what it had |
| The group that it is given is there and in one of its ranges, and goes before every other one that is there, in a range, not had, and not found too late: the newest first, or the oldest. So a missing group holds nothing up, and if it is given none, then none is left | **Proven** ([`poll`](../track_subscriber/src/subscriber.rt)), but for the answer that there is no room for a reader. Which groups are too late, and where a range by time starts, is **tested** |
| It passes over no group as had that is there and that it wasn't given, unless that is from before its `floor` | **Proven** ([`Takes`](../track_subscriber/specs/Unread.antt)), for those that are there at the time. That a group that failed is still given if it comes again is **tested** by `wanted`. That the floor only rises once it would tell apart more than 4,096 runs of groups, or is asked to free some, is **tested** by [our own script](../../generated/moq_track/tests/folded.rs), as is that late groups count too. `moq-net` ends the subscription instead, [as below](#beside-moq-net) |
| In a range that asks for order, keys only go up | **Not so**, and not in `moq-net` either: a group that comes late is given after a later one. [`track_engine`](../track_engine)'s own reader keeps the order. What is **proven** is that the oldest one there goes first |
| The frame that a reader goes on with after some are gone is the first one there | **Proven** that a group counts each whole frame that it dropped ([`Group`](../track_parts/src/group.rt)). That the reader is told of that count is **tested** |
| Everyone who waits for a datagram is woken once the next one or the end comes | **Proven** ([`Held`](../track_datagrams/src/held.rt)) |
| If a session has too much, what pays next is the first of these: a floor, frames that readers took and that the source can give again, a live edge that nobody reads and nothing brings back, frames that readers took and nothing brings back, any live edge. Of each kind it is the lowest rank, and of that the oldest | **Proven** ([`next`](../track_engine/src/turns.rt)). That each track is filed as the kind that it is, and that paying in this order sheds what `moq-net` sheds, is **tested** by `heads` |
| A track has at most 4,096 gaps between its groups once it counted them, as many runs as `moq-net` keeps. A peer says how many there are, and a late group or a skip looks at all | **Proven** ([`trim`](../track_parts/src/timeline.rt)). That the engine counts them after each group and skip is **tested** by [our own script](../../generated/moq_track/tests/gaps.rs) |
| A peer that says a skip again changes nothing and wakes nobody | **Proven** ([`skip`](../track_parts/src/timeline.rt)), if the skip ends before the newest group and no gap opened there since |
| What is billed is never more than the maximum. It is the sum of all bills, and each account has the sum of its own | **Proven** ([`Ledger`](../track_ledger/src/ledger.rt)) |
| When a write or an eviction changes a group's content, its bill becomes what the group costs then | **Proven**. For which accounts it counts then is only **tested** |
| A quiet group that moves to the heap keeps no byte in a slab, and nothing else about it changes. If the engine says that this was enough, a slab is free | **Proven** ([`move_out`](../track_parts/src/group.rt), [of the engine](../track_engine/src/policy.rt)). That its bytes stay the same, and that a write is only cut short while more than half of the slabs' room is in use, is **tested** by [our own script](src/quiet.rt) |
| A wake reaches the task | **Tested**. It is in `rattle-track`, after the proof |
| It answers as `moq-net` does | **Tested** by `just parity moq_track`, [as below](#beside-moq-net) |
| Frames that come in parts, payloads that readers pin, slabs that run out, and sessions that share a budget with others | **Tested** only by [our own scripts](src/cases.rt), which check each byte, that nobody was stranded, and that the bill adds up |

## Beside `moq-net`

The engine follows [moq#14229](https://github.com/moq-dev/moq/pull/14229) for late groups. A first frame at the group's timestamp key verifies its start for live joins and expiry without bounding the groups around it. [The parity harness](../../parity/net/patch.sh) backports this rule to `moq-net` at `1331ffe` until the pin moves.

`just parity moq_track` compares eight scripts on that code and ours. It requests 500,000 random inputs per script except for `ahead`, which requests 15,625 because it fills frames of 4 MiB. Both sides must agree after every step.

| Script | What it does |
|---|---|
| [`cache`](../../parity/net/moq-net/cached.rs) | Writes to three tracks until groups go. Compares the bytes of every recent group, what is used, pinned and floating, what readers have on record, parked encoders, and groups that are asked for again |
| [`late`](../../parity/net/moq-net/late.rs) | Groups come late or never, with frames of any time, and four readers in order change their budgets and where they stop. In half of them the groups come from a session, so that their frames may be as late as the next one's start. Compares why a group was dropped too: too late, or gone |
| [`ahead`](../../parity/net/moq-net/ahead.rs) | Writers wait while they are a window ahead of their group's fastest reader |
| [`moves`](../../parity/net/moq-net/moves.rs) | Readers ask for groups, from a route that breaks off or that another one replaces |
| [`heads`](../../parity/net/moq-net/heads.rs) | A session is over its budget, so that live groups of three tracks lose their middle, or all, and keep their first frames for new readers. Some tracks have readers, or a source that gives groups again. Compares the newest group, its newest frame, and whether it is over |
| [`asked`](../../parity/net/moq-net/asked.rs) | Readers change their ranges, priorities and orders, and the publisher sees what they add up to |
| [`wanted`](../../parity/net/moq-net/wanted.rs) | One subscriber has up to four ranges, which overlap, change and end, in both orders, over groups that come late, end, fail, come again and expire. Compares which groups it is given, in which order, when it has to wait, whether it was woken before each, and when its ranges are over |
| [`datagrams`](../../parity/net/moq-net/datagrams.rs) | Datagrams of up to 64 KiB, and readers with priorities, some of whom come too late |

What differs from `moq-net`, which the scripts leave out:

- **Room.** Ours has a hard maximum too, and a number of slabs. A write that doesn't fit evicts more, and then takes only a part, and says so. `hold` then has the writer wait until there is room, also if there was no memory for a slab, and drops its group once it got nowhere for the config's `grace`. `moq-net` never waits for memory. Small groups that moved to the heap can take up to half of the slabs' room beside them, which `allocated` leaves out. A track forgets its oldest gaps and evicted groups if there is no room to remember them. If no whole group can go, live edges that grow lose their oldest frames.
- **Two tracks can't show one group.** It is in one track.
- **What one reader reads.** The engine's own reader takes one run of groups by their keys, in order. `track_subscriber` has any number of ranges by time, and takes them in one order, as `moq-net`'s `track::Subscriber` does: that of the range with the highest priority. `moq-net` can also give each group as it comes, says which ones it left out, and asks the source for those that were evicted. Ours does none of these, so a range ends without the groups that are gone.
- **Which groups a subscription waits for.** These cases differ, so `wanted` leaves them out or compares no more after them:
  - `moq-net` may give a group once more that left the ranges and came back, or wait for it for good. Ours never does.
  - Once a later group was given, `moq-net` forgets missing ones that would be too late. Ours keeps them until the engine gives them up, so it still gives one that comes to a range that waits longer now, and says later that its ranges are over.
  - A group between two ranges makes the ones before it late in ours, and not in `moq-net`.
  - If a group fails that a range had yet to get, and that range starts before all that is there, `moq-net` waits for good, and ours is over.
  - If the ranges leave a group that was too late for its publisher's own limit, and come back, `moq-net` may give it after all, once a later group failed or another one came between. Ours doesn't.
  - If a group that was too late fails and comes again, and what made it late failed too, `moq-net` gives it. Ours remembers that it was late.
- **Batches.** `moq-net` takes frames in batches, counts them as read before it gives them, and still gives them once their group is aborted. The scripts' readers take whole batches, or all that is there, where both count the same.
- **Gaps.** `moq-net`'s reader decides that a missing group is too late when it takes the group before it, and ours when it comes to the gap. So ours still gives one that lands in between, in order. That shows only if the reader's range ends before the next group. A group whose reader has more time again is waited for again in ours, if nobody passed it yet.
- **A group that comes again.** `moq-net`'s reader in order still knows that it was dropped, if that was after the reader took the group before it. If the new one is too late when the reader comes to it, it isn't given any more. [Ours gives it](https://github.com/kixel-ai/rattle2/issues/221) if the group that made it late is dropped. `moq-net` also still counts the times that the group had before, and ours starts over.
- **Groups from a session.** `moq-cli` 0.22.0 to 0.22.4 ends each group with a frame at the time of the next one, so `moq-net` allows that in what a session receives, until 0.23. Ours does for a track that its session called [`receive`](../track_engine/src/engine.rt) for, as [`moq_session`](../moq_session/README.md#sessions) does for each with times.
- **Who is told when.** The most patient reader says how long all of them wait for a missing group. If that one's budget shrinks, `moq-net` wakes the others when the old time is up, and ours at once.
- **Too many gaps.** A publisher that leaves more than 4,096 gaps between its groups, and doesn't say that nothing comes there, ends each of its subscriptions in `moq-net`, with an error after which it may subscribe again. Ours goes on: the engine closes the gap that is there for the longest, and `track_subscriber` its lowest, so a group that comes there later isn't given, and nobody is told. [`moq_record`](../moq_record) and [a session](../moq_session/README.md#sessions) do as `moq-net`.
- **Skips.** `moq-net` drops the unfinished groups in a range that a publisher skips, and refuses those that come later. Ours leaves them alone, and the publisher aborts them.
- **Routes.** `moq-net` has a copy of a track for each route, and ours has one for all. So ours keeps what an old route gave, and asks the new one only for the rest. Both ask a route at most twice for the rest of a group, but `moq-net` counts a frame that a new route goes on with apart. If a route refuses the rest, `moq-net` waits for the next one, and ours leaves that to its caller, as [`track_resume`](../track_resume/README.md#resuming-a-track) does.
- **Asking again.** Ours remembers, and bills, which groups can be asked for again, and in `moq-net` that is any key. An answer stays in ours while its reader is in it, and in `moq-net` until the reader took it.
- **Once a track ended,** ours forgets its gaps, makes room for what its readers have on record, and can still be asked for groups that it lost. `moq-net` bills those gaps until the track is gone, and makes no room. The scripts have no broadcast, so in them `moq-net`'s can't be asked any more, and [our own script](src/cases.rt) tests that alone.
- **Short of memory.** If all tracks together have too much, `moq-net` drops what readers took of live groups before it drops cold ones, and asks for the middle again if somebody wants it. Ours drops cold groups first, and a reader that fell off the front goes on where the group still has frames, and is told which frame that is.

**What moq's TypeScript does.** `just track-js` gives three scripts to [`js/net`](https://github.com/moq-dev/moq/tree/1331ffec0200ceedb86f5d3b18cac7afc527f69e/js/net) on 20,000 random inputs and the recorded ones. `asked` and `datagram` agree with `moq-net` on all 20,048 inputs each, apart from the final cache byte count that JS lacks. Of 20,049 `late` inputs, 18,705 agree exactly and another 1,106 differ only in frames that `js/net` delivers before reporting a dropped group. Among the other differences we found the following.

- The pinned `js/net` leaves a late group unverified even when it starts at its key. In the recorded regression, its reader waits for group 0 after group 1 returns and reaches time 2. The engine expires group 0.
- A dropped group still limits the times of those before it.
- A reader gives a late group up for good when it first looks. So it doesn't come back to it if the group that made it late is dropped.

`cache`, `ahead`, `moves` and `heads` ask about costs, windows and routes, for which `js/net` has its own rules, so we didn't compare those.

**What the scripts see.** We planted 18 mistakes in the engine by hand, such as three asks where two are allowed, a deadline one tick late, or a shorter budget that wakes nobody. The scripts saw 16, and the proof refused another. `<` for `<=` at the edge of the pacing window stays unseen. In `track_subscriber` we planted four: a group that two ranges get twice, a wait for a missing group, a range that starts one group late, and a group that isn't given if it failed and comes again. Of 20,000 inputs, `wanted` saw the first three in 7% to 44%, and the last in 6. The proof refused the first two. Since the engine sheds in the order above, we planted three more: no edge counts as unread, one that a reader has yet to take does, and a session's frames may not be as late as the next start. `heads` saw the first two and `late` the third, each in 20,000 inputs. Of the contracts above, each refused a planted mistake: unread edges after taken frames, one gap too many, and a skip or a late group that wakes others.

**The Rust is tested** on [its recorded scripts](mir/cases.txt), with the answers of Rattle's interpreter and, for three of the ten functions, of `moq-net`, in debug, release and AddressSanitizer ([only built](../../docs/testing.md#which-tests-run-on-32-bits) for wasm32 and armv7). Miri takes [some](../../docs/testing.md#which-cases-miri-runs).

**It takes fewer instructions than `moq-net`**, also for one reader. `just rs-bench moq_track` writes groups to a full cache of 64 KiB, and each reader reads every frame as it comes. Instructions for one group:

| Frames of a group | Readers | `moq-net` | engine | |
|---|---:|---:|---:|---:|
| 1 of 64 B | 1 | 56,150 | 10,413 | −81% |
| 1 of 64 B | 64 | 1,463,366 | 86,649 | −94% |
| 1 of 64 B | 512 | 14,268,353 | 609,089 | −96% |
| 30 of 64 B | 1 | 189,255 | 40,883 | −78% |
| 30 of 64 B | 64 | 5,330,478 | 746,980 | −86% |
| 30 of 64 B | 512 | 44,022,715 | 5,760,155 | −87% |
| 30 of 1200 B | 1 | 176,878 | 40,343 | −77% |
| 30 of 1200 B | 64 | 5,310,177 | 744,811 | −86% |
| 30 of 1200 B | 512 | 43,836,601 | 5,743,835 | −87% |

Timestamps, budgets that change and the pace cost the engine 16% to 40% more for a group of one frame, 12% to 15% more for 30 frames and one reader, and nothing for 30 frames and more readers.

These don't do the same work. `moq-net` locks, since its readers may be on other threads. The engine is for one thread, and copies each frame into a slab, where `moq-net` shares the caller's `Bytes`. That is why it takes more where payloads are large and few read them: 2.2 times as much for the recorded `ahead` and 1.9 times for `datagrams`. `heads` takes the same. `memcpy` and `memset` are 98% of `ahead`. `memset` clears slabs whose memory was used before, and [counts for more than it costs](../../docs/proving.md#what-a-count-of-instructions-misses). For threads there would be [one engine each](../worker/README.md#workers).

[moq#13065](https://github.com/moq-dev/moq/pull/13065) made a group dearer for one reader, from 242,000 instructions to 375,000, through a relay's whole front. The engine has no such layer, so that number isn't compared here.

**A subscription costs a third of `moq-net`'s,** for each group that it is given: one reader takes 1,024 groups of one frame with `poll_recv_group` or `track_subscriber`, without reading the frame. Instructions beyond those of the same track with no reader:

| The groups are read | `moq-net` | `track_subscriber` | The engine's reader |
|---|---:|---:|---:|
| as they come | 17,610 | 5,507 | 1,576 |
| in the end | 14,494 | 5,343 | 2,192 |

This is for groups with nothing missing between them. Where one may still come between any two, each is a run of its own until the engine gives those up. Each group that is given then takes about 1,200 instructions more for every such run whose groups are still in the cache.

So a session [has its own search](../session_serve/src/find.rt), which asks the engine for the next group of each range. It wouldn't get shorter by `track_subscriber`: it tells the peer each run of groups that it left out, which that one doesn't say.

## What each lever is worth

Each change alone, by `swole sim`. A row of the first table is measured on top of the one before it. These are in the Rattle source, so the proofs above are about the code with them:

| Change in Rattle | Where | Instructions |
|---|---|---:|
| Read an object's properties where they are, and write what stays to one buffer, with no list of them | Object properties | 7,117,722 to 5,172,682 (−27%) |
| Our benchmark's own script appends a varint without a buffer for each, as moq's does. This makes no codec faster | Object properties | 5,172,682 to 4,032,679 (−22%) |
| Look a path's heads up by their text, once, and not by a new `Path` that is taken out and put back | Namespace requests | 9,608,457 to 7,483,680 (−22%) |
| Keep the newest announcement of a head beside its set, which is then mostly empty | Namespace requests | 7,483,680 to 6,844,497 (−9%) |
| Share a path's text with its last head, and work out a size before making the text | Namespace requests | 6,844,497 to 6,359,130 (−7%) |
| Write a namespace's fields from the path, with no `Vec` for each | moq-transport messages | 6,777 to 6,477 (−4%) |
| Look a reader and its group up fewer times for each frame | Tracks with 1, 64 and 512 readers | −2% to −7%, −11% to −18%, −12% to −19% |
| Move only the end of a run of groups that grows, and not take the run out of three trees and put it back | The ledger's steps with 0, 10 and 100 in 256 late | −52%, −49%, −34% |

Without the script's change, object properties would take 6% fewer than moq's. `kongest` and `slab` have none of these, and take what they took.

What we tried and left out:

| Lever | Wire codecs | `kongest` | `slab` | Tracks |
|---|---:|---:|---:|---:|
| `noalias` on every pointer that a function takes, before the changes above | −1.6% to +0.5% | ±0.0% | −0.9% to +1.2% | −4.1% to −2.4% |
| The same, after them | −1.6% to +2.3% | ±0.0% | the same | −2.4% to −0.7% |
| Move large values rather than copy them | ±0.0% | not measured | ±0.0% | ±0.0% |
| `select_unpredictable` for how far a group was read | | | | 0.0% to +0.5% |

- **`noalias` isn't sound that way**, and is only here as the most that a sound pass could add. MIR doesn't say which pointers were a `&mut`, so `mir2rs` would have to take that from elsewhere, and a mistake would be undefined behavior. The compiler can't know it, but the source can: fewer lookups gave the engine up to five times as much, and that is proven.
- **Moves** are sound, since `rustc` checks them, but changed nothing, so LLVM seems to leave those copies out already.
- **`arena::Arena`** has nothing left to hold. Only `Vec` and `Box` take an allocator, and a path is an `Arc<str>`. The one list that lived as long as a call, an object's properties, is gone.
- **`extend_zeroed`** saves clearing memory, which none of these paths do.
- **`std::algebra::Half`** is only there for proofs, and is no code. The engine has one owner, so there is nobody to agree with.
