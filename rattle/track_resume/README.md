# Resuming a track

<!-- proven -->
| Claim | How we know |
|---|---|
| [`track_resume`](#resuming-a-track), what a track's readers go on with when its route changes, writes no group twice, takes nothing new from a route that was replaced, and has each group that readers want owed by a source while there is a route | **Proven** by Rattle, about its MIR, [in detail](#resuming-a-track) |
| `track_resume` decides the same as moq's own, but for [what differs](#where-the-resume-differs) | **Tested**, [in detail](#resuming-a-track) |
<!-- /proven -->

[`track_resume`](.) says how a track's readers go on when its route changes, or when a session is lost and comes back. It ports [`model/resume`](https://github.com/moq-dev/moq/blob/2c067cc4821e546c96d6683da7357dbd63a26d1c/rs/moq-net/src/model/resume.rs) of `moq-net`. moq doesn't use it yet.

It holds no frames and knows no time. [`Resume`](src/resume.rt) takes what happened, and gives [commands](src/command.rt): ask this source for these groups, stop asking it, give these up, or drop a group that nobody brings any more. A [front](../moq_front/README.md#fronts)'s `Splice` and `Reroute` are its `splice`, its `Park` is `park`, and its `Release` is `release`. The groups are in [`track_engine`](../moq_track/README.md#tracks), which has one track for all sources, and `track_subscriber` reads them. [`resumes.rt`](../moq_origin/src/resumes.rt) puts all three together.

A new route takes over at the newest group that has begun, the **boundary**. It is asked for all that readers still want. The routes before it are only asked for what is below that, until those groups are whole.

| | |
|---|---|
| **No panic or overflow, and every step ends** (`#![total]`) | **Proven** |
| **No group twice.** A feed may begin a group only if nobody did and it is neither whole nor given up, and may go on with one only if somebody began it. By either it is the group's writer | **Proven** ([`begin`](src/resume.rt)). That a reader isn't given one twice is proven of [its subscription](../moq_track/README.md#tracks) too, also if a group was given up, and then comes from the next route |
| **Nothing from the boundary on comes from a route that was replaced**, however many there were | **Proven** (`Well.under`, and `allowed` of `begin`) |
| **A switch leaves no gap open.** Each group that readers want and that isn't settled is owed by the new route, which was asked for it now or before. After every step, some source owes each such group, unless there is no route and the front has yet to name the next one | **Proven** (`asked` of `splice`, and `Well.asked`) |
| **What is given up is reported**, in the same step, but for groups that the caller itself says are whole or won't come | **Proven** (`told`), for each step |
| **The track isn't over early.** It says so only once every group that readers want is settled, also while there is no route | **Proven** (`ends`), for each step |
| **No waiting reader is forgotten.** Each group that has begun is a linear [`Owed`](src/command.rt), which only its last frame or a `Drop` settles. While it is there, a source writes it, or its rest is wanted and owed as above | **Proven** (`Well.awaited`, and by its type) |
| **It decides as moq**, but for [what differs](#where-the-resume-differs) | **Tested** by `just parity moq_origin`, on 200,000 random scripts of three sources and eight groups: which frames a reader has after each step, what is lost, what the route is asked for, and when the track is over |
| The Rust answers as Rattle's interpreter and as moq | **Tested** on [1,500 of the recorded scripts](../moq_origin/moq.txt) and 1,801 inputs, in debug, release, AddressSanitizer, wasm32 and armv7, and on some of them in Miri |

moq checks the same with [`resume_model`](https://github.com/moq-dev/moq/blob/2c067cc4821e546c96d6683da7357dbd63a26d1c/rs/moq-net/src/model/resume_model.rs), on random switches of its own code. The proof holds for any number of routes and groups.

**Only tested:** that a route is asked twice for the rest of a group and no more, that a route which was replaced stays the writer until the new one has more, and that the track is over as soon as it can be. **Not run by any script:** `park`, `end`, `start` and `reopen`. Only the proof covers these.

**This holds only if its caller does its part:** it obeys the commands in their order, writes only what `begin` allows, says when a feed ended a group, a stream or itself, and gives each `Owed` back or drops its group. It decides by the clock what comes too late, as with `skip`.

**What a peer can make it cost.** Each step first trims to 4,096 runs what is settled, what only the routes so far didn't have, and what the route doesn't have. That these stay so few isn't proven. Too many settled runs give up the lowest gap and report it, where moq ends the reader. A step looks at all runs, at each feed, and at each group that has begun and isn't whole. The caller has to limit those groups, as by the engine's budget.

## Where the resume differs

The scripts leave these out. [Tests of our own](../../generated/moq_origin/tests/resumes.rs) have the first three and the end, and nothing tests the other two:

- **One source writes a group.** In moq, a reader goes on from whichever copy has more of it. Ours takes only the frames of one source, until the route has more.
- **A route that lacks a group ends nothing.** If a reader is in a group from a route that was replaced, moq cuts it off once the new one says that it doesn't have that group. Ours goes on while the old one brings it.
- **Whose fault a cut is.** Both ask a route twice for the rest of a group. moq also counts what a route before it cut, and a session that was lost, and then gives the group up. Ours counts only what this route cut, and else waits for another source that owes it, or for the next route.
- **A loss is reported at once.** If it is below the boundary, moq says so only by an error at the track's end. If a group that was given up still comes from a later route, moq gives it to the same reader, and ours only to those that ask for it then.
- **The end.** Ours is over once every group is whole or given up. moq also waits for the route to close its stream, and gives up what a replaced copy may still have once the reader's budget of time is spent. In ours, the caller says that by `skip`.
- **What a replaced route is asked for.** Ours may ask for a bit more: all below the boundary that it was asked for before.
