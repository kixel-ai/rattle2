# [L] Port and prove kuic::connection::mux (qmux core) for Rust and TypeScript

## Goal

Port and prove the sans-IO `kuic::connection::mux` / `qmux` core (~2,023 LOC: QUIC stream/datagram framing, flow-control credit conservation, stream scheduler, and terminal close latch — currently duplicated across 4,945 LOC of TypeScript in `moq/js/qmux`) in single-owner native Rattle so one verified core can serve both Rust and Web/Node TypeScript via `mir2rs` + `rust2-ffi`.

## Plan

- Port `kuic/src/connection/mux` (`mod`, `params`, `wire` and `timer`) and the stream state machine that it drives, `connection/streams` (`state`, `recv`, `send`, `schedule`, `lease` and `admission`), into a target-independent single-owner (`&mut self`) native Rattle crate (`rattle/qmux`) on `rattle/kuic_base`, [`rattle/kuic_frame`](/rattle/kuic_frame) for the frames, [`rattle/kuic_params`](/rattle/kuic_params) for the limits, and the crate of the quest below. `js/qmux` has the same parts as `frame`, `credit`, `scheduler`, `recv` and `send`. Split the crate if it passes [GUIDE.md](/rattle/GUIDE.md)'s suggested size.
- Prove `#![never_panics]`, `#[total]` termination on arbitrary peer frames, stream and connection flow-control credit conservation (sent/received offsets never exceed granted credit), and terminal close monotonicity (once closed, no new streams or frames are admitted).
- Plant credit-overflow, frame-truncation, and post-close-resurrection bugs and confirm Rattle refuses each.
- Translate via `mir2rs` for 64-bit, `wasm32-wasip1`, and `armv7`, verify against Rattle's interpreter and differentially against `moq`'s `kuic::connection::mux` / `qmux` tests in debug (`ub_checks`), release, ASan, and Miri, and track upstream files in `rattle/moq.tsv`.
- Check that two endpoints make progress together, which no proof about one of them says. Join two translated `qmux` endpoints by a bounded transport in a [`klaw`](https://github.com/kixel-ai/klaw) model, as [`wait/tests/tasks.rs`](/wait/tests/tasks.rs) does with its engine. Under fairness, a blocked sender eventually gets credit, a close reason always arrives, and both sides come to rest. See `klaw` catch a planted lost credit update and a planted early close. This is tested for the model's bounds, not proven. The idea is from [ANRGUSC's case study of `rattle-http1`](https://github.com/ANRGUSC/stateright-frontends/tree/main/rattle/case-studies/rattle-http1), where two proven engines lose an answer once joined, because one closes too early.
- Decided 2026-12-23: ✅ add two-endpoint klaw progress checks to kuic-mux-qmux first (rejected: immediate shared rule across all sans-IO ports, Stateright-TL, skip).

## Required

- [Port and prove kuic stream assembler and send_buffer on rattle/slab](/quest/m5/kuic-assembler.md)

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
