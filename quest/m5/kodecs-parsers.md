# [M] Port and prove untrusted kodecs-h265 and kodecs-rtmp parsers in native Rattle

## Goal

Port and prove two high-exposure untrusted network parsers from `kodecs`—`kodecs-h265`'s HEVC bitstream parser (`nal`, `vps`, `sps`, `pps`, `slice`, `bits`) and `kodecs-rtmp`'s wire core (`amf0`, `handshake`, `chunk_io`)—in native Rattle, proving `#![never_panics]` and `#[total]` termination (no infinite Exp-Golomb or nested AMF0 loops on hostile bytes), compiled via `mir2rs` and differentially tested against `kodecs`.

## Plan

- Split cleanly into two small native Rattle crates (`rattle/kodecs_h265` and `rattle/kodecs_rtmp_wire`, keeping each well under AnTT's 3,000-function limit) taking borrowed `&[u8]` slices with zero `unsafe`.
- Prove `#![never_panics]` and `#[total]` termination on every Exp-Golomb bit reader, NAL start-code unescaper, AMF0 value/object recursion depth cap, RTMP C0/C1/C2 handshake parser, and chunk reassembler on arbitrary peer bytes.
- Plant parser bugs (unbounded AMF0 recursion, Exp-Golomb shift overflow, off-by-one chunk slice) and confirm Rattle refuses each.
- Translate via `mir2rs` (64-bit, `wasm32`, `armv7`), verify against Rattle's interpreter and differentially against `kodecs-h265` and `kodecs-rtmp` test suites + randomized fuzz inputs in debug (`ub_checks`), release, ASan, and Miri, and pin the upstream `kodecs` commit for drift detection.

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
