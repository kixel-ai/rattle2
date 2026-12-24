# MoQ as a Rattle-native binary: runtime, foreign calls and crypto

## Goal

Find out what a relay that Rattle itself compiles to x86-64 needs, and what it costs. Two spikes run side by side: sockets and threads with no foreign code, and calls into C and Rust for what Rattle's library lacks.

A third looked at cryptography written in Rattle. [It found](/README.md#cryptography-in-rattle) that TLS has to stay foreign, and that a proven check of signed tokens is within reach.

**We want to be Rattle-native eventually.** These spikes ship nothing, and `mir2rs` stays the one backend that ships until the maintainer decides otherwise.

## Plan

- **What the pinned Rattle has:** `std::net`, `std::thread`, and in `std::os::linux` `epoll`, `timerfd`, `eventfd2`, `sendto`, `recvfrom`, `getrandom` and `clock_gettime`, with contracts on the calls that a function may make.
- **What it lacks:** `io_uring`, `mmap`, starting a process, many datagrams in one call, and a datagram's control data for GSO, GRO and ECN.
- **Two levels of trust.** A proven program without foreign code has a verdict for its executable too. With foreign code, each foreign contract is an axiom, the proof ends at the MIR, and one false axiom voids all of it. Never report the two alike.
- **Measured apart.** Rattle's own binary, `mir2rs` → `rustc` and `moq`'s Rust each get a table of their own, as [`snek bench`](/quest/m7/snek-bench-parity.md) plans.
