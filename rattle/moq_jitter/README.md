# Jitter buffer

<!-- proven -->
| Claim | How we know |
|---|---|
| [moq-mux's jitter buffer](#jitter-buffer) hands out or drops each frame once, keeps each track's frames in order, and none before it is due | **Proven** by Rattle, about its MIR, [in detail](#jitter-buffer) |
| The buffer does the same as moq-mux | **Tested**, [step by step](#jitter-buffer) |
<!-- /proven -->

moq-mux's [`jitter`](https://github.com/moq-dev/moq/blob/ed17f7d78b3229b9f5ecf359b1d1b74a91225427/rs/moq-mux/src/jitter.rs) puts a broadcast's frames on one clock that follows the source's, and lets each go a delay after it was due to arrive. [`jitter_clock`](../jitter_clock) has the clock, [`jitter_steer`](../jitter_steer) moves it, [`jitter_store`](../jitter_store) keeps the frames, [`jitter_engine`](../jitter_engine) is the buffer of one publisher, and [`moq_jitter`](.) hands over from one publisher to the next. Time is an argument, and a wait is a number that the caller gets back:

```rust
let mut buffer = moq_jitter::Jitter::new(delay, tracks, max_bytes, false);
buffer.push(frame, now)?; // Kept, Late or Waiting
match buffer.poll(now) { /* Ready(frame), Wait(until) or Failed(why) */ }
```

| Claim | How we know |
|---|---|
| No frame, and no order of calls, makes it panic, overflow or run forever | **Proven** by Rattle |
| **Each frame is released or dropped once.** After every call, what is queued, held, handed out and dropped is what it was before, and the frame that came | **Proven**, for each function that moves a frame, a handover included |
| **A track's frames leave in the order that they came**, which is the order that they decode if the caller pushes them so | **Proven** |
| A frame leaves only once it is due, unless the delay is 0. Of the tracks' first frames it is the first by generation, decode time and track, unless a track is held back on purpose | **Proven** |
| **None is forgotten.** While `poll` has nothing due, the time that it names is no later than the next frame's deadline. Frames that wait for a clock get one after at most twice the delay, or the time that a caller asked to wait for a track | **Proven** for the publisher that plays, while no track is held back on purpose. That a replacement's previews name the right time is **tested** |
| **Memory has a bound.** A track that isn't `full` holds less than `max_bytes`, and a push adds at most the frame's own cost | **Proven** for each publisher's own buffer. A caller that pushes to a full track goes past it, as in moq-mux |
| How the clock follows the source, when a source fails, that all of a timeline goes out before the next one, and all that is counted | **Tested** only. No contract speaks of it |
| It does the same as moq-mux | **Tested**: `just parity moq_jitter` compares the logs of random scripts, 300,000 so far, some of them 20 minutes of frames. `just mux-tests` runs moq-mux's own 126 tests with the port beside the real buffer, and both agree on 9.9 million calls |

moq-mux doesn't promise that a frame is on time, that its deadline is at most the delay after it came, or that frames decode in order if they weren't pushed so. Neither do we.

A few things differ from moq-mux:

- Tracks are numbers below a count, which `add` raises, and another is refused.
- `commit` saturates where moq-mux says that a time is out of range.
- Calls that moq-mux takes for a bug, such as a `commit` without a replacement, drop the frame instead of panicking. `forget` drops what its track has queued.
- The clock keeps at most 4,096 samples of each track. moq-mux has no such cap, and none of our scripts gets there.
- Not ported: `resized`, `starved` and `poll_starved`, which [moq#13364](https://github.com/moq-dev/moq/pull/13364) added.

**The Rust of both is tested** on what `just record` recorded, [2,497 inputs](../moq_mux_fmp4/moq.txt) and [1,280](moq.txt): it, Rattle's interpreter and moq-mux give the same answers in debug, release and AddressSanitizer, and `moq_mux_fmp4` also on wasm32 and armv7, for which `moq_jitter` is [only built](../../docs/testing.md#which-tests-run-on-32-bits). Miri takes some of them, and the interpreter leaves out 80 scripts that are minutes long.
