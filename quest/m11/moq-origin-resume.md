# [L] Index the origin's routes, then port and prove moq-net's resume

## Goal

How a reader goes on when its route changes or a session reconnects is one proven state machine. A reader gets each group at most once, and a switch strands nobody. Before anything uses the port, a request for a path costs no more with many claims at that path.

## Plan

[`moq_front`](/rattle/moq_front) and [`front_track`](/rattle/front_track) decide what serves one broadcast and each of its tracks, and [the origin](/README.md#origins) which routes there are, which of them is the best, and who hears of it. What is left, in this order:

1. **An index of the routes, before anything uses the port.** A pick ranks every route that covers the path, and peers choose how many there are. [With 1,000 claims at one prefix](/README.md#origins), a request takes 461,000 instructions, about 460 for each claim, and opening a listing 572,000. A pick alone, in instructions:

   | Claims | 1 | 100 | 1,000 |
   |---|---|---|---|
   | At the path, ours | 2,139 | 48,923 | 442,833 |
   | moq's | 2,576 | 2,728 | 2,798 |
   | Above the path, ours | 2,509 | 51,252 | 463,144 |
   | moq's | 3,940 | 92,210 | 894,579 |
   | moq's, if a listing has the path as its root | 4,396 | 7,089 | 32,421 |

   - Rank the routes at each prefix once for each change, as moq's table does, and walk them until one may serve. Keep [the specification of the best route](/rattle/origin_route/specs/Pick.antt), and prove that the walk gives the same.
   - Above the path, ties are broken by a hash of the path, so no one order holds for all paths. Rank a prefix's routes but for that tie, and look only at those that tie for the first place.
   - It bounds no worst case: claims that tie, or that the reader doesn't see, are still walked. So each session has to limit the claims of its peer as well, as moq does.
2. **The resume**, by which a reader goes from one copy to the next.
   - Port `model/resume` on the track engine, [`kixel_relay`](/rattle/kixel_relay) and [`moq_record`](/rattle/moq_record). `Splice`, `Reroute`, `Park` and `Release` of a front are its events.
   - **Prove:**
     - A reader gets no group twice, and none that is above the boundary from a route that was replaced.
     - Each gap that a switch leaves is asked for, or reported as lost.
     - No waiting reader is forgotten, by linear `Owed` values as in the engine.
   - Take `moq-net`'s `klaw` models, such as `resume_model` and `gaps_model`, as statements of what to prove, for any number of routes and groups.

For both:

- `moq` plans [origins whose scope can shrink](https://github.com/moq-dev/moq/blob/main/quest/0.23/origin-scope/README.md) in 0.23. If that is on `main` when this starts, port it too: a scope that narrows is one more event.
- Nothing panics, and every step ends.
- Split them into crates of about 1,000 lines, as `&mut self` state machines, with an event in and commands out.
- Compare with `moq-net` on random scripts early, before most of the proof. [`parity/origin`](/parity/origin) runs a port inside moq's own tests, and [`moq_origin`](/rattle/moq_origin) is the program for this. The recorded answers should have all that a caller can see, or planted mistakes in the rest go unseen. A question that only a rare order of events asks needs [a test of its own](/generated/moq_origin/tests/late.rs).
- Test the translation in debug, release, ASan, Miri, `wasm32` and `armv7`, and name the files in its `[oracle]`.

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
