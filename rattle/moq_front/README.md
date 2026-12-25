# Fronts

<!-- proven -->
| Claim | How we know |
|---|---|
| [`moq_front`](#fronts), what moq decides about a broadcast that several routes reach, always has a route that serves, one that is asked, or a reason to wait, and so has each track that somebody reads | **Proven** by Rattle, about its MIR, [in detail](#fronts) |
| `moq_front` decides the same as moq's own, but for three lines | **Tested**, [in detail](#fronts), on random scripts and in moq's own tests |
<!-- /proven -->

What [`moq-net`](https://github.com/moq-dev/moq/blob/2c067cc4821e546c96d6683da7357dbd63a26d1c/rs/moq-net/src/model/front.rs) decides about one broadcast that several routes reach: which route serves it, which copy each of its tracks is read from, and what a reader gets next when a route changes, drains, refuses or closes. [The origin](../moq_origin/README.md#origins) has the table of routes, and Rust does all I/O. The front is told what happens, and each step gives a list of commands. It has one owner and no lock, and times are arguments. moq doesn't use it yet.

| Crate | Decides | Ports |
|---|---|---|
| [`front_track`](../front_track) | What one track is read from, whom it asks next, and when it ends | The tracks of [`front.rs`](https://github.com/moq-dev/moq/blob/2c067cc4821e546c96d6683da7357dbd63a26d1c/rs/moq-net/src/model/front.rs) |
| [`moq_front`](.) | Which route is asked and which serves, the standby of each track on another route, and when nobody needs the front any more | The rest of it |

[`moq_origin`](../moq_origin) has [what safe Rust calls](../moq_origin/src/export.rt), and runs scripts. Each step of a front keeps [`Well`](specs/State.antt), and that has [`Sound`](../front_track/specs/Track.antt) for each track:

| | |
|---|---|
| **No panic or overflow, and every step ends** (`#![total]`), for a 32-bit and a 64-bit `usize` | **Proven** |
| **Something always comes next.** Until a front ends, a source serves, or a route is asked, or the table is to be read. If the table had no route, a claim that lost its session may still come back | **Proven** |
| **The best route serves or is asked** after each read of the table that names one | **Proven** |
| **No reader waits for nothing.** A track that somebody reads has a copy or asks for one, unless there is a reason to wait: nothing serves, another route is asked, the table is to be read or had no route, the source that serves is closing, or its route lost the track and the table hasn't been read since | **Proven** |
| **A track asks only the source that serves, or that of the other route that it moved to**, which the front still holds. While nothing serves, the one that did may still answer. It reads only their copies, or one that it had before | **Proven** |
| **A source that refused a track while it served isn't asked for it again** while the track goes on, and one whose route lost the track only once the table was read again. A track that has finished may ask the source that serves for its last groups, whatever that said before | **Proven**. That another route which refused is left alone is only **tested** |
| **A copy that has ended isn't read again.** Each step of a track reads only copies that it had, or the one that has just answered | **Proven** for each step of a track, and not for a front over many |
| **Each source, question and reader is settled once.** They are linear, so code that forgets one doesn't compile | **Proven** |
| **It decides the same as moq's front, and knows the same after each step**, but for the lines [below](#where-a-front-differs) | **Tested** by `just parity moq_origin`, which runs the port [beside moq's](../../parity/origin/moq-net/lockstep.rs) on 200,000 random scripts, and in the 2,433 tests that `moq-net` has for its model. Of 21 mistakes that we planted by hand, the proof refuses 5 and the comparison sees 15. The last one, which keeps an older error of a track, changes nothing that we found |
| The Rust answers as Rattle's interpreter and as moq | **Tested** on 1,500 of the [recorded scripts](../moq_origin/moq.txt) and 2,702 of the [inputs](../moq_origin/mir/cases.txt) in debug, release and AddressSanitizer ([only built](../../docs/testing.md#which-tests-run-on-32-bits) for wasm32 and armv7), and on some of them in Miri |

**This holds only if its caller does its part:** it reads the table when told to, and says which route is the best and which are gone, for which there is [the origin](../moq_origin/README.md#origins). It says of each source when it closes, and answers each question. It does the commands in their order. It also says when a copy lags behind the one that `Watch` named, which moq judges in [`standby.rs`](https://github.com/moq-dev/moq/blob/2c067cc4821e546c96d6683da7357dbd63a26d1c/rs/moq-net/src/model/standby.rs).

**The proof doesn't say** which commands a step gives, or that a track should move. It has no groups either. Which source brings which group, and that a reader gets each one once, is for [the resume](../track_resume/README.md#resuming-a-track).

**What a peer can make it cost.** Peers name tracks and announce routes, so [`Config`](src/config.rt) bounds both:

| List | Bound |
|---|---|
| The tracks | `tracks`, **proven** |
| The other routes that are looked at | `alternates`, **proven** |
| The routes that are held for standbys | Those, and the ones that served since the last `alternates`. Not proven |
| The routes that a track left, or that refused it | Those that stood at the last `alternates`, and what it left since. Not proven |
| The routes whose source closed | Those that Rust hasn't called gone. Not proven |

An event of one track looks at each other route, and at the lists of that track for each. That takes 7,000 instructions with 8 other routes and 18,000 with 32. News of a route does it for every track, for 5,000 to 6,500 and 17,000 to 19,000 instructions each. These are from Valgrind, with tracks that have left all other routes.

## Where a front differs

- In three places, a track deals otherwise with a source that it has left or that has ended. `just parity` [changes these lines](../../parity/origin/patch.sh) in moq's front, so that all else can be compared.
- It numbers the sources itself, and never takes one that nobody waits for.
- It says when nobody waits for an answer any more, and what becomes of the readers and of those who asked for the broadcast when it ends. moq's caller finds out by asking.
- It bounds the tracks and the other routes, and moq's callers do.
- A track that somebody reads can't be forgotten. moq's callers never try.
