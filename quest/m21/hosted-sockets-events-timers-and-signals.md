# [M] Wire pinned sockets, sockopts, poll/epoll, timers, signals, and Darwin BSD socket translation into mir2llvm hosted runtime

## Goal

Wire the already-proved, already-pinned (`kixel-ai/rattle` commit `02de178b`) TCP/UDP/Unix socket lifecycle, 50+ socket options (including all 14 pinned IPv4/IPv6 multicast/broadcast/timeout options), `poll`/`ppoll`, `epoll_*`, `timerfd_*`, `eventfd2`, `signalfd4`, `rt_sigprocmask_block`, and `inotify_*` syscalls into [`mir2llvm/src/hosted.rs`](/mir2llvm/src/hosted.rs), [`mir2llvm/src/hosted.c`](/mir2llvm/src/hosted.c), and [`mir2llvm/src/hosted.h`](/mir2llvm/src/hosted.h) — translating x86-64 vs aarch64 `struct epoll_event` layouts on Linux and lifting the `MacArm64` socket refusal with faithful Darwin BSD `sockaddr`/`MSG_*`/sockopt ABI translation while keeping Linux-only event/signal/inotify syscalls fail-closed on macOS.

Non-goals: Linux `io_uring` (tracked in [`hosted-linux-io-uring.md`](/quest/m21/hosted-linux-io-uring.md)), unpinned Linux `NETLINK_ROUTE`/UDP-offload/cBPF/`IP{,V6}_MULTICAST_IF` syscalls (tracked in [`hosted-linux-net-offload-and-netlink.md`](/quest/m21/hosted-linux-net-offload-and-netlink.md)), Darwin `kqueue`/`getifaddrs`/BSD UDP metadata (tracked in [`hosted-darwin-networking.md`](/quest/m21/hosted-darwin-networking.md)), or silently emulating `epoll_*`/`timerfd_*`/`eventfd2`/`signalfd4`/`inotify_*` on macOS.

## Plan

