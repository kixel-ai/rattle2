# [M] Spike moq-lite's session as a proven state machine

## Goal

One slice of a `moq-lite` session, subscribing and publishing a track, runs as proven `&mut self` steps with no IO, future or lock. It shows whether `moq-net`'s session drivers can be ported that way, and gives the split and the cost of the rest.

## Plan

- `lite/` and `ietf/` have about 47,000 lines outside their tests, and drive streams through `kio` tasks. Turn one path of `lite/publisher` and `lite/subscriber` into steps: bytes, stream events and time go in, and bytes to write, streams to open or reset, and the next timer come out.
- **The slice:** setup, SUBSCRIBE and its answer, groups with their frames, an update, an unsubscribe, and the end of a track, in the newest `lite` version. It uses [`moq_lite`](/rattle/moq_lite) for messages and the track engine as it is.
- **Prove** that no bytes from a peer cause a panic, that each step ends, that what a session buffers has a bound, that a message is only sent in a state that allows it, and that a stream which was opened is finished or reset once.
- **Check two endpoints** in a `klaw` model on a bounded transport: a subscriber gets the track or a reason, and both come to rest. See it catch a planted lost answer and a planted early reset. This is tested, and not proven.
- **Compare** with `moq-net`: each of our endpoints talks with one of `moq-net`'s in memory, in both directions.
- **Report** instructions for each group against `moq-net`, lines of proof for each line of code, and a split of the rest of `lite` and all of `ietf` into crates of under 1,000 lines, with what they share. [PORTING.md](/rattle/PORTING.md) keeps the drivers in Rust today. Change that, and add the split, only if these numbers support it. If so, file an issue for each part that is ready to plan.

## Related

- [Full track parity](/quest/m11/moq-track-full-parity.md) - the engine that later slices need

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
