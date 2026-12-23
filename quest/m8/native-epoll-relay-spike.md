# [M] Spike a relay loop as a proven x86-64 binary on epoll

## Goal

A program written only in Rattle, with no foreign code and no axiom, forwards MoQ groups between real sockets. Rattle proves the program and its executable, and that its data plane makes no system call but a short list. We learn how fast that is.

It ships nothing. Not in scope: TLS, QUIC, authorization, and interop with other MoQ implementations.

## Plan

- Build it in `rattle/native_relay` from the proven crates: `moq_lite` for the messages, `kixel_relay` for the routes, and `worker` for an engine on each thread. `moq_track` is only a program today, so move its engine to a library that both use, and keep its translated Rust the same.
- **Runtime:** a thread for each worker, with `epoll`, `timerfd` and `eventfd2` of `std::os::linux` and the sockets of `std::net`. MoQ streams run over TCP with a length before each message, and datagrams over UDP. Say that this framing is ours.
- **Prove `#![never_panics]`,** so read clocks with `Instant::try_now`, and bound what a peer can make a worker hold.
- **Prove which system calls the worker's loop makes,** by `limited_to` or `specs/Allows.antt`: those for its sockets, `epoll`, its timer, the clock, memory and wake-ups. None opens a file or starts a program.
  - No function with such a limit can call `spawn`, so `main` starts the threads outside it. Only `main`'s own limit is part of the program's theorem, and the worker's is part of its crate's. Say so.
  - A limit that allows `sendto` allows any address.
- Plant a file that the loop opens, a panic on a short message and a buffer without a bound, and see each refused.
- **Test** over loopback in the sandbox: many publishers and readers, a slow reader, one that disconnects within a message, and worker counts of 1, 4 and 16. Compare the bytes that arrive with those sent.
- **Benchmark** Rattle's own binary at `-O3`. `mir2rs` can't translate threads or sockets, so its row is the same cores behind a thin loop in Rust. `moq-relay`'s row does more work, with QUIC and TLS, so say what differs. Give each its own table, for instructions and for time.
- Record in the README what is proven and tested, the numbers, and what a native relay still lacks.

## Related

- [Foreign calls for UDP and cryptography](/quest/m8/native-ffi-crypto-udp-spike.md) - covers what this one leaves out
- [snek bench](/quest/m7/snek-bench-parity.md) - will measure native binaries for every crate

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
