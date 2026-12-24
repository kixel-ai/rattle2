# [L] Port and prove the rest of moq-net's origin, and its resume

## Goal

Which routes a path has and which of them is the best, and how a reader goes on when the route changes or a session reconnects, is one proven state machine for each. A reader gets each group at most once, and a switch strands nobody.

## Plan

[`moq_front`](/rattle/moq_front) and [`front_track`](/rattle/front_track) decide what serves one broadcast and each of its tracks, once they are told which route is the best. They came first and by themselves, since both other parts need them: the [`## Decisions` of their PR](https://github.com/kixel-ai/rattle2/pull/226) have the leave to land in parts and the advisor's ruling. What is left can land in two parts, in this order:

1. **The origin**, which has the table of routes and tells each front of it.
   - Port from `model/origin.rs` how routes rank (`route_order`, with `Epochs` and `Closest`), which other routes a front is told of, and when a front starts, ends and is replaced. Then `announced`, `follow`, and what `standby` and `rival` judge from two copies: that one lags, or that a publisher went silent.
   - `moq` plans [origins whose scope can shrink](https://github.com/moq-dev/moq/blob/main/quest/0.23/origin-scope/README.md) in 0.23. If that is on `main` when this starts, port it, and otherwise leave room for it: a scope that narrows is one more event.
   - **Prove** that the best route is one that stands and that none before it does, that a path with a route has a front or none that asks for it, and what bounds each list that a peer can grow. `moq_front` trusts its caller to call a route gone once it is, so prove that here.
2. **The resume**, by which a reader goes from one copy to the next.
   - Port `model/resume` on the track engine, [`kixel_relay`](/rattle/kixel_relay) and [`moq_record`](/rattle/moq_record). `Splice`, `Reroute`, `Park` and `Release` of a front are its events.
   - **Prove:**
     - A reader gets no group twice, and none that is above the boundary from a route that was replaced.
     - Each gap that a switch leaves is asked for, or reported as lost.
     - No waiting reader is forgotten, by linear `Owed` values as in the engine.
   - Take `moq-net`'s `klaw` models, such as `resume_model` and `gaps_model`, as statements of what to prove, for any number of routes and groups.

For both:

- Nothing panics, and every step ends.
- Split them into crates of under 1,000 lines, as `&mut self` state machines, with an event in and commands out.
- Compare with `moq-net` on random scripts early, before most of the proof. [`parity/origin`](/parity/origin) runs a port inside moq's own tests, and [`moq_origin`](/rattle/moq_origin) is the program for this. The recorded answers should have all that a caller can see, or planted mistakes in the rest go unseen.
- Test the translation in debug, release, ASan, Miri, `wasm32` and `armv7`, and name the files in its `[oracle]`.

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
