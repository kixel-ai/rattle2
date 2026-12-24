# [M] Port and prove moq-mux's fMP4 writer and jitter buffer

## Goal

Writing CMAF fragments and releasing frames in order are proven: what we write, our own proven reader gives back, and the buffer releases each frame once, in decode order.

## Plan

- **Writer:** port what `container/fmp4` has for writing (`muxer`, `parts`, `export` and `sample`) next to [`moq_mux_core`](/rattle/moq_mux_core), split into crates of under 1,000 lines. Prove that sizes and offsets fit and agree, that the output is as long as was computed, and that [our reader](/rattle/moq_mux_core/src/fmp4.rt) gives the same samples back.
- **Jitter buffer:** port `jitter` with `backlog`, `leads`, `opened` and `turnaround`. Time is an argument. Prove that each frame is released or dropped once, that a track's frames leave in decode order, that no frame waits past its delay, and that memory has a bound. Prove no more than `moq-mux` promises, and list what it doesn't.
- Compare both with `moq-mux` on its fixtures and random input, byte for byte for the writer. Test the translation in debug, release, ASan, Miri, `wasm32` and `armv7`.
- Plant a data offset that leaves out a header, a duration in the wrong scale and a frame that is released twice.

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
