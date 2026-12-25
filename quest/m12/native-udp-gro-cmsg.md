# [S] Fix native/src/udp.c UDP_GRO out-of-bounds cmsg read

## Goal

Fix the 4-byte `memcpy` of Linux's 2-byte `UDP_GRO` (`__u16`) control-message payload in `native/src/udp.c` and validate `cmsg_len` across all ancillary-data handlers so `rattle2_udp_receive` upholds the memory-safety axiom committed in `rattle/native_ffi/native_ffi.verdict.axioms`.

Non-goals: rewriting `native/src/udp.c` in Rattle or changing `rattle/native_ffi`'s public signature or axiom shape.

## Plan

Culprit PR: [PR #99](https://github.com/kixel-ai/rattle2/pull/99).

- **Fix cmsg parsing in [`native/src/udp.c`](/native/src/udp.c):**
  - Change the `IPPROTO_UDP` / `UDP_GRO` branch (`rattle2_udp_receive`) from reading `int size` (4 bytes) to `uint16_t size` (`sizeof(uint16_t)` = 2 bytes, matching Linux `udp_cmsg_recv` and the outgoing `UDP_SEGMENT` `sizeof(it->segment)` send path in the same file).
  - Guard all three cmsg reads (`IP_TOS` 1 byte, `IPV6_TCLASS` `sizeof(int)`, `UDP_GRO` `sizeof(uint16_t)`) with `at->cmsg_len >= CMSG_LEN(sizeof(...))`.
  - Zero-initialize `controls[i]` (or `memset(&controls[i], 0, sizeof(controls[i]))`) before `recvmmsg` so malformed/short ancillary headers never expose uninitialized stack memory.
- **Proven vs tested & verification:**
  - **Proven:** Rattle's MIR in `rattle/native_ffi` assumes `rattle2_udp_receive`'s axiom (`native_ffi.verdict.axioms`). **Tested only:** `native/src/udp.c` itself.
  - Add tests in [`native/`](/native) covering `rattle2_udp_receive` with `UDP_GRO` coalesced packets on loopback (skipping only if the host kernel refuses `setsockopt(UDP_GRO)`) and unit-testing the cmsg parser (extract a small static/internal helper if needed) on exact 2-byte `UDP_GRO` buffers, 1-byte `IP_TOS`, 4-byte `IPV6_TCLASS`, and truncated `cmsg_len` headers under ASan/UBSan or `cargo test -p rattle-native`.

## Related

- [Build an experimental native x86-64 Rattle QUIC relay](/quest/m16/native-quic-relay.md) - links `native/src/udp.c` through `rattle/native_ffi`

## Hosts

- linux - `native/src/udp.c` targets Linux `recvmmsg`/`sendmmsg`/`UDP_GRO`
