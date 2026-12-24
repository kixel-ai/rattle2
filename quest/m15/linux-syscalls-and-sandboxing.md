# [M] Investigate Landlock, vectored IO, Signals, Logged FS and DNS

## Goal

Audit Rattle's ~205 verified `std::os::linux` syscalls, `std::io` vectored/socket-message IO, `std::signal::Signals`, `std::fs::logged::Logged<l>`, `std::net::dns::Resolver`, zero-syscall `std::env` and `requires/always/ensures io` contracts to see what a Rattle-native `moq-relay`, `moq.pro` `edge`, `snek-native-rattle` or sandboxed media worker can prove end-to-end without C or Rust glue.

## Plan

- **Verified Landlock + privilege drop**: prototype `landlock_create_ruleset`, `landlock_add_rule_{path_beneath,net_port}`, `landlock_restrict_self`, `prctl_set_no_new_privs` and `capset` in a `native_relay` worker (with `io` trace contracts proving the sandbox is locked down *before* the worker accepts peer bytes, paired with `specs/Allows.antt`). Evaluate using the same pattern to sandbox untrusted media demuxers (`moq-mux` / `kodecs`) or `moq.pro` `edge` workers.
- **Zero-copy & vectored IO**: evaluate `std::io::{send_message, receive_message, read_vectored, write_vectored}` (up to 1024 iovecs, noting `send_message` takes no ancillary `cmsg`, so UDP GSO and `sendmmsg`/`recvmmsg` batching stay foreign), `sendfile` / `splice` / `copy_file_range` (e.g. local archive/HLS serving), `memfd_create` + `fcntl_add_seals`, and the ~50 typed `setsockopt`/`getsockopt` wrappers (`SO_REUSEPORT`, `TCP_INFO`, `TCP_NODELAY`, `TCP_QUICKACK`) against `native_ffi`'s C UDP shim and `kuic-sock`.
- **Event loop & lifecycle**: evaluate `timerfd*`, `eventfd*` and `std::signal::Signals` (`signalfd4`) for clean `epoll` timers, cross-worker wakeups and graceful shutdown/handoff in `native_relay` (`moq-relay` drain/handoff).
- **Verified filesystem & DNS**: evaluate `std::fs::logged::Logged<l>` for `moq-archive` local disk persistence or `snek-native-rattle` cache/ledger reads/writes, `std::env` (zero-syscall argv/envp), and `std::net::dns::Resolver` for SSRF-checked dialing (`moq.pro`'s `http-acl-reqwest` boundary).
- State clearly what `std::os::linux` still lacks (`io_uring`, `sendmmsg`/`recvmmsg`, `seccomp`, `mmap`, `fork`/`execve`) and where foreign axioms remain necessary; file follow-up quests for high-value wins.

## Related

- [Relay cluster links, handoff and shutdown](/quest/m11/moq-edge-protocols-and-relay/relay-handoff.md) - signal and drain semantics
- [Move snek's core to a native Rattle binary](/quest/m12/snek-native-rattle.md) - verified `Logged` FS and `std::env` candidate
- [Native x86-64 QUIC relay](/quest/m16/native-quic-relay.md) - consumes Landlock, `timerfd`, and `Signals`

## Hosts

- linux - Rattle and `std::os::linux` only run on x86-64 Linux
- x86_64
