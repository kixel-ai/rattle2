# Foreign calls

<!-- proven -->
| Claim | How we know |
|---|---|
| [`native_ffi`](#foreign-calls), a program that calls `rustls`, `rind` and UDP in C, never panics, overflows or goes out of bounds | **Proven** by Rattle, about its MIR, if [25 axioms](native_ffi.verdict.axioms) about that foreign code hold |
| Those axioms hold | **Tested**, [in detail](#foreign-calls) |
<!-- /proven -->

**This is for programs that Rattle's own compiler makes.** [A library that C calls](../c_abi/README.md#a-library-that-c-calls) gets C another way, which needs no axiom in the proof.

A native relay needs a TLS stack, an AEAD, and many datagrams in one system call, and Rattle's library has none of them. [`rattle/native_ffi`](src/main.rt) is a spike that borrows all three. It does a TLS handshake with `rustls` and `rind`, seals QUIC packets with the keys, sends them over loopback in runs that the kernel cuts up (GSO) and joins again (GRO), and opens them. It ships nothing, and `just native-ffi` runs it.

[`native_crypto`](../native_crypto) calls [Rust](../../native/src/tls.rs), behind the `PacketKey` and `HeaderKey` of [`kuic_packet`](../kuic_wire/README.md#quic-wire). [`native_udp`](../native_udp) calls [176 lines of C](../../native/src/udp.c) around `sendmmsg` and `recvmmsg`, which keep no state.

| | |
|---|---|
| The program's MIR, headers and entries included, never panics, overflows or goes out of bounds | **Proven, if [25 axioms](native_ffi.verdict.axioms) hold.** One that is false voids all of it |
| Those axioms: 25 foreign functions and drops stay within what they are given, give valid values, and return. Four clauses say more: a count of entries (twice), a length of plain bytes, and where a datagram lies | **Tested.** [These tests](../../native/tests/contracts) call them, with bad lengths where they take a slice, at the edge of a page that nobody may touch, on several threads, and for UDP with full buffers. The list says why each holds |
| The handshake, that packets open and that tampered ones don't, GSO, GRO, and ECN on IPv4 and IPv6 | **Tested** over loopback |
| The executable: Rattle's compiler, the link, libc, and the foreign code | Trusted. With an axiom, a verdict is only about the MIR |
| No packet number is used twice with one key, which would [give away what it sealed](../kuic_seal/README.md#the-key-that-seals) | **Proven,** if the same axioms hold, and `rustls` makes a nonce of the numbers as QUIC says. The benchmark, which sends nothing and isn't proven, does use them again |

**A false contract is proven all the same,** such as one by which `send` always sends everything. Only the tests can refute it. `just ci` proves the program too, and fails if the list isn't the verdict's own.

**What it adds to the trust.** Rattle's part of the executable has 0.2 MB, and the foreign image 5.3 MB. That is 20 crates that others wrote, with 930,000 lines, of which `rind` has 670,000 and 3.8 MB. The C has 2 KB.

**What a call costs.** Rattle's compiler at `-O3`, on a Ryzen 9 9950X, with instructions from Valgrind. This is an unproved build, since a benchmark has to call into it, and no verdict allows that.

| Native Rattle | Time | Instructions |
|---|---:|---:|
| Calls C, or Rust | 1.9 ns | 33 |
| Calls Rattle | 0.8 ns | 8 |
| Is called by Rust, and changes stacks | 5.6 ns | 150 |
| Protects a packet of 1200 bytes, in 2 calls | 102 ns | 3,546 |
| Opens it, in 2 calls | 91 ns | 3,620 |
| Protects it with `kuic_packet`'s header and a copy | 111 ns | 3,897 |
| Opens that | 101 ns | 3,921 |

| Rust alone (`rustc`) | Time | Instructions |
|---|---:|---:|
| Calls C | 1.0 ns | 9 |
| Protects the packet with the same `rind` | 99 ns | 3,468 |
| Opens it | 85 ns | 3,533 |

These are ns for each datagram of 1200 bytes over loopback, whose receiver's side of the kernel is in the time to send. A run is one entry with GSO, and 64 datagrams take two:

| Native Rattle | 1 | 8 | 64 | Run of 8 | Runs for 64 |
|---|---:|---:|---:|---:|---:|
| Send | 634 | 568 | 556 | 90 | 34 |
| Receive | 216 | 116 | 92 | 34 | 17 |

| Rust alone (`rustc`) | 1 | 8 | 64 | Run of 8 | Runs for 64 |
|---|---:|---:|---:|---:|---:|
| Send with the same C | 599 | 541 | 528 | 86 | 34 |
| Send with `quinn-udp` | 594 | 603 | 604 | 89 | 36 |
| Send with `std` | 553 | 566 | 565 | | |
| Send with our C over `io_uring` | 664 | 674 | 661 | 98 | 39 |
| Receive with the same C | 217 | 116 | 97 | 33 | 17 |
| Receive with `quinn-udp` | 300 | 137 | 114 | 44 | 19 |
| Receive with `std` | 176 | 120 | 108 | | |
| Receive with our C over `io_uring` | 303 | 238 | 219 | 45 | 21 |

Each time is the fastest of four runs, since other work on the machine only adds to it. A second run came within 7% of each, but the slowest took up to 80% longer. Sending 64 from Rattle takes 5% longer than from Rust, which isn't the call: that is only 188 instructions more for all 64. We don't know what it is.

- **The boundary is cheap enough for each packet.** It adds 3 to 6 ns to one, or 3% to 7% of its cryptography. For UDP it is shared by the whole batch. A handler that Rust calls for each packet would pay 6 ns more, so let Rattle own the loop.
- **GSO is what counts,** and not the number of calls: a run of datagrams is 16 times as cheap to send as each by itself, while `sendmmsg` alone saves 7%.
- **These calls stay foreign:** the TLS handshake, sealing and opening, the masks of packet numbers, and sending and receiving in batches with their control data. Headers, packet numbers, buffers and the event loop don't have to be. [Our audit of cryptography in Rattle](../corpus/README.md#cryptography-in-rattle) says what would change that.
- **No `io_uring` behind these functions.** A `&mut [u8]` ends when the call returns, so [the ring](../../native/bench/ring.c) has to wait for the kernel, and then it is slower each time. It could only gain by keeping buffers between calls. That takes ones that the foreign side owns, with contracts about its state that are harder to believe.

**Limits.** It has no Initial keys, no Retry, no key update and no session tickets, and an IPv6 address has no scope. Its server's certificate is made as it starts. We measured no real network card.
