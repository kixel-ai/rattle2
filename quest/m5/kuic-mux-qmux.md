# [L] Port and prove kuic::connection::mux (qmux core) for Rust and TypeScript

## Goal

Port and prove the sans-IO `kuic::connection::mux` / `qmux` core (~2,023 LOC: QUIC stream/datagram framing, flow-control credit conservation, stream scheduler, and terminal close latch — currently duplicated across 4,945 LOC of TypeScript in `moq/js/qmux`) in single-owner native Rattle so one verified core can serve both Rust and Web/Node TypeScript via `mir2rs` + `rust2-ffi`.

## Plan

- Port `kuic/src/connection/mux` (`mod`, `params`, `wire` and `timer`) and the stream state machine that it drives, `connection/streams` (`state`, `recv`, `send`, `schedule`, `lease` and `admission`), into a target-independent single-owner (`&mut self`) native Rattle crate (`rattle/qmux`) on `rattle/kuic_base` and the crates of the two quests below. `js/qmux` has the same parts as `frame`, `credit`, `scheduler`, `recv` and `send`. Split the crate if it passes [GUIDE.md](/rattle/GUIDE.md)'s suggested size.
- Prove `#![never_panics]`, `#[total]` termination on arbitrary peer frames, stream and connection flow-control credit conservation (sent/received offsets never exceed granted credit), and terminal close monotonicity (once closed, no new streams or frames are admitted).
- Plant credit-overflow, frame-truncation, and post-close-resurrection bugs and confirm Rattle refuses each.
- Translate via `mir2rs` for 64-bit, `wasm32-wasip1`, and `armv7`, verify against Rattle's interpreter and differentially against `moq`'s `kuic::connection::mux` / `qmux` tests in debug (`ub_checks`), release, ASan, and Miri, and track upstream files in `rattle/moq.tsv`.

## Required

- [Port and prove kuic varint and range_set in native Rattle](/quest/m5/kuic-wire-base.md)
- [Port and prove kuic QUIC frame, packet, and transport_parameters codecs](/quest/m5/kuic-frame-packet.md)
- [Port and prove kuic stream assembler and send_buffer on rattle/slab](/quest/m5/kuic-assembler.md)

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