Verified baseline on `main`:
- [`snek.toml#L17`](/snek.toml#L17) pins `kixel-ai/rattle` at `02de178b9799f273b1f11f84d6f565fd8d326263`, which already defines and proves every syscall listed below (zero upstream `kixel-ai/rattle` wait).
- [`mir2llvm/src/hosted.rs#L272-L306`](/mir2llvm/src/hosted.rs#L272-L306) (`CALLS`) currently wires only `socket`, `socketpair`, `bind`, `sendmsg`, `recvmsg`, `setsockopt_nodelay`, and `setsockopt_reuseaddr`, omitting `listen`, `connect`, `accept`, `accept4`, `accept4_no_address`, `shutdown`, `getsockname`, `getpeername`, `sendto`, `recvfrom`, `recvfrom_no_address`, `ioctl_fionbio`, 50+ sockopts, `poll`/`ppoll`, `epoll_*`, `timerfd_*`, `eventfd2`, `signalfd4`, `rt_sigprocmask_block`, and `inotify_*`.
- [`mir2llvm/src/hosted.rs#L378-L391`](/mir2llvm/src/hosted.rs#L378-L391) currently refuses all sockets (`bind`, `sendmsg`, `recvmsg`, `setsockopt_nodelay`, `setsockopt_reuseaddr`, `socket`, `socketpair`) on `NativeTarget::MacArm64`.

Implementation steps:

1. **Extend `CALLS` and update `MacArm64` refusal in [`mir2llvm/src/hosted.rs`](/mir2llvm/src/hosted.rs) + regenerate [`mir2llvm/src/hosted.h`](/mir2llvm/src/hosted.h):**
   - Add exact MIR syscall names and `Crossing` operand signatures matching pinned `02de178b`'s `std::os::linux` definitions for:
     - **Socket lifecycle & I/O:** `listen`, `connect`, `accept`, `accept4`, `accept4_no_address`, `shutdown`, `getsockname`, `getpeername`, `sendto`, `recvfrom`, `recvfrom_no_address`, `ioctl_fionbio`.
     - **Pinned sockopts (50+):** `setsockopt_reuseport` (`SO_REUSEPORT`), `SO_PEERCRED`, `SO_ERROR`, `TCP_INFO`, `IPV6_V6ONLY`, `SO_RCVBUF`/`SO_SNDBUF`, `TCP_KEEP*`, `TCP_USER_TIMEOUT`, `SO_LINGER`, `{get,set}sockopt_broadcast`, `{get,set}sockopt_{rcv,snd}timeo`, and all 14 pinned IPv4/IPv6 multicast/broadcast/timeout sockopts (`setsockopt_ip_{add,drop}_membership`, `{get,set}sockopt_ip_multicast_{loop,ttl}`, `setsockopt_ipv6_{add,drop}_membership`, `{get,set}sockopt_ipv6_multicast_{loop,hops}`, etc.), plus remaining pinned `get`/`setsockopt_*` wrappers in `02de178b`.
     - **Polling, Linux event/timer/signal/inotify fds:** `poll`, `ppoll`, `epoll_create1`, `epoll_ctl_add`, `epoll_ctl_mod`, `epoll_ctl_del`, `epoll_wait`, `timerfd_create`, `timerfd_settime`, `timerfd_gettime`, `eventfd2`, `signalfd4`, `rt_sigprocmask_block`, `inotify_init1`, `inotify_add_watch`, `inotify_rm_watch`.
   - Lift the `MacArm64` refusal for portable socket lifecycle/I/O, `poll`/`ppoll`, and portable sockopts, while keeping Linux-only syscalls (`epoll_*`, `timerfd_*`, `eventfd2`, `signalfd4`, `rt_sigprocmask_block`, `inotify_*`, `TCP_USER_TIMEOUT`, `TCP_INFO`, `SO_PEERCRED`, and any Linux-only `SOCK_*`/`MSG_*` flags) explicitly refused at translation time on `MacArm64`.
   - Regenerate [`mir2llvm/src/hosted.h`](/mir2llvm/src/hosted.h) from `hosted::header()`.

2. **Implement Linux (`x86_64` + `aarch64`) shims with strict cross-arch ABI translation in [`mir2llvm/src/hosted.c`](/mir2llvm/src/hosted.c):**
   - **Critical `epoll_event` ABI catch:** `struct epoll_event` is `__attribute__((packed))` (12 bytes: `u32 events` at offset 0, `u64 data` at offset 4) on `x86_64-linux`, but **not** packed (16 bytes: `u32 events` at offset 0, 4B pad, `u64 data` at offset 8) on `aarch64-linux`. Translate between the x86-64 Linux MIR layout and native `struct epoll_event` on `aarch64-linux` in `epoll_ctl_*` and `epoll_wait`, backed by `_Static_assert` layout checks in [`mir2llvm/tests/hosted/test.c`](/mir2llvm/tests/hosted/test.c).
   - Handle `aarch64-linux` syscall differences cleanly (e.g. `SYS_ppoll` for `poll` since `SYS_poll` does not exist on aarch64), verify `EINTR` / `EAGAIN` / `EWOULDBLOCK` / `EINPROGRESS` passthrough, and validate struct layouts (`sockaddr_*`, `ucred`, `tcp_info`, `linger`, `timeval`, `itimerspec`, `signalfd_siginfo`, `inotify_event`, `ip_mreq`, `ipv6_mreq`) with `_Static_assert` on both `x86_64` and `aarch64`.

3. **Implement Darwin (`aarch64-darwin`) BSD socket, `sockaddr`, `MSG_*`, and sockopt translation in [`mir2llvm/src/hosted.c`](/mir2llvm/src/hosted.c):**
   - Translate Linux `sockaddr` (`sa_family_t` 2-byte) ↔ Darwin BSD `sockaddr` (`sa_len` 1-byte + `sa_family` 1-byte) for `AF_INET`, `AF_INET6`, and `AF_UNIX` across `bind`, `connect`, `accept*`, `getsockname`, `getpeername`, `sendto`, `recvfrom*`, `sendmsg`, and `recvmsg` (rejecting unknown families or truncated lengths fail-closed with `-EINVAL`).
   - Translate Linux `struct msghdr` (56 bytes, 64-bit `msg_iovlen`) and `struct cmsghdr` (16 bytes, 8-byte alignment, Linux `SOL_SOCKET = 1`) ↔ Darwin `struct msghdr` (32-bit `msg_iovlen`) and `struct cmsghdr` (12 bytes, 4-byte alignment, Darwin `SOL_SOCKET = 0xffff`) bidirectionally in `sendmsg`/`recvmsg` (note [`mir2llvm/src/hosted.c#L482-L485`](/mir2llvm/src/hosted.c#L482-L485) passes Linux structs through unchanged only on Linux), translating `SCM_RIGHTS` descriptor arrays and propagating `MSG_CTRUNC` / failing closed on truncated control buffers.
   - Translate Linux `SOCK_NONBLOCK`/`SOCK_CLOEXEC` (via `fcntl` on Darwin `socket`/`socketpair`/`accept4`) and Linux `MSG_*` flags (`MSG_DONTWAIT`, `MSG_PEEK`, `MSG_NOSIGNAL` → `SO_NOSIGPIPE`, `MSG_CMSG_CLOEXEC` → `fcntl`), rejecting unknown flag bits fail-closed with `-EINVAL`.
   - Translate Darwin sockopt level/name/type differences:
     - `IP_MULTICAST_TTL` and `IP_MULTICAST_LOOP`: Darwin takes `u_char` (1 byte) whereas Linux takes `int` (4 bytes) — range-check and convert both ways cleanly, rejecting out-of-range values fail-closed.
     - `IPV6_ADD_MEMBERSHIP` / `IPV6_DROP_MEMBERSHIP` → Darwin `IPV6_JOIN_GROUP` / `IPV6_LEAVE_GROUP`.
     - `SO_RCVTIMEO` / `SO_SNDTIMEO`: translate Linux `struct timeval` ↔ Darwin ARM64 `struct timeval` (`long tv_sec`, `int tv_usec`).
     - `SO_ERROR`: translate Darwin errno returned inside the `getsockopt` value buffer to Linux errno via `linux_errno()`.
     - `TCP_KEEPIDLE` → Darwin `TCP_KEEPALIVE`, plus `SO_REUSEADDR`, `SO_REUSEPORT`, `SO_LINGER`, `SO_RCVBUF`/`SO_SNDBUF`, `SO_BROADCAST`, `IPV6_V6ONLY`, `TCP_NODELAY`, `TCP_KEEPINTVL`, `TCP_KEEPCNT`.
   - Implement `poll` and `ppoll` (rejecting non-null `sigmask` if untranslatable or translating cleanly with `sigprocmask` only if exact; otherwise fail-closed) on Darwin.

4. **Verification (proven vs tested):**
   - **Proven (64-bit Rattle MIR):** upstream `std::os::linux` socket/event/timer/signal contracts in pinned `kixel-ai/rattle` (`02de178b`). Keep MIR proofs strictly distinct from `mir2llvm` translation and `hosted.c`.
   - **Tested only:**
     - Extend [`mir2llvm/tests/hosted/translate.rs`](/mir2llvm/tests/hosted/translate.rs) for every added syscall across `LinuxX64`, `LinuxArm64`, and `MacArm64`, verifying operand checks and `MacArm64` translation-time refusal of Linux-only `epoll_*`/`timerfd_*`/`eventfd2`/`signalfd4`/`inotify_*`/`SO_PEERCRED`/`TCP_INFO`/`TCP_USER_TIMEOUT`.
     - Extend [`mir2llvm/tests/hosted/test.c`](/mir2llvm/tests/hosted/test.c) (C17, C23, ASan/UBSan) covering loopback TCP `listen`/`connect`/`accept4`/`getsockname`/`getpeername`/`shutdown`, loopback UDP `sendto`/`recvfrom*` + multicast `IP_ADD_MEMBERSHIP`/`IP_MULTICAST_TTL`/`IP_MULTICAST_LOOP`/`IPV6_*` + `SO_RCVTIMEO`/`SO_ERROR`/`SO_REUSEPORT`/`ioctl_fionbio`, Unix-domain sockets + `SCM_RIGHTS` (including Darwin `msghdr`/`cmsghdr` round-trip and truncated control-buffer handling), `poll`/`ppoll`, Linux `epoll_*` (verifying `data` 64-bit round-trip on both `x86_64` and `aarch64`!), `timerfd_*`, `eventfd2`, `signalfd4` + `rt_sigprocmask_block`, `inotify_*`, and negative controls for unknown flags and invalid `sockaddr`/multicast widths.
     - Run an end-to-end hosted Rattle fixture exercising loopback TCP/UDP/Unix sockets and `poll`/`epoll` across `x86_64-linux`, `aarch64-linux`, and `aarch64-darwin`, update [`mir2llvm/tests/hosted/README.md`](/mir2llvm/tests/hosted/README.md), and pass `just fix` + `nix develop --command quest gate just ci`.

## Required

- [Wire pinned POSIX/Linux filesystem, locking, fcntl/dup, entropy, exit, accounting, and Landlock syscalls into mir2llvm hosted runtime](/quest/m21/hosted-posix-fs-lock-entropy-and-exit.md) - completes the `#930`/`#938` `flock`/`fcntl`/Landlock/storage syscalls so `#930` and `#938` never auto-close before both slices land (and avoids `hosted.{rs,c,h}` merge conflicts)

## Closes

- [mir2llvm: wire remaining proved Rattle std::os::linux syscalls (Unix/TCP sockets, flock, fcntl, poll/epoll, timerfd/eventfd, signalfd) into hosted.rs/hosted.c](https://github.com/kixel-ai/snek/issues/930)
- [Add hosted mir2llvm/src/hosted.c syscall shims for storage, locking, entropy, epoll, and Landlock on ARM64 Linux and macOS](https://github.com/kixel-ai/snek/issues/938)

## Related

- [mir2llvm hosted parity for swole: Windows x86-64, macOS IPC/child processes, and Linux perf/affinity/sandbox syscalls](https://github.com/kixel-ai/snek/issues/940) - shares `MacArm64` socket parity and pinned `epoll_*`/`eventfd2`/`signalfd4`
- [mir2llvm hosted.rs/hosted.c: wire proved symlink/readlink, UDP sendto/recvfrom, and Linux NETLINK_ROUTE syscalls](https://github.com/kixel-ai/snek/issues/951) - shares pinned `sendto`/`recvfrom`/`recvfrom_no_address`
- [Expand mir2llvm hosted Linux/macOS syscall parity (accept/listen/connect, epoll/kqueue, timerfd/eventfd/signalfd/inotify, flock, adjtimex, sockopts, getrusage)](https://github.com/kixel-ai/snek/issues/955) - umbrella sharing pinned socket, sockopt, `epoll`, `timerfd`, `eventfd`, `signalfd`, and `inotify` syscalls
- [mir2llvm hosted runtime: add Windows target support and UDP offload/ECN/PKTINFO + SO_ATTACH_REUSEPORT_CBPF shims](https://github.com/kixel-ai/snek/issues/961) - shares pinned `SO_REUSEPORT`
- [mir2llvm hosted Linux & macOS runtime: add UDP multicast sockopts (IP_ADD_MEMBERSHIP, IP_MULTICAST_IF/TTL/LOOP, IPV6_*) and macOS getifaddrs parity](https://github.com/kixel-ai/snek/issues/975) - shares all 14 pinned IPv4/IPv6 multicast/broadcast/timeout sockopts
- [Expand mir2llvm hosted runtime syscall parity and portable Command on Linux and macOS](/quest/m24/hosted-syscall-parity-and-portable-command.md) - depends on this quest for `poll` and socket parity

## Hosts

- linux
- macos - verifies Darwin BSD `sockaddr`/`MSG_*`/`IP_MULTICAST_{TTL,LOOP}`/`IPV6_{JOIN,LEAVE}_GROUP` translation and Linux-only syscall refusal on Apple Silicon
- x86_64 - verifies packed 12-byte `struct epoll_event` and dual-arch Linux socket/event parity
- aarch64 - verifies 16-byte `struct epoll_event` translation and `SYS_ppoll` on ARM64 Linux
